//! Overload resolution, generic inference, and target typing.

use super::*;
use crate::relations::Conversion;
use crate::ty::alloc_slice;
use crate::world::World;

#[derive(Clone)]
pub(super) struct Arg<'a> {
    pub node: Node<'a>,
    pub ty: Ty<'a>,
    pub name: Option<&'a str>,
    /// `ref`, `out`, `in` or empty.
    pub modifier: &'a str,
}

pub(super) struct Resolved<'a> {
    pub found: Found<'a>,
    pub type_args: Vec<Ty<'a>>,
    /// Parameter index for each argument, receiver excluded.
    mapping: Vec<usize>,
    pub expanded: bool,
    pub guess: bool,
    conversions: Vec<Conversion>,
    /// Parameter types after substitution, by argument.
    targets: Vec<Ty<'a>>,
    /// 1 when the first parameter is an extension receiver.
    skip: usize,
    /// Substituted type of the extension receiver parameter.
    receiver: Option<Ty<'a>>,
}

impl<'a> Resolved<'a> {
    pub fn param_ty(&self, ty: Ty<'a>) -> Ty<'a> {
        let member = self.found.member;
        self.found
            .map(ty)
            .substitute(member.container.assembly.world, &|p| member.type_params.iter().position(|q| *q == p).and_then(|i| self.type_args.get(i).copied()))
    }
    pub fn result_type(&self) -> Ty<'a> {
        self.param_ty(self.found.member.ty)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

impl<'a> Binder<'a> {
    pub(super) fn arguments(&mut self, args: impl Iterator<Item = Node<'a>>) -> Vec<Arg<'a>> {
        let nodes: Vec<Node<'a>> = args.collect();
        nodes
            .into_iter()
            .filter_map(|a| {
                let node = a.expr()?;
                let discard = node.is(Kind::Identifier) && node.text() == "_" && a.has_modifier("out") && self.find_local("_").is_none();
                let ty = if discard { self.set(node, Ty::typeless(self.project.world), Sym::None) } else { self.value(node) };
                let ty = self.settled(node, ty);
                Some(Arg { node, ty, name: a.name().map(identifier), modifier: a.modifiers().next().map_or("", Node::text) })
            })
            .collect()
    }

    /// `var x = <not null>` declares a nullable variable, but type arguments follow the value it holds.
    fn settled(&self, node: Node<'a>, ty: Ty<'a>) -> Ty<'a> {
        let local = self.info(node).and_then(|i| i.sym.local()).filter(|_| ty.ann == Ann::Nullable);
        let value = local.and_then(|l| l.decl.child(Field::Value).filter(|_| l.decl.is(Kind::VariableDeclarator)));
        let certain = value.and_then(|v| self.info(v)).is_some_and(|i| i.ty.is_known() && i.ty.ann == Ann::NotNull);
        if certain { ty.with_ann(self.project.world, Ann::NotNull) } else { ty }
    }

    pub(super) fn expressions(&mut self, nodes: &[Node<'a>]) -> Vec<Arg<'a>> {
        nodes.iter().map(|n| Arg { node: *n, ty: self.value(*n), name: None, modifier: "" }).collect()
    }

    /// Whether the expression contains parts that are typed by their target.
    pub(super) fn needs_target(&self, node: Node<'a>) -> bool {
        let ty = self.known_ty(node);
        match ty.kind {
            TyKind::Typeless | TyKind::Null | TyKind::Default => true,
            TyKind::Tuple(..) if node.unparen().is(Kind::TupleExpression) => true,
            _ => false,
        }
    }

    /// Implicit conversion of a bound expression to `to`, without committing to it.
    pub(super) fn classify(&mut self, node: Node<'a>, to: Ty<'a>) -> Option<Conversion> {
        use Conversion as C;
        let ty = self.known_ty(node);
        if to.is_error() || ty.is_error() {
            return Some(C::Unknown);
        }
        if !ty.is_typeless() {
            if let (Kind::TupleExpression, TyKind::Tuple(targets, _)) = (node.kind(), to.strip_nullable().kind) {
                let parts: Vec<Node<'a>> = node.find_all(Kind::Argument).filter_map(Node::expr).collect();
                if parts.len() != targets.len() {
                    return None;
                }
                let mut identity = true;
                for (p, t) in parts.iter().zip(targets) {
                    identity &= self.classify(*p, *t)? == C::Identity;
                }
                return Some(if identity && to.nullable_underlying().is_none() { C::Identity } else { C::Tuple });
            }
            if node.unparen().is(Kind::InterpolatedStringExpression) && !to.is_string() {
                if to.is_named("System", "FormattableString", 0) || to.is_named("System", "IFormattable", 0) || is_handler(to) {
                    return Some(C::Target);
                }
            }
            let constant = self.info(node).and_then(|i| i.constant);
            return self.project.implicit(ty, constant, to);
        }
        match node.kind() {
            Kind::ParenthesizedExpression | Kind::CheckedExpression => self.classify(node.expr()?, to),
            Kind::PostfixUnaryExpression => self.classify(node.expr()?, to),
            Kind::ThrowExpression => Some(C::Identity),
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => self.lambda_conversion(node, to),
            Kind::ConditionalExpression => {
                self.classify(node.child(Field::Consequence)?, to)?;
                self.classify(node.child(Field::Alternative)?, to)?;
                Some(C::Target)
            }
            Kind::SwitchExpression => {
                for arm in node.find_all(Kind::SwitchExpressionArm).collect::<Vec<_>>() {
                    let e = arm.expr()?;
                    self.in_arm(arm, |b| b.classify(e, to))?;
                }
                Some(C::Target)
            }
            Kind::ImplicitObjectCreationExpression => {
                let t = to.strip_nullable();
                (!t.is_interface() && t.element().is_none() && !t.is_dynamic()).then_some(C::Target)
            }
            Kind::CollectionExpression => {
                let element = self.collection_element(to)?;
                for e in node.named().collect::<Vec<_>>() {
                    match e.kind() {
                        Kind::SpreadElement => {
                            let from = self.known_ty(e);
                            self.project.implicit(from, None, element)?;
                        }
                        Kind::WithElement => {}
                        _ => {
                            self.classify(e, element)?;
                        }
                    }
                }
                Some(C::Target)
            }
            Kind::StackallocExpression | Kind::InitializerExpression => Some(C::Target),
            Kind::DeclarationExpression => Some(C::Identity),
            Kind::Identifier | Kind::GenericName | Kind::MemberAccessExpression | Kind::MemberBindingExpression => {
                let info = self.info(node).copied()?;
                if info.flags & METHOD_GROUP == 0 {
                    return Some(C::Identity);
                }
                if to.is_object() || to.is(Special::Delegate) || to.is(Special::MulticastDelegate) {
                    return Some(C::MethodGroup);
                }
                let invoke = self.delegate_invoke(to)?;
                self.resolve_group(node, invoke).map(|_| C::MethodGroup)
            }
            _ => Some(C::Unknown),
        }
    }

    /// Runs `f` with the pattern variables of a switch expression arm in scope.
    fn in_arm<T>(&mut self, arm: Node<'a>, f: impl FnOnce(&mut Self) -> T) -> T {
        self.scoped(|b| {
            for n in arm.descendants() {
                if let Some(l) = b.locals.get(&n.id()).copied() {
                    if l.kind == LocalKind::Pattern {
                        b.scope.push(Entry::Local(l));
                    }
                }
            }
            f(b)
        })
    }

    fn delegate_invoke(&self, ty: Ty<'a>) -> Option<Found<'a>> {
        // `Expression<TDelegate>` converts like its delegate.
        let ty = if ty.is_named("System.Linq.Expressions", "Expression", 1) { ty.args()[0] } else { ty };
        ty.def().and_then(|d| d.invoke()).map(|member| Found { member, owner: ty })
    }

    /// Element type of a collection-expression target.
    fn collection_element(&self, to: Ty<'a>) -> Option<Ty<'a>> {
        let to = to.strip_nullable();
        if let TyKind::Array(e, 1) = to.kind {
            return Some(e);
        }
        if matches!(to.special(), Special::Span | Special::ReadOnlySpan) {
            return Some(to.args()[0]);
        }
        if to.is_string() || !matches!(to.kind, TyKind::Named(..)) {
            return None;
        }
        let e = self.element_type(to, false);
        (!e.is_error()).then_some(e)
    }

    /// Commits the conversion of a bound expression to its context's type.
    pub(super) fn coerce(&mut self, node: Node<'a>, to: Ty<'a>) {
        if to.is_typeless() {
            return;
        }
        if !self.needs_target(node) {
            if to.is_known() {
                self.slot(node).target = to;
            }
            // Conditional and switch expressions are re-targeted as a whole.
            return;
        }
        match node.kind() {
            Kind::NullLiteral | Kind::DefaultExpression => {
                let slot = self.slot(node);
                slot.target = to;
                if node.is(Kind::DefaultExpression) && to.is_known() {
                    let constant = if to.is_reference_type() || to.nullable_underlying().is_some() {
                        Some(Const::Null)
                    } else if to.is_integral() || to.is_enum() {
                        Some(Const::Int(0))
                    } else if to.is_bool() {
                        Some(Const::Bool(false))
                    } else {
                        None
                    };
                    self.set_constant(node, constant);
                }
            }
            Kind::ParenthesizedExpression | Kind::CheckedExpression | Kind::PostfixUnaryExpression => {
                if let Some(e) = node.expr() {
                    self.coerce(e, to);
                    self.retype(node, to);
                }
            }
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => {
                // `Delegate` and `object` targets give the lambda its natural type.
                let to = if to.is(Special::Delegate) || to.is(Special::MulticastDelegate) || to.is_object() {
                    self.natural_delegate(node).unwrap_or(to)
                } else {
                    to
                };
                self.retype(node, to);
                match self.delegate_invoke(to) {
                    Some(invoke) => self.commit_lambda(node, invoke),
                    None => {
                        let params = vec![Ty::error(self.project.world); node.params().count()];
                        let params = self.lambda_params(node, &params);
                        self.lambda(node, &params);
                    }
                }
            }
            Kind::ConditionalExpression => {
                for f in [Field::Consequence, Field::Alternative] {
                    if let Some(e) = node.child(f) {
                        self.coerce(e, to);
                    }
                }
                self.retype(node, to);
            }
            Kind::SwitchExpression => {
                for arm in node.find_all(Kind::SwitchExpressionArm).collect::<Vec<_>>() {
                    if let Some(e) = arm.expr() {
                        self.in_arm(arm, |b| b.coerce(e, to));
                    }
                }
                self.retype(node, to);
            }
            Kind::ImplicitObjectCreationExpression => {
                let ty = to.strip_nullable().with_ann(self.project.world, if to.is_reference_type() { Ann::NotNull } else { Ann::Oblivious });
                self.creation_call(node, ty);
                self.slot(node).target = to;
                if let Some(init) = node.child(Field::Initializer) {
                    self.object_initializer(init, ty);
                }
            }
            Kind::CollectionExpression => {
                let element = self.collection_element(to).unwrap_or_else(|| Ty::error(self.project.world));
                for e in node.named().filter(|e| !e.is_any(&[Kind::SpreadElement, Kind::WithElement])).collect::<Vec<_>>() {
                    self.coerce(e, element);
                }
                self.retype(node, to);
            }
            Kind::TupleExpression => {
                if let TyKind::Tuple(targets, _) = to.strip_nullable().kind {
                    let parts: Vec<Node<'a>> = node.find_all(Kind::Argument).filter_map(Node::expr).collect();
                    for (p, t) in parts.iter().zip(targets) {
                        self.coerce(*p, *t);
                    }
                }
                let slot = self.slot(node);
                slot.target = to;
            }
            Kind::DeclarationExpression => {
                if let Some(t) = node.ty() {
                    self.set(t, to, to.def().map_or(Sym::None, Sym::Type));
                }
                self.retype(node, to);
                if let Some(n) = node.name() {
                    let ty = self.inferred_local(to);
                    self.declare(identifier(n), LocalKind::Out, ty, node);
                } else if let Some(d) = node.child(Field::Designation) {
                    self.designation(d, to, LocalKind::Out);
                }
            }
            Kind::Identifier | Kind::GenericName | Kind::MemberAccessExpression | Kind::MemberBindingExpression => {
                let flags = self.info(node).map_or(0, |i| i.flags);
                if flags & METHOD_GROUP != 0 {
                    if let Some((found, type_args)) = self.delegate_invoke(to).and_then(|i| self.resolve_group(node, i)) {
                        let name = node.name().filter(|_| !node.is(Kind::GenericName)).unwrap_or(node);
                        if found.member.is_extension() && flags & REDUCED != 0 {
                            self.mark_extension(found.member);
                        }
                        let arena = self.project.world.arena;
                        for n in [node, name] {
                            let slot = self.slot(n);
                            slot.sym = Sym::Member(found.member);
                            slot.owner = found.owner;
                            slot.type_args = alloc_slice(arena, &type_args);
                        }
                    }
                    self.slot(node).target = to;
                } else {
                    // `out _`.
                    self.retype(node, to);
                }
            }
            _ => self.retype(node, to),
        }
    }

    fn retype(&mut self, node: Node<'a>, to: Ty<'a>) {
        let slot = self.slot(node);
        if !slot.ty.is_known() {
            slot.ty = to;
        }
        slot.target = to;
    }

    // ---- lambdas ----

    fn lambda_params(&mut self, node: Node<'a>, given: &[Ty<'a>]) -> Vec<Ty<'a>> {
        node.params()
            .enumerate()
            .map(|(i, p)| match p.ty() {
                Some(t) if !t.is(Kind::ImplicitType) => self.env().ty(t),
                _ => given.get(i).copied().unwrap_or_else(|| Ty::error(self.project.world)),
            })
            .collect()
    }

    fn lambda_conversion(&mut self, node: Node<'a>, to: Ty<'a>) -> Option<Conversion> {
        if to.is(Special::Delegate) || to.is_object() {
            return Some(Conversion::Lambda);
        }
        let invoke = self.delegate_invoke(to)?;
        let count = node.params().count();
        let any_params = node.is(Kind::AnonymousMethodExpression) && node.child(Field::Parameters).is_none();
        if count != invoke.member.params.len() && !any_params {
            return None;
        }
        let targets: Vec<Ty<'a>> = invoke.member.params.iter().map(|p| invoke.map(p.ty)).collect();
        let params = self.lambda_params(node, &targets);
        if !any_params && params.iter().zip(&targets).any(|(p, t)| !p.has_error() && !t.has_error() && !p.same(*t)) {
            return None;
        }
        let result = self.lambda(node, &params);
        let is_async = node.has_modifier("async");
        let ret = invoke.ty();
        if is_async && !(ret.is_void() || ret.is_error() || self.is_task_like(ret)) {
            return None;
        }
        let ret = self.body_result(ret, is_async);
        if ret.is_void() {
            let block = node.body().is_some_and(|b| b.is(Kind::Block));
            return (if block { result.ty.is_none() } else { result.statement_like }).then_some(Conversion::Lambda);
        }
        if result.ty.is_none() {
            // Only a body that never completes normally converts to a value-returning delegate.
            let block = node.body()?;
            let throws =
                block.is(Kind::Block) && block.named().last().is_some_and(|s| s.is_any(&[Kind::ThrowStatement, Kind::WhileStatement, Kind::ForStatement]));
            return throws.then_some(Conversion::Lambda);
        }
        for r in result.returns.clone() {
            self.with_lambda_scope(node, |b| b.classify(r, ret))?;
        }
        Some(Conversion::Lambda)
    }

    /// Makes the parameters and locals of an already bound lambda visible again.
    fn with_lambda_scope<T>(&mut self, node: Node<'a>, f: impl FnOnce(&mut Self) -> T) -> T {
        let Some(body) = node.body() else { return f(self) };
        self.scoped(|b| {
            let mut locals: Vec<LocalRef<'a>> =
                node.params().map(Node::id).chain(body.walk().map(Node::id)).filter_map(|id| b.locals.get(&id).copied()).collect();
            locals.sort_by_key(|l| l.decl.id());
            b.scope.extend(locals.into_iter().map(Entry::Local));
            f(b)
        })
    }

    fn is_task_like(&self, ty: Ty<'a>) -> bool {
        matches!(ty.special(), Special::Task | Special::TaskT | Special::ValueTask | Special::ValueTaskT)
            || ty.def().is_some_and(|d| d.attribute("AsyncMethodBuilderAttribute").is_some())
    }

    /// Binds a lambda body for the given parameter types, reusing earlier results.
    fn lambda(&mut self, node: Node<'a>, params: &[Ty<'a>]) -> Rc<LambdaResult<'a>> {
        let key = (node.id(), params.to_vec());
        if self.lambda_state.get(&node.id()).is_some_and(|p| p == params) {
            if let Some(r) = self.lambdas.get(&key) {
                return Rc::clone(r);
            }
        }
        let result = self.scoped(|b| {
            for (p, ty) in node.params().collect::<Vec<_>>().into_iter().zip(params) {
                b.attributes(p);
                if let Some(t) = p.ty().filter(|t| !t.is(Kind::ImplicitType)) {
                    b.type_syntax(t);
                }
                if let Some(v) = p.child(Field::Value) {
                    b.value(v);
                    b.coerce(v, *ty);
                }
                if let Some(n) = p.name() {
                    if n.text() != "_" || node.params().filter(|q| q.name().is_some_and(|n| n.text() == "_")).count() == 1 {
                        let flags = p.modifiers().fold(Flags::default(), |f, m| match m.text() {
                            "ref" => f | Flags::REF,
                            "out" => f | Flags::OUT,
                            "in" => f | Flags::IN,
                            _ => f,
                        });
                        b.declare_with(identifier(n), LocalKind::LambdaParameter, *ty, p, flags, None);
                    }
                }
            }
            b.functions.push(Function { result: None, ..Function::default() });
            let mut statement_like = false;
            let mut returns = Vec::new();
            let mut void = false;
            if let Some(body) = node.body() {
                if body.is(Kind::Block) {
                    b.statement(body);
                    returns = b.functions.last_mut().map(|f| std::mem::take(&mut f.returns)).unwrap_or_default();
                } else {
                    let ty = b.value(body);
                    void = ty.is_void();
                    statement_like = matches!(
                        body.unparen().kind(),
                        Kind::InvocationExpression
                            | Kind::AssignmentExpression
                            | Kind::AwaitExpression
                            | Kind::ObjectCreationExpression
                            | Kind::ImplicitObjectCreationExpression
                            | Kind::ThrowExpression
                            | Kind::ConditionalAccessExpression
                    ) && body.unparen() == body
                        || matches!(body.op(), "++" | "--");
                    returns.push(body);
                }
            }
            b.functions.pop();
            let typed: Vec<(Node<'a>, Ty<'a>)> = returns.iter().map(|r| (*r, b.known_ty(*r))).collect();
            let ty = if void || returns.is_empty() {
                None
            } else {
                Some(b.with_lambda_scope(node, |b| b.common_type(&typed)).unwrap_or_else(|| Ty::typeless(self.project.world)))
            };
            LambdaResult { ty, returns, statement_like }
        });
        // Inner lambdas were rebound too; their recorded state is current.
        let result = Rc::new(result);
        self.lambda_state.insert(node.id(), params.to_vec());
        self.lambdas.insert(key, Rc::clone(&result));
        result
    }

    fn commit_lambda(&mut self, node: Node<'a>, invoke: Found<'a>) {
        let targets: Vec<Ty<'a>> = invoke.member.params.iter().map(|p| invoke.map(p.ty)).collect();
        let params = self.lambda_params(node, &targets);
        let result = self.lambda(node, &params);
        if let Some(t) = node.ty() {
            self.type_syntax(t);
        }
        let ret = self.body_result(invoke.ty(), node.has_modifier("async"));
        if !ret.is_void() {
            for r in result.returns.clone() {
                self.with_lambda_scope(node, |b| b.coerce(r, ret));
            }
        }
    }

    /// `Func`/`Action` for `var f = (int x) => x;` or a method group with one candidate.
    pub(super) fn natural_delegate(&mut self, node: Node<'a>) -> Option<Ty<'a>> {
        let node = node.unparen();
        let (params, ret) = match node.kind() {
            Kind::LambdaExpression => {
                if node.params().any(|p| p.ty().is_none() || p.modifiers().next().is_some()) {
                    return None;
                }
                let params = self.lambda_params(node, &[]);
                let result = self.lambda(node, &params);
                let ret = match node.ty() {
                    Some(t) => Some(self.env().ty(t)),
                    None => result.ty,
                };
                let ret = if node.has_modifier("async") {
                    Some(match ret {
                        Some(t) => self.project.world.generic(Special::TaskT, &[t]),
                        None => self.special(Special::Task),
                    })
                } else {
                    ret
                };
                (params, ret)
            }
            _ => {
                let info = self.info(node).copied().filter(|i| i.flags & METHOD_GROUP != 0)?;
                let m = info.sym.member().filter(|m| m.type_params.is_empty() && !m.params.iter().any(Param::by_ref))?;
                let found = Found { member: m, owner: info.owner };
                let params = m.params.iter().map(|p| found.map(p.ty)).collect();
                (params, Some(found.ty()).filter(|t| !t.is_void()))
            }
        };
        let mut args = params;
        let name = if let Some(r) = ret {
            args.push(r);
            "Func"
        } else {
            "Action"
        };
        self.project.world.find("System", name, args.len()).map(|d| Ty::named(self.project.world, d, &args))
    }

    /// Picks the method of a group that matches a delegate signature.
    fn resolve_group(&mut self, node: Node<'a>, invoke: Found<'a>) -> Option<(Found<'a>, Vec<Ty<'a>>)> {
        let info = self.info(node).copied()?;
        let first = info.sym.member()?;
        let receiver = if info.flags & REDUCED != 0 { Some(info.owner) } else { None };
        let candidates: Vec<Found<'a>> = if receiver.is_some() {
            self.extension_candidates(first.name).into_iter().map(|member| Found { member, owner: Ty::error(self.project.world) }).collect()
        } else {
            self.project_group(first, info.owner)
        };
        let mut wanted: Vec<Ty<'a>> = receiver.into_iter().collect();
        wanted.extend(invoke.member.params.iter().map(|p| invoke.map(p.ty)));
        let ret = invoke.ty();
        let mut best: Option<(u32, Found<'a>, Vec<Ty<'a>>)> = None;
        for c in candidates {
            if c.member.params.len() != wanted.len() {
                continue;
            }
            let mut bounds = vec![Vec::new(); c.member.type_params.len()];
            if info.type_args.is_empty() {
                for (p, w) in c.member.params.iter().zip(&wanted) {
                    self.bound(*w, c.map(p.ty), c.member, Bound::Lower, &mut bounds);
                }
            }
            let type_args: Vec<Ty<'a>> = if info.type_args.is_empty() {
                let Some(fixed) = bounds.iter().map(|b| self.fix(b)).collect::<Option<Vec<_>>>() else { continue };
                fixed
            } else {
                info.type_args.to_vec()
            };
            let map = |t: Ty<'a>| {
                c.map(t).substitute(self.project.world, &|p| c.member.type_params.iter().position(|q| *q == p).and_then(|i| type_args.get(i).copied()))
            };
            let mut score = 0;
            let mut ok = true;
            for (p, w) in c.member.params.iter().zip(&wanted) {
                let t = map(p.ty);
                if t.same(*w) {
                    continue;
                }
                match self.project.implicit(*w, None, t) {
                    Some(Conversion::Reference | Conversion::Unknown) => score += 1,
                    _ => ok = false,
                }
            }
            let result = map(c.member.ty);
            ok &= ret.is_void() && result.is_void()
                || !ret.is_void()
                    && matches!(self.project.implicit(result, None, ret), Some(Conversion::Identity | Conversion::Reference | Conversion::Unknown));
            if ok && best.as_ref().is_none_or(|(s, ..)| score < *s) {
                best = Some((score, c, type_args));
            }
        }
        best.map(|(_, f, a)| (f, a))
    }

    fn project_group(&self, first: MemberRef<'a>, owner: Ty<'a>) -> Vec<Found<'a>> {
        if first.decl.is_some_and(|d| d.is(Kind::LocalFunctionStatement)) {
            return vec![Found { member: first, owner: Ty::error(self.project.world) }];
        }
        self.project.lookup(owner, first.name).into_iter().filter(|f| f.member.is_method()).collect()
    }

    // ---- overload resolution ----

    pub(super) fn resolve(&mut self, candidates: &[Found<'a>], args: &[Arg<'a>], type_args: &[Ty<'a>]) -> Option<Resolved<'a>> {
        self.resolve_with(candidates, args, type_args, None)
    }

    pub(super) fn resolve_extension(&mut self, name: &str, receiver: Ty<'a>, is_type: bool, args: &[Arg<'a>], type_args: &[Ty<'a>]) -> Option<Resolved<'a>> {
        if !receiver.is_known() {
            return None;
        }
        let candidates: Vec<Found<'a>> = self
            .extension_candidates(name)
            .into_iter()
            .filter(|m| m.is_method() && m.flags.has(Flags::RECEIVER_STATIC) == is_type)
            .map(|member| Found { member, owner: Ty::error(self.project.world) })
            .collect();
        self.resolve_with(&candidates, args, type_args, Some(receiver))
    }

    fn resolve_with(&mut self, candidates: &[Found<'a>], args: &[Arg<'a>], type_args: &[Ty<'a>], receiver: Option<Ty<'a>>) -> Option<Resolved<'a>> {
        let mut applicable: Vec<Resolved<'a>> = Vec::new();
        for c in candidates {
            for expanded in [false, true] {
                if expanded && !c.member.params.last().is_some_and(|p| p.is_params()) {
                    continue;
                }
                if let Some(r) = self.applicable(*c, args, type_args, receiver, expanded) {
                    applicable.push(r);
                    break;
                }
            }
        }
        // Methods of a derived class hide applicable ones of its bases.
        if applicable.len() > 1 && receiver.is_none() {
            let owners: Vec<Ty<'a>> = applicable.iter().map(|r| r.found.owner).collect();
            let project = self.project;
            applicable.retain(|r| {
                !owners.iter().any(|o| !o.same(r.found.owner) && !o.is_interface() && !r.found.owner.is_interface() && project.derives_from(*o, r.found.owner))
            });
        }
        if applicable.is_empty() {
            // Error recovery: keep the only plausible candidate so its name still resolves.
            let skip = usize::from(receiver.is_some());
            if receiver.is_some() {
                return None;
            }
            let unknown = args.iter().any(|a| a.ty.has_error());
            let pick = candidates
                .iter()
                .find(|c| c.member.params.len() == args.len() + skip)
                .or_else(|| candidates.first())
                .filter(|_| unknown || candidates.len() == 1)?;
            return Some(Resolved {
                found: *pick,
                type_args: if type_args.is_empty() { vec![Ty::error(self.project.world); pick.member.type_params.len()] } else { type_args.to_vec() },
                mapping: (0..args.len()).collect(),
                expanded: false,
                guess: true,
                conversions: Vec::new(),
                targets: Vec::new(),
                skip,
                receiver: None,
            });
        }
        let mut best = 0;
        for i in 1..applicable.len() {
            if self.better(&applicable[i], &applicable[best], args, receiver) {
                best = i;
            }
        }
        Some(applicable.swap_remove(best))
    }

    fn applicable(&mut self, found: Found<'a>, args: &[Arg<'a>], type_args: &[Ty<'a>], receiver: Option<Ty<'a>>, expanded: bool) -> Option<Resolved<'a>> {
        let member = found.member;
        let skip = usize::from(receiver.is_some());
        let params = member.params;
        if params.len() < skip {
            return None;
        }
        // Map arguments to parameters.
        let mut used = vec![false; params.len()];
        let mut mapping = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            let index = match a.name {
                Some(n) => params.iter().position(|p| p.name == n)?,
                None if expanded && i + skip >= params.len() - 1 => params.len() - 1,
                None => i + skip,
            };
            if index >= params.len() || index < skip || used[index] && !(expanded && index == params.len() - 1) {
                return None;
            }
            used[index] = true;
            mapping.push(index);
        }
        let missing = params.iter().enumerate().skip(skip).any(|(i, p)| !used[i] && !p.is_optional() && !(expanded && i == params.len() - 1));
        if missing || !type_args.is_empty() && type_args.len() != member.type_params.len() {
            return None;
        }
        let param_ty = |i: usize| {
            let t = found.map(params[i].ty);
            if expanded && i == params.len() - 1 { params_element(self.project.world, t) } else { t }
        };
        let type_args = if !type_args.is_empty() {
            type_args.to_vec()
        } else if member.type_params.is_empty() {
            Vec::new()
        } else {
            let wanted: Vec<Ty<'a>> = mapping.iter().map(|i| param_ty(*i)).collect();
            let receiver_param = receiver.map(|r| (r, found.map(params[0].ty)));
            self.infer(member, args, &wanted, receiver_param)?
        };
        let substitute = |t: Ty<'a>| {
            if type_args.is_empty() {
                return t;
            }
            t.substitute(self.project.world, &|p| member.type_params.iter().position(|q| *q == p).and_then(|i| type_args.get(i).copied()))
        };
        if !type_args.is_empty() && !self.satisfies(member, &type_args) {
            return None;
        }
        let mut receiver_target = None;
        if let Some(r) = receiver {
            let target = substitute(found.map(params[0].ty));
            receiver_target = Some(target);
            match self.project.implicit(r, None, target)? {
                Conversion::Identity | Conversion::Reference | Conversion::Boxing | Conversion::Unknown | Conversion::Span | Conversion::Tuple => {}
                _ => return None,
            }
        }
        let mut conversions = Vec::with_capacity(args.len());
        let mut targets = Vec::with_capacity(args.len());
        for (a, i) in args.iter().zip(&mapping) {
            let target = substitute(param_ty(*i));
            let p = &params[*i];
            let conversion = match a.modifier {
                "ref" | "out" => {
                    let matches = if a.modifier == "out" { p.flags.has(Flags::OUT) } else { p.flags.any(Flags::REF | Flags::IN | Flags::REF_READONLY) };
                    if !matches {
                        return None;
                    }
                    if !a.ty.is_known() || target.has_error() || a.ty.same(target) || a.ty.is_dynamic() { Conversion::Identity } else { return None }
                }
                _ => {
                    if p.flags.any(Flags::REF | Flags::OUT) && !p.flags.any(Flags::IN | Flags::REF_READONLY) {
                        return None;
                    }
                    self.classify(a.node, target)?
                }
            };
            conversions.push(conversion);
            targets.push(target);
        }
        Some(Resolved { found, type_args, mapping, expanded, guess: false, conversions, targets, skip, receiver: receiver_target })
    }

    fn satisfies(&self, member: MemberRef<'a>, type_args: &[Ty<'a>]) -> bool {
        member.type_params.iter().zip(type_args).all(|(p, t)| {
            if t.has_error() {
                return true;
            }
            if t.is_any_pointer() {
                return false;
            }
            let c = p.constraints();
            if c.class && !t.is_reference_type() || c.value && (!t.is_value_type() || t.nullable_underlying().is_some()) {
                return false;
            }
            c.types.iter().all(|k| {
                let k = k.substitute(self.project.world, &|p| member.type_params.iter().position(|q| *q == p).and_then(|i| type_args.get(i).copied()));
                k.has_error()
                    || matches!(
                        self.project.implicit(*t, None, k),
                        Some(Conversion::Identity | Conversion::Reference | Conversion::Boxing | Conversion::Unknown)
                    )
            })
        })
    }

    /// Whether `a` is a better candidate than `b`.
    fn better(&mut self, a: &Resolved<'a>, b: &Resolved<'a>, args: &[Arg<'a>], receiver: Option<Ty<'a>>) -> bool {
        let priority = |r: &Resolved<'a>| r.found.member.attribute("OverloadResolutionPriorityAttribute").and_then(|a| a.const_arg(0)?.as_int()).unwrap_or(0);
        if std::ptr::eq(a.found.member.container, b.found.member.container) {
            let (x, y) = (priority(a), priority(b));
            if x != y {
                return x > y;
            }
        }
        let (mut wins, mut losses) = (0, 0);
        if let (Some(source), Some(x), Some(y)) = (receiver, a.receiver, b.receiver) {
            // Identity beats the span preference, including Span<T> vs ReadOnlySpan<T>.
            let is_span = |t: Ty<'a>| matches!(t.special(), Special::ReadOnlySpan | Special::Span);
            let order = source.same(x).cmp(&source.same(y)).then_with(|| {
                if x.element().is_some() || y.element().is_some() || is_span(x) == is_span(y) { self.better_target(x, y) } else { is_span(x).cmp(&is_span(y)) }
            });
            match order {
                std::cmp::Ordering::Greater => wins += 1,
                std::cmp::Ordering::Less => losses += 1,
                std::cmp::Ordering::Equal => {}
            }
        }
        for (i, arg) in args.iter().enumerate() {
            match self.better_conversion(arg, (a.targets[i], a.conversions[i]), (b.targets[i], b.conversions[i])) {
                std::cmp::Ordering::Greater => wins += 1,
                std::cmp::Ordering::Less => losses += 1,
                std::cmp::Ordering::Equal => {}
            }
        }
        if wins != losses && (wins == 0 || losses == 0) {
            return wins > 0;
        }
        let generic = |r: &Resolved<'a>| !r.found.member.type_params.is_empty();
        if generic(a) != generic(b) {
            return generic(b);
        }
        if a.expanded != b.expanded {
            return b.expanded;
        }
        let defaults = |r: &Resolved<'a>| r.found.member.params.len() - r.skip > args.len() && !r.expanded;
        if defaults(a) != defaults(b) {
            return defaults(b);
        }
        // More specific declared parameter types.
        let specificity = |r: &Resolved<'a>| r.found.member.params.iter().map(|p| depth(p.ty)).sum::<usize>();
        let (x, y) = (specificity(a), specificity(b));
        if x != y {
            return x > y;
        }
        a.found.member.params.len() < b.found.member.params.len() && a.expanded
    }

    fn better_conversion(&mut self, arg: &Arg<'a>, a: (Ty<'a>, Conversion), b: (Ty<'a>, Conversion)) -> std::cmp::Ordering {
        use std::cmp::Ordering::{Equal, Greater, Less};
        let (x, y) = (a.0, b.0);
        if x.same(y) {
            return Equal;
        }
        let exact = |t: Ty<'a>| arg.ty.is_known() && arg.ty.same(t);
        match (exact(x), exact(y)) {
            (true, false) => return Greater,
            (false, true) => return Less,
            _ => {}
        }
        if arg.node.unparen().is(Kind::InterpolatedStringExpression) {
            let constant = self.info(arg.node).is_some_and(|i| i.constant.is_some());
            match (is_handler(x), is_handler(y)) {
                (true, false) if !constant => return Greater,
                (false, true) if !constant => return Less,
                _ => {}
            }
        }
        if let Some((p, q)) = self.delegate_invoke(x).zip(self.delegate_invoke(y)).filter(|_| arg.node.unparen().kind().is_lambda()) {
            let (r, s) = (p.ty(), q.ty());
            if r.is_void() != s.is_void() {
                return if s.is_void() { Greater } else { Less };
            }
            let params = self.lambda_state.get(&arg.node.unparen().id()).cloned();
            let natural = params.and_then(|p| self.lambdas.get(&(arg.node.unparen().id(), p)).and_then(|l| l.ty));
            let is_async = arg.node.unparen().has_modifier("async");
            let (r, s) = (self.body_result(r, is_async), self.body_result(s, is_async));
            if let Some(n) = natural.filter(|n| n.is_known()) {
                match (n.same(r), n.same(s)) {
                    (true, false) => return Greater,
                    (false, true) => return Less,
                    _ => {}
                }
            }
            return self.better_target(r, s);
        }
        if arg.node.unparen().is(Kind::CollectionExpression) {
            let rank = |t: Ty<'a>| match t.special() {
                Special::ReadOnlySpan => 3,
                Special::Span => 2,
                _ if t.element().is_some() => 1,
                _ => 0,
            };
            if rank(x) != rank(y) {
                return rank(x).cmp(&rank(y));
            }
        }
        // First-class spans beat other reference conversions.
        match (a.1, b.1) {
            (Conversion::Span, c) if c != Conversion::Span && c != Conversion::Identity => return Greater,
            (c, Conversion::Span) if c != Conversion::Span && c != Conversion::Identity => return Less,
            _ => {}
        }
        self.better_target(x, y)
    }

    fn better_target(&self, x: Ty<'a>, y: Ty<'a>) -> std::cmp::Ordering {
        use std::cmp::Ordering::{Equal, Greater, Less};
        if x.same(y) {
            return Equal;
        }
        if x.is(Special::ReadOnlySpan) && y.is(Special::Span) {
            return Greater;
        }
        if x.is(Special::Span) && y.is(Special::ReadOnlySpan) {
            return Less;
        }
        let forward = self.project.implicit(x, None, y).is_some_and(|c| c != Conversion::Unknown);
        let backward = self.project.implicit(y, None, x).is_some_and(|c| c != Conversion::Unknown);
        match (forward, backward) {
            (true, false) => return Greater,
            (false, true) => return Less,
            _ => {}
        }
        if let (Some(a), Some(b)) = (x.args().first(), y.args().first()) {
            if x.is(Special::TaskT) && y.is(Special::TaskT) {
                return self.better_target(*a, *b);
            }
        }
        let signed = |t: Ty<'a>| matches!(t.strip_nullable().special(), Special::SByte | Special::Int16 | Special::Int32 | Special::Int64 | Special::IntPtr);
        let unsigned =
            |t: Ty<'a>| matches!(t.strip_nullable().special(), Special::Byte | Special::UInt16 | Special::UInt32 | Special::UInt64 | Special::UIntPtr);
        if signed(x) && unsigned(y) {
            Greater
        } else if unsigned(x) && signed(y) {
            Less
        } else {
            Equal
        }
    }

    pub(super) fn coerce_arguments(&mut self, r: &Resolved<'a>, args: &[Arg<'a>]) {
        for (i, a) in args.iter().enumerate() {
            if r.guess {
                let ty = r.found.member.params.get(r.mapping[i]).map_or_else(|| Ty::error(self.project.world), |p| r.param_ty(p.ty));
                let ty = if ty.has_error() || a.ty.is_typeless() && self.classify(a.node, ty).is_none() { Ty::error(self.project.world) } else { ty };
                self.coerce(a.node, ty);
            } else {
                self.coerce(a.node, r.targets[i]);
            }
        }
    }

    pub(super) fn commit_call(&mut self, node: Node<'a>, r: &Resolved<'a>, args: &[Arg<'a>], ty: Ty<'a>) {
        self.coerce_arguments(r, args);
        let arena = self.project.world.arena;
        let slot = self.slot(node);
        slot.ty = ty;
        slot.target = ty;
        slot.sym = Sym::Member(r.found.member);
        slot.owner = r.found.owner;
        slot.type_args = alloc_slice(arena, &r.type_args);
        slot.flags = if r.guess { GUESS } else { 0 } | if r.expanded { EXPANDED } else { 0 };
    }

    // ---- inference ----

    /// Type arguments that make the first parameter of an extension accept `receiver`.
    pub(super) fn infer_receiver(&self, member: MemberRef<'a>, param: Ty<'a>, receiver: Ty<'a>) -> Option<Vec<Ty<'a>>> {
        let mut bounds = vec![Vec::new(); member.type_params.len()];
        self.bound(receiver, param, member, Bound::Lower, &mut bounds);
        let args: Vec<Ty<'a>> = bounds.iter().map(|b| self.fix(b).unwrap_or_else(|| Ty::error(self.project.world))).collect();
        let target = param.substitute(self.project.world, &|p| member.type_params.iter().position(|q| *q == p).map(|i| args[i]));
        let ok = matches!(
            self.project.implicit(receiver, None, target)?,
            Conversion::Identity | Conversion::Reference | Conversion::Boxing | Conversion::Span | Conversion::Unknown | Conversion::Tuple
        );
        // An unknown conversion caused by unfixed parameters still needs the shape to match.
        let shape = param.is_type_param() || param.def().is_none_or(|d| self.project.as_instance_of(receiver, d).is_some() || !target.has_error());
        (ok && shape && (args.is_empty() || self.satisfies(member, &args))).then_some(args)
    }

    fn infer(&mut self, member: MemberRef<'a>, args: &[Arg<'a>], params: &[Ty<'a>], receiver: Option<(Ty<'a>, Ty<'a>)>) -> Option<Vec<Ty<'a>>> {
        let count = member.type_params.len();
        let mut bounds: Vec<Vec<(Ty<'a>, Bound)>> = vec![Vec::new(); count];
        let mut fixed: Vec<Option<Ty<'a>>> = vec![None; count];
        if let Some((from, to)) = receiver {
            self.bound(from, to, member, Bound::Lower, &mut bounds);
        }
        let mut pending: Vec<usize> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let exact = matches!(a.modifier, "ref" | "out");
            match a.ty.kind {
                TyKind::Typeless => pending.push(i),
                TyKind::Null | TyKind::Default => {}
                _ => self.expression_bound(a.node, params[i], member, if exact { Bound::Exact } else { Bound::Lower }, &mut bounds),
            }
        }
        loop {
            let mut progress = false;
            let mut still = Vec::new();
            for i in std::mem::take(&mut pending) {
                let node = args[i].node.unparen();
                let done = match node.kind() {
                    k if k.is_lambda() => self.infer_lambda(node, params[i], member, &mut bounds, &mut fixed),
                    Kind::CollectionExpression => {
                        if let Some(e) = self.collection_element(params[i]).or_else(|| params[i].args().first().copied()) {
                            for c in node.named().collect::<Vec<_>>() {
                                let from = self.known_ty(c);
                                if from.is_known() {
                                    self.bound(from, e, member, Bound::Lower, &mut bounds);
                                }
                            }
                        }
                        true
                    }
                    Kind::ConditionalExpression | Kind::SwitchExpression => true,
                    _ => self.infer_group(node, params[i], member, &mut bounds, &mut fixed),
                };
                if done { progress = true } else { still.push(i) }
            }
            pending = still;
            if pending.is_empty() || !progress {
                break;
            }
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            out.push(match fixed[i] {
                Some(t) => t,
                None => self.fix(&bounds[i])?,
            });
        }
        Some(out)
    }

    fn expression_bound(&self, node: Node<'a>, to: Ty<'a>, member: MemberRef<'a>, kind: Bound, bounds: &mut Vec<Vec<(Ty<'a>, Bound)>>) {
        let node = node.unparen();
        if let (Kind::TupleExpression, TyKind::Tuple(targets, _)) = (node.kind(), to.strip_nullable().kind) {
            for (p, t) in node.find_all(Kind::Argument).filter_map(Node::expr).zip(targets) {
                self.expression_bound(p, *t, member, kind, bounds);
            }
            return;
        }
        let ty = self.known_ty(node);
        if ty.is_known() {
            self.bound(ty, to, member, kind, bounds);
        }
    }

    /// Fixes the parameters `ty` mentions and returns the substituted type.
    fn fix_all(&self, ty: Ty<'a>, member: MemberRef<'a>, bounds: &[Vec<(Ty<'a>, Bound)>], fixed: &mut [Option<Ty<'a>>]) -> Option<Ty<'a>> {
        for (i, p) in member.type_params.iter().enumerate() {
            if fixed[i].is_none() && ty.contains_param(&|q| q == *p) {
                fixed[i] = Some(self.fix(&bounds[i])?);
            }
        }
        Some(ty.substitute(self.project.world, &|p| member.type_params.iter().position(|q| *q == p).and_then(|i| fixed[i])))
    }

    fn infer_lambda(
        &mut self,
        node: Node<'a>,
        to: Ty<'a>,
        member: MemberRef<'a>,
        bounds: &mut Vec<Vec<(Ty<'a>, Bound)>>,
        fixed: &mut [Option<Ty<'a>>],
    ) -> bool {
        let Some(invoke) = self.delegate_invoke(to) else {
            return true;
        };
        let inputs: Vec<Ty<'a>> = invoke.member.params.iter().map(|p| invoke.map(p.ty)).collect();
        if node.params().count() != inputs.len() && !(node.is(Kind::AnonymousMethodExpression) && node.child(Field::Parameters).is_none()) {
            return true;
        }
        let mut params = Vec::new();
        for (i, p) in node.params().collect::<Vec<_>>().into_iter().enumerate() {
            match p.ty().filter(|t| !t.is(Kind::ImplicitType)) {
                Some(t) => {
                    let ty = self.env().ty(t);
                    self.bound(ty, inputs[i], member, Bound::Exact, bounds);
                    params.push(ty);
                }
                None => match self.fix_all(inputs[i], member, bounds, fixed) {
                    Some(t) => params.push(t),
                    None => return false,
                },
            }
        }
        let output = invoke.ty();
        if output.is_void() || !output.contains_param(&|p| member.type_params.contains(&p)) {
            return true;
        }
        let result = self.lambda(node, &params);
        if let Some(ty) = result.ty.filter(|t| t.is_known() || t.is_error()) {
            let is_async = node.has_modifier("async");
            let target = self.body_result(output, is_async);
            let target = if is_async && output.is_type_param() {
                // `Func<T>` with an async lambda: T is the task itself.
                let task = self.project.world.generic(Special::TaskT, &[ty]);
                self.bound(task, output, member, Bound::Lower, bounds);
                return true;
            } else {
                target
            };
            self.bound(ty, target, member, Bound::Lower, bounds);
        } else if result.ty.is_none() && node.has_modifier("async") && output.is_type_param() {
            self.bound(self.special(Special::Task), output, member, Bound::Lower, bounds);
        }
        true
    }

    fn infer_group(&mut self, node: Node<'a>, to: Ty<'a>, member: MemberRef<'a>, bounds: &mut Vec<Vec<(Ty<'a>, Bound)>>, fixed: &mut [Option<Ty<'a>>]) -> bool {
        let Some(info) = self.info(node).copied().filter(|i| i.flags & METHOD_GROUP != 0) else { return true };
        let Some(invoke) = self.delegate_invoke(to) else { return true };
        let Some(first) = info.sym.member() else { return true };
        let inputs: Vec<Ty<'a>> = invoke.member.params.iter().map(|p| invoke.map(p.ty)).collect();
        let mut resolved = Vec::new();
        for i in &inputs {
            match self.fix_all(*i, member, bounds, fixed) {
                Some(t) => resolved.push(t),
                None => {
                    // A lone non-generic method determines its own parameter types.
                    let group = self.project_group(first, info.owner);
                    if let [only] = group[..] {
                        if only.member.type_params.is_empty() && only.member.params.len() == inputs.len() {
                            for (p, i) in only.member.params.iter().zip(&inputs) {
                                self.bound(only.map(p.ty), *i, member, Bound::Exact, bounds);
                            }
                            self.bound(only.ty(), invoke.ty(), member, Bound::Lower, bounds);
                            return true;
                        }
                    }
                    return false;
                }
            }
        }
        let output = invoke.ty();
        if output.is_void() {
            return true;
        }
        let skip = usize::from(info.flags & REDUCED != 0);
        for c in self.project_group(first, info.owner) {
            if c.member.params.len() != resolved.len() + skip {
                continue;
            }
            let mut inner = vec![Vec::new(); c.member.type_params.len()];
            for (p, t) in c.member.params[skip..].iter().zip(&resolved) {
                self.bound(*t, c.map(p.ty), c.member, Bound::Lower, &mut inner);
            }
            let args: Vec<Ty<'a>> = if info.type_args.is_empty() {
                inner.iter().map(|b| self.fix(b).unwrap_or_else(|| Ty::error(self.project.world))).collect()
            } else {
                info.type_args.to_vec()
            };
            let map =
                |t: Ty<'a>| c.map(t).substitute(self.project.world, &|p| c.member.type_params.iter().position(|q| *q == p).and_then(|i| args.get(i).copied()));
            if c.member.params[skip..].iter().zip(&resolved).all(|(p, t)| self.project.implicit(*t, None, map(p.ty)).is_some()) {
                self.bound(map(c.member.ty), output, member, Bound::Lower, bounds);
                break;
            }
        }
        true
    }

    /// Collects bounds on the type parameters of `member` from a conversion `from -> to`.
    fn bound(&self, from: Ty<'a>, to: Ty<'a>, member: MemberRef<'a>, kind: Bound, bounds: &mut Vec<Vec<(Ty<'a>, Bound)>>) {
        match to.kind {
            TyKind::Param(p) => {
                if let Some(i) = member.type_params.iter().position(|q| *q == p) {
                    // `T?` strips the annotation or Nullable wrapper it matches.
                    let from = if to.ann == Ann::Nullable && from.is_reference_type() { from.with_ann(self.project.world, Ann::NotNull) } else { from };
                    if !bounds[i].contains(&(from, kind)) {
                        bounds[i].push((from, kind));
                    }
                }
            }
            TyKind::Array(e, r) => {
                if let TyKind::Array(f, s) = from.kind {
                    if r == s {
                        self.bound(f, e, member, if f.is_reference_type() { kind } else { Bound::Exact }, bounds);
                    }
                }
            }
            TyKind::Pointer(e) => {
                if let TyKind::Pointer(f) = from.kind {
                    self.bound(f, e, member, Bound::Exact, bounds);
                }
            }
            TyKind::Tuple(elements, _) => {
                if let TyKind::Tuple(others, _) = from.kind {
                    for (f, t) in others.iter().zip(elements) {
                        self.bound(*f, *t, member, kind, bounds);
                    }
                }
            }
            TyKind::Named(def, args) if !args.is_empty() => {
                if def.special == Special::Nullable {
                    self.bound(from.strip_nullable(), args[0], member, kind, bounds);
                    return;
                }
                if matches!(def.special, Special::Span | Special::ReadOnlySpan) {
                    if let Some(e) = from.element().or_else(|| from.is(Special::Span).then(|| from.args()[0])) {
                        self.bound(
                            e,
                            args[0],
                            member,
                            if def.special == Special::ReadOnlySpan && e.is_reference_type() { Bound::Lower } else { Bound::Exact },
                            bounds,
                        );
                        return;
                    }
                    if from.is_string() && def.special == Special::ReadOnlySpan {
                        self.bound(self.special(Special::Char), args[0], member, Bound::Exact, bounds);
                        return;
                    }
                }
                let source = if kind == Bound::Upper {
                    // `from` is less derived than the target: compare constructed forms directly.
                    (from.def() == Some(def)).then_some(from)
                } else {
                    self.project.as_instance_of(from, def)
                };
                let Some(source) = source else { return };
                for ((f, t), p) in source.args().iter().zip(args).zip(def.all_type_params()) {
                    let inner = if !f.is_reference_type() || kind == Bound::Exact {
                        Bound::Exact
                    } else if p.variance.has(Flags::OUT) {
                        kind
                    } else if p.variance.has(Flags::IN) {
                        if kind == Bound::Lower { Bound::Upper } else { Bound::Lower }
                    } else {
                        Bound::Exact
                    };
                    self.bound(*f, *t, member, inner, bounds);
                }
            }
            _ => {}
        }
    }

    fn fix(&self, bounds: &[(Ty<'a>, Bound)]) -> Option<Ty<'a>> {
        if bounds.iter().any(|(t, _)| t.is_error()) {
            return Some(Ty::error(self.project.world));
        }
        let ok = |c: Ty<'a>| {
            bounds.iter().all(|(t, k)| match k {
                Bound::Exact => t.same(c),
                Bound::Lower => t.same(c) || self.project.implicit(*t, None, c).is_some_and(|v| !matches!(v, Conversion::User)),
                Bound::Upper => t.same(c) || self.project.implicit(c, None, *t).is_some_and(|v| !matches!(v, Conversion::User)),
            })
        };
        let mut best: Option<Ty<'a>> = None;
        for (c, _) in bounds {
            if ok(*c) {
                best = match best {
                    None => Some(*c),
                    Some(b) if b.same(*c) => Some(if c.ann == Ann::Nullable { *c } else { b }),
                    Some(b) if self.project.implicit(b, None, *c).is_some() => Some(*c),
                    b => b,
                };
            }
        }
        best
    }
}

fn is_handler<'a>(ty: Ty<'a>) -> bool {
    ty.def().is_some_and(|d| d.attribute("InterpolatedStringHandlerAttribute").is_some())
}

/// Element type of a `params` collection.
fn params_element<'a>(world: &'a World<'a>, ty: Ty<'a>) -> Ty<'a> {
    match ty.kind {
        TyKind::Array(e, _) => e,
        TyKind::Named(_, args) if args.len() == 1 => args[0],
        _ => Ty::error(world),
    }
}

/// Structural size, used to prefer `IEnumerable<T>` over `T`.
fn depth<'a>(ty: Ty<'a>) -> usize {
    match ty.kind {
        TyKind::Param(_) => 0,
        TyKind::Named(_, args) | TyKind::Tuple(args, _) => 1 + args.iter().map(|a| depth(*a)).sum::<usize>(),
        TyKind::Array(e, _) | TyKind::Pointer(e) => 1 + depth(e),
        _ => 1,
    }
}
