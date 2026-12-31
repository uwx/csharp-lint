//! Expressions.

use super::*;
use crate::constant::{fold, number_value, shift, string_value, wrap};
use crate::relations::{Conversion, converted_constant, lift_null};
use crate::ty::alloc_slice;
use crate::world::{UsingTarget, name_and_arity};

impl<'a> Binder<'a> {
    /// Binds an expression without a target type and returns its natural type.
    pub(super) fn value(&mut self, node: Node<'a>) -> Ty<'a> {
        let ty = self.value_inner(node);
        if self.info(node).is_none() {
            self.set(node, ty, Sym::None);
        }
        ty
    }

    fn opt(&mut self, node: Option<Node<'a>>) -> Ty<'a> {
        node.map_or_else(|| Ty::error(self.project.world), |n| self.value(n))
    }

    fn value_inner(&mut self, node: Node<'a>) -> Ty<'a> {
        match node.kind() {
            Kind::NullLiteral => {
                let ty = self.set(node, Ty::null(self.project.world), Sym::None);
                self.set_constant(node, Some(Const::Null));
                ty
            }
            Kind::BooleanLiteral => {
                let ty = self.set(node, self.special(Special::Boolean), Sym::None);
                self.set_constant(node, Some(Const::Bool(node.text() == "true")));
                ty
            }
            k if k.is_string_literal() => match string_value(node) {
                Some(s) => {
                    let ty = self.set(node, self.special(Special::String).with_ann(self.project.world, Ann::NotNull), Sym::None);
                    self.set_constant(node, Some(Const::Str(s)));
                    ty
                }
                None => {
                    let ty = self.project.world.generic(Special::ReadOnlySpan, &[self.special(Special::Byte)]);
                    self.set(node, ty, Sym::None)
                }
            },
            k if k.is_literal() => {
                let (value, special) = number_value(node).map_or((None, Special::Int32), |(v, s)| (Some(v), s));
                let ty = self.set(node, self.special(special), Sym::None);
                self.set_constant(node, value);
                ty
            }
            Kind::InterpolatedStringExpression => self.interpolated(node),
            Kind::ParenthesizedExpression => {
                let Some(inner) = node.expr() else { return Ty::error(self.project.world) };
                let ty = self.value(inner);
                let copied = self.info(inner).copied();
                self.set(node, ty, Sym::None);
                if let Some(i) = copied {
                    self.slot(node).constant = i.constant;
                }
                ty
            }
            Kind::Identifier | Kind::GenericName => self.simple_name(node),
            Kind::PredefinedType => {
                let ty = self.env().ty(node);
                self.set(node, ty, ty.def().map_or(Sym::None, Sym::Type));
                self.slot(node).flags = TYPE_NAME;
                ty
            }
            Kind::AliasQualifiedName | Kind::NullableType | Kind::ArrayType | Kind::QualifiedName => {
                let ty = self.type_syntax(node);
                self.slot(node).flags |= TYPE_NAME;
                ty
            }
            Kind::This => {
                let ty = self.this_type();
                self.set(node, ty, Sym::None)
            }
            Kind::Base => {
                let ty = self.enclosing.and_then(|t| self.project.base_of(t.self_ty())).unwrap_or_else(|| Ty::error(self.project.world));
                self.set(node, ty.with_ann(self.project.world, Ann::NotNull), Sym::None)
            }
            Kind::MemberAccessExpression => self.member_access(node),
            Kind::MemberBindingExpression => {
                let receiver = self.conditional.last().copied().unwrap_or_else(|| Ty::error(self.project.world));
                let Some(name) = node.name() else { return Ty::error(self.project.world) };
                let ty = self.access(node, name, receiver, false);
                self.copy(name, node);
                ty
            }
            Kind::ElementBindingExpression => {
                let receiver = self.conditional.last().copied().unwrap_or_else(|| Ty::error(self.project.world));
                self.element_access(node, receiver)
            }
            Kind::ConditionalAccessExpression => {
                let receiver = self.opt(node.expr());
                self.conditional.push(receiver.strip_nullable().with_ann(self.project.world, Ann::NotNull));
                let inner = self.opt(node.child(Field::Value));
                self.conditional.pop();
                let ty = if inner.is_known() && !inner.is_void() { lift_null(self.project, inner) } else { inner };
                self.set(node, ty, Sym::None)
            }
            Kind::ElementAccessExpression => {
                let receiver = self.opt(node.expr());
                self.element_access(node, receiver)
            }
            Kind::InvocationExpression => self.invocation(node),
            Kind::ObjectCreationExpression => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t)).with_ann(self.project.world, Ann::NotNull);
                self.creation_call(node, ty);
                self.slot(node).ty = ty;
                self.slot(node).target = ty;
                if let Some(init) = node.child(Field::Initializer) {
                    self.object_initializer(init, ty);
                }
                ty
            }
            Kind::ImplicitObjectCreationExpression => {
                self.set(node, Ty::typeless(self.project.world), Sym::None);
                for a in node.args().filter_map(Node::expr).collect::<Vec<_>>() {
                    self.value(a);
                }
                Ty::typeless(self.project.world)
            }
            Kind::AnonymousObjectCreationExpression => {
                let mut names = Vec::new();
                let mut types = Vec::new();
                for m in node.find_all(Kind::AnonymousObjectMember).collect::<Vec<_>>() {
                    let ty = self.opt(m.expr());
                    types.push(self.inferred_part(ty));
                    names.push(m.name().or_else(|| m.expr().and_then(inferred_name)).map(identifier));
                }
                // Anonymous types behave like named tuples for member access.
                let ty = Ty::tuple(self.project.world, &types, &names);
                self.set(node, ty, Sym::None)
            }
            Kind::ArrayCreationExpression => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t)).with_ann(self.project.world, Ann::NotNull);
                if let Some(init) = node.child(Field::Initializer) {
                    self.array_initializer(init, ty);
                }
                self.set(node, ty, Sym::None)
            }
            Kind::ImplicitArrayCreationExpression => {
                let elements: Vec<Node<'a>> = node.child(Field::Initializer).into_iter().flat_map(Node::named).collect();
                let rank = node.find(Kind::ArrayRankSpecifier).map_or(1, |r| r.find_all(Kind::Comma).count() as u8 + 1);
                let element = self.best_common(&elements).unwrap_or_else(|| Ty::error(self.project.world));
                for e in &elements {
                    self.coerce(*e, element);
                }
                self.set(node, Ty::array(self.project.world, element, rank).with_ann(self.project.world, Ann::NotNull), Sym::None)
            }
            Kind::StackallocExpression => {
                let element = match node.ty() {
                    Some(t) => self.type_syntax(t).element().unwrap_or_else(|| Ty::error(self.project.world)),
                    None => {
                        let elements: Vec<Node<'a>> = node.child(Field::Initializer).into_iter().flat_map(Node::named).collect();
                        self.best_common(&elements).unwrap_or_else(|| Ty::error(self.project.world))
                    }
                };
                if let Some(init) = node.child(Field::Initializer).filter(|_| node.ty().is_some()) {
                    self.array_initializer(init, Ty::array(self.project.world, element, 1));
                }
                // The natural type of a `var` local is a pointer; everywhere else it is a span.
                let declarator = node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent);
                let ty = if declarator.and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType) || t.is(Kind::PointerType)) {
                    Ty::pointer(self.project.world, element)
                } else {
                    self.project.world.generic(Special::Span, &[element])
                };
                self.set(node, ty, Sym::None)
            }
            Kind::InitializerExpression => {
                for e in node.named().collect::<Vec<_>>() {
                    self.value(e);
                }
                self.set(node, Ty::typeless(self.project.world), Sym::None)
            }
            Kind::CollectionExpression => {
                for e in node.named().collect::<Vec<_>>() {
                    match e.kind() {
                        Kind::SpreadElement => {
                            let source = self.opt(e.expr());
                            let element = self.element_type(source, false);
                            self.set(e, element, Sym::None);
                        }
                        Kind::WithElement => {
                            for a in e.args().filter_map(Node::expr).collect::<Vec<_>>() {
                                self.value(a);
                            }
                        }
                        _ => {
                            self.value(e);
                        }
                    }
                }
                self.set(node, Ty::typeless(self.project.world), Sym::None)
            }
            Kind::CastExpression => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                let Some(e) = node.expr() else { return ty };
                let source = self.value(e);
                let user = if self.needs_target(e) {
                    self.coerce(e, ty);
                    None
                } else if source.is_known() && self.project.implicit(source, None, ty).is_none_or(|c| matches!(c, Conversion::User)) {
                    self.project.user_defined(source, None, ty, true).filter(|_| !(numeric_like(source) && numeric_like(ty)))
                } else {
                    None
                };
                let constant = self.info(e).and_then(|i| i.constant).and_then(|c| converted_constant(c, ty));
                self.set(node, ty, user.map_or(Sym::None, Sym::Member));
                if user.is_none() {
                    self.set_constant(node, constant);
                }
                ty
            }
            Kind::AsExpression => {
                self.opt(node.expr());
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                let ty = if ty.is_reference_type() || ty.is_type_param() { ty.with_ann(self.project.world, Ann::Nullable) } else { ty };
                self.set(node, ty, Sym::None)
            }
            Kind::IsExpression => {
                self.opt(node.expr());
                if let Some(t) = node.ty() {
                    self.type_syntax(t);
                    // `x is Constant` parses as a type test.
                    if self.known_ty(t).is_error() {
                        self.value(t);
                    }
                }
                self.set(node, self.special(Special::Boolean), Sym::None)
            }
            Kind::IsPatternExpression => {
                let input = self.opt(node.expr());
                if let Some(p) = node.child(Field::Pattern) {
                    self.pattern(p, input);
                }
                self.set(node, self.special(Special::Boolean), Sym::None)
            }
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression => self.unary(node),
            Kind::BinaryExpression => self.binary(node),
            Kind::AssignmentExpression => self.assignment(node),
            Kind::ConditionalExpression => self.conditional_expression(node),
            Kind::RangeExpression => {
                let index = self.special(Special::Index);
                for e in [node.left(), node.right()].into_iter().flatten() {
                    self.value(e);
                    self.coerce(e, index);
                }
                self.set(node, self.special(Special::Range), Sym::None)
            }
            Kind::AwaitExpression => {
                let source = self.opt(node.expr());
                let ty = self.awaited(source);
                self.set(node, ty, Sym::None)
            }
            Kind::ThrowExpression => {
                self.opt(node.expr());
                self.set(node, Ty::typeless(self.project.world), Sym::None)
            }
            Kind::RefExpression => {
                let ty = self.opt(node.expr());
                self.set(node, ty, Sym::None)
            }
            Kind::DeclarationExpression => {
                // `out T x` with an explicit type; `var` waits for its target.
                match node.ty() {
                    Some(t) if t.is(Kind::ImplicitType) => self.set(node, Ty::typeless(self.project.world), Sym::None),
                    Some(t) => {
                        let ty = self.type_syntax(t);
                        if let Some(n) = node.name() {
                            self.declare(identifier(n), LocalKind::Out, ty, node);
                        }
                        self.set(node, ty, Sym::None)
                    }
                    None => Ty::error(self.project.world),
                }
            }
            Kind::TupleExpression => {
                let args: Vec<Node<'a>> = node.find_all(Kind::Argument).collect();
                let mut types = Vec::new();
                let mut names = Vec::new();
                for a in &args {
                    types.push(self.opt(a.expr()));
                    names.push(a.name().or_else(|| a.expr().and_then(inferred_name)).map(identifier));
                }
                self.set(node, Ty::tuple(self.project.world, &types, &names), Sym::None)
            }
            Kind::LambdaExpression | Kind::AnonymousMethodExpression => {
                self.set(node, Ty::typeless(self.project.world), Sym::None);
                Ty::typeless(self.project.world)
            }
            Kind::SwitchExpression => self.switch_expression(node),
            Kind::WithExpression => {
                let ty = self.opt(node.expr());
                if let Some(init) = node.child(Field::Initializer) {
                    self.object_initializer(init, ty);
                }
                self.set(node, ty, Sym::None)
            }
            Kind::QueryExpression => {
                let ty = self.scoped(|b| b.query(node, Ty::error(self.project.world)));
                self.set(node, ty, Sym::None)
            }
            Kind::TypeofExpression => {
                if let Some(t) = node.ty() {
                    self.type_syntax(t);
                }
                self.set(node, self.special(Special::Type).with_ann(self.project.world, Ann::NotNull), Sym::None)
            }
            Kind::SizeofExpression => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                self.set(node, self.special(Special::Int32), Sym::None);
                let size = match ty.special() {
                    Special::SByte | Special::Byte | Special::Boolean => Some(1),
                    Special::Int16 | Special::UInt16 | Special::Char => Some(2),
                    Special::Int32 | Special::UInt32 | Special::Single => Some(4),
                    Special::Int64 | Special::UInt64 | Special::Double => Some(8),
                    Special::Decimal => Some(16),
                    _ => None,
                };
                self.set_constant(node, size.map(Const::Int));
                self.known_ty(node)
            }
            Kind::DefaultExpression => {
                let Some(t) = node.ty() else {
                    return self.set(node, Ty::new(self.project.world, TyKind::Default, Ann::Nullable), Sym::None);
                };
                let ty = self.type_syntax(t);
                let ty = if ty.is_reference_type() || ty.is_type_param() && !ty.is_value_type() { ty.with_ann(self.project.world, Ann::Nullable) } else { ty };
                self.set(node, ty, Sym::None);
                self.set_constant(node, default_constant(ty));
                ty
            }
            Kind::CheckedExpression => {
                let Some(e) = node.expr() else { return Ty::error(self.project.world) };
                let ty = self.value(e);
                let constant = self.info(e).and_then(|i| i.constant);
                self.set(node, ty, Sym::None);
                self.slot(node).constant = constant;
                ty
            }
            _ => {
                for child in node.named().filter(|c| c.kind().is_expression()).collect::<Vec<_>>() {
                    self.value(child);
                }
                Ty::error(self.project.world)
            }
        }
    }

    fn copy(&mut self, from: Node<'a>, to: Node<'a>) {
        if let Some(i) = self.info(from).copied() {
            *self.slot(to) = i;
        }
    }

    fn this_type(&self) -> Ty<'a> {
        // Inside an extension block or classic extension there is no `this`; the enclosing type is right otherwise.
        self.enclosing.map_or_else(|| Ty::error(self.project.world), |t| t.self_ty().with_ann(self.project.world, Ann::NotNull))
    }

    fn interpolated(&mut self, node: Node<'a>) -> Ty<'a> {
        let mut constant = Some(String::new());
        for part in node.named().collect::<Vec<_>>() {
            match part.kind() {
                Kind::StringContent => {
                    if let Some(c) = &mut constant {
                        let text = part.text().replace("{{", "{").replace("}}", "}");
                        let plain = node.first_child().is_some_and(|s| s.text().contains('@') || s.text().ends_with("\"\"\""));
                        c.push_str(&if plain { text } else { constant::unescape(&text).unwrap_or(text) });
                    }
                }
                Kind::Interpolation => {
                    let mut value = None;
                    if let Some(e) = part.expr() {
                        self.value(e);
                        value = self.info(e).and_then(|i| i.constant).and_then(|c| c.as_str()).map(str::to_string);
                    }
                    if let Some(e) = part.find(Kind::InterpolationAlignment).and_then(Node::expr) {
                        self.value(e);
                    }
                    match (&mut constant, value) {
                        (Some(c), Some(v)) if !part.has(Kind::InterpolationFormat) => c.push_str(&v),
                        _ => constant = None,
                    }
                }
                _ => {}
            }
        }
        let ty = self.set(node, self.special(Special::String).with_ann(self.project.world, Ann::NotNull), Sym::None);
        self.set_constant(node, constant.map(Const::Str));
        ty
    }

    // ---- names ----

    fn simple_name(&mut self, node: Node<'a>) -> Ty<'a> {
        let (name, arity) = name_and_arity(node);
        let type_args: Vec<Ty<'a>> =
            node.find(Kind::TypeArgumentList).into_iter().flat_map(Node::named).collect::<Vec<_>>().into_iter().map(|a| self.type_syntax(a)).collect();
        if arity == 0 {
            match self.find_local(name) {
                Some(Entry::Local(l)) => {
                    // A primary constructor parameter is hidden by a member of the same name outside initializers.
                    let primary = l.kind == LocalKind::Parameter && l.decl.parent().and_then(Node::parent).is_some_and(|p| p.kind().is_type_declaration());
                    let initializer = node.ancestors().any(|a| a.is(Kind::FieldDeclaration));
                    if primary && !initializer {
                        if let Some(found) = self.find_member(name) {
                            return self.found(node, &found, &type_args);
                        }
                    }
                    self.set(node, l.ty, Sym::Local(l));
                    self.set_constant(node, l.constant.clone());
                    return l.ty;
                }
                Some(Entry::Function(f)) => return self.method_group(node, f, Ty::error(self.project.world), &[]),
                None => {}
            }
        } else if let Some(Entry::Function(f)) = self.find_local(name) {
            return self.method_group(node, f, Ty::error(self.project.world), &type_args);
        }
        if let Some(found) = self.find_member(name) {
            return self.found(node, &found, &type_args);
        }
        let named = self.env().simple(self.file, name, arity);
        match named {
            Some(Named::Type(_) | Named::Alias(_) | Named::Param(_)) => {
                let ty = self.env().ty(node);
                let sym = match named {
                    Some(Named::Param(p)) => Sym::Param(p),
                    _ => ty.def().map_or(Sym::None, Sym::Type),
                };
                self.set(node, ty, sym);
                self.slot(node).flags = TYPE_NAME;
                return ty;
            }
            Some(Named::Namespace(n)) => {
                self.set(node, Ty::error(self.project.world), Sym::Namespace(n));
                return Ty::error(self.project.world);
            }
            None => {}
        }
        // `using static` members.
        let scopes = self.project.scopes_of(self.file);
        let mut index = Some(self.env_scope);
        while let Some(i) = index {
            let globals = if i == 0 { self.project.global_usings.get() } else { None };
            for u in scopes[i].usings.get().into_iter().flatten().chain(globals.into_iter().flatten()) {
                if let (None, UsingTarget::Type(t)) = (u.alias, u.target) {
                    let found: Vec<Found<'a>> = self.project.lookup(t, name).into_iter().filter(|f| f.member.is_static() && !f.member.is_extension()).collect();
                    if !found.is_empty() {
                        u.mark();
                        return self.found(node, &found, &type_args);
                    }
                }
            }
            index = scopes[i].parent;
        }
        self.set(node, Ty::error(self.project.world), Sym::None)
    }

    fn method_group(&mut self, node: Node<'a>, member: MemberRef<'a>, owner: Ty<'a>, type_args: &[Ty<'a>]) -> Ty<'a> {
        self.set(node, Ty::typeless(self.project.world), Sym::Member(member));
        let arena = self.project.world.arena;
        let info = self.slot(node);
        info.flags = METHOD_GROUP;
        info.owner = owner;
        info.type_args = alloc_slice(arena, type_args);
        Ty::typeless(self.project.world)
    }

    /// Records the result of a member lookup on a name node.
    fn found(&mut self, node: Node<'a>, found: &[Found<'a>], type_args: &[Ty<'a>]) -> Ty<'a> {
        let Some(first) = found.first() else { return self.set(node, Ty::error(self.project.world), Sym::None) };
        if first.member.is_method() {
            return self.method_group(node, first.member, first.owner, type_args);
        }
        let ty = first.ty();
        self.set(node, ty, Sym::Member(first.member));
        self.slot(node).owner = first.owner;
        if first.member.is_const() {
            self.set_constant(node, first.member.constant().cloned());
        }
        ty
    }

    fn member_access(&mut self, node: Node<'a>) -> Ty<'a> {
        let (Some(left), Some(name)) = (node.expr(), node.name()) else { return Ty::error(self.project.world) };
        let receiver = self.value(left);
        // Namespace<'a>-qualified names.
        if let Some(Sym::Namespace(ns)) = self.info(left).map(|i| i.sym) {
            let (text, arity) = name_and_arity(name);
            let named = self.env().member_name(self.file, Named::Namespace(ns), text, arity);
            let ty = match named {
                Some(Named::Type(t)) => {
                    let args: Vec<Ty<'a>> = self.type_arguments(name);
                    let ty = Ty::named(self.project.world, t, &args);
                    self.set(name, ty, Sym::Type(t));
                    self.slot(name).flags = TYPE_NAME;
                    ty
                }
                Some(Named::Namespace(n)) => self.set(name, Ty::error(self.project.world), Sym::Namespace(n)),
                _ => self.set(name, Ty::error(self.project.world), Sym::None),
            };
            self.copy(name, node);
            return ty;
        }
        let mut receiver = receiver;
        if node.op() == "->" {
            if let TyKind::Pointer(t) = receiver.kind {
                receiver = t;
            }
        }
        let is_type = self.info(left).is_some_and(|i| i.flags & TYPE_NAME != 0);
        // `Color Color`: a member whose type has the member's own name may also name the type.
        if !is_type && left.is(Kind::Identifier) && receiver.def().is_some_and(|d| d.name == identifier(left)) {
            let statics = self.project.lookup(receiver, name_and_arity(name).0);
            let nested = receiver.def().and_then(|d| self.env().nested_type(d, name_and_arity(name).0, name_and_arity(name).1));
            if statics.first().is_some_and(|f| f.member.is_static()) || nested.is_some() && statics.is_empty() {
                if let Some(ty) = Some(self.env().ty(left)).filter(|t| t.def() == receiver.def()) {
                    self.set(left, ty, ty.def().map_or(Sym::None, Sym::Type));
                    self.slot(left).flags = TYPE_NAME;
                    let ty = self.access(node, name, ty, true);
                    self.copy(name, node);
                    return ty;
                }
            }
        }
        let ty = self.access(node, name, receiver, is_type);
        self.copy(name, node);
        ty
    }

    fn type_arguments(&mut self, name: Node<'a>) -> Vec<Ty<'a>> {
        let args: Vec<Node<'a>> = name.find(Kind::TypeArgumentList).into_iter().flat_map(Node::named).collect();
        args.into_iter().map(|a| self.type_syntax(a)).collect()
    }

    /// `receiver.name`; records on the name node.
    fn access(&mut self, node: Node<'a>, name: Node<'a>, receiver: Ty<'a>, is_type: bool) -> Ty<'a> {
        let (text, arity) = name_and_arity(name);
        let type_args = self.type_arguments(name);
        if receiver.is_dynamic() {
            return self.set(name, receiver, Sym::None);
        }
        if is_type {
            if let Some(nested) = receiver.def().and_then(|d| self.env().nested_type(d, text, arity)) {
                let mut args = receiver.args().to_vec();
                args.extend(&type_args);
                args.truncate(nested.all_type_params().len());
                let ty = Ty::named(self.project.world, nested, &args);
                self.set(name, ty, Sym::Type(nested));
                self.slot(name).flags = TYPE_NAME;
                return ty;
            }
        } else if let Some(ty) = self.tuple_element(receiver, text) {
            return self.set(name, ty, Sym::None);
        }
        let mut found = self.project.lookup(receiver, text);
        found.retain(|f| arity == 0 || f.member.is_method() && f.member.type_params.len() == arity);
        // Instance members are not reachable through a type name and vice versa.
        if found.iter().any(|f| f.member.is_static() == is_type || f.member.kind == MemberKind::EnumMember) {
            found.retain(|f| f.member.is_static() == is_type || f.member.kind == MemberKind::EnumMember);
        }
        let called = node.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(node));
        let only_non_invocable = called
            && found.first().is_some_and(|f| {
                !f.member.is_method() && !f.ty().is_delegate() && !matches!(f.ty().kind, TyKind::FnPointer(_)) && !f.ty().has_error() && !f.ty().is_dynamic()
            });
        if !found.is_empty() && !only_non_invocable {
            return self.found(name, &found, &type_args);
        }
        if !receiver.is_error() {
            // Extension members.
            let mut candidates = self.extension_candidates(text);
            candidates.retain(|m| m.flags.has(Flags::RECEIVER_STATIC) == is_type);
            for m in &candidates {
                if m.is_property() {
                    if let Some(p) = m.params.first() {
                        if self.infer_receiver(m, p.ty, receiver).is_some() {
                            self.set(name, m.ty, Sym::Member(m));
                            return m.ty;
                        }
                    }
                }
            }
            if let Some(m) = candidates.iter().find(|m| m.is_method() && m.params.first().is_some_and(|p| self.infer_receiver(m, p.ty, receiver).is_some())) {
                self.method_group(name, m, receiver, &type_args);
                self.slot(name).flags |= REDUCED;
                return Ty::typeless(self.project.world);
            }
        }
        self.set(name, Ty::error(self.project.world), Sym::None)
    }

    /// Extension members named `name` that are in scope, innermost namespace first.
    pub(super) fn extension_candidates(&self, name: &str) -> Vec<MemberRef<'a>> {
        let mut out: Vec<MemberRef<'a>> = Vec::new();
        let project = self.project;
        let from_type = |t: TypeRef<'a>, out: &mut Vec<MemberRef<'a>>| {
            if !crate::world::Project::visible_in_file(t, self.file) {
                return;
            }
            for m in t.members().named(name) {
                if m.is_extension() && !out.contains(m) && (project.sees(t) && m.access != Access::Private || Some(t) == self.enclosing) {
                    out.push(m);
                }
            }
        };
        let scopes = project.scopes_of(self.file);
        let mut index = Some(self.env_scope);
        while let Some(i) = index {
            let scope = &scopes[i];
            let mut ns = scope.name;
            loop {
                for t in project.namespace(ns).into_iter().flat_map(|n| &n.extensions) {
                    from_type(t, &mut out);
                }
                if ns.is_empty() || scope.parent.is_some_and(|p| scopes[p].name == ns) {
                    break;
                }
                ns = ns.rsplit_once('.').map_or("", |(o, _)| o);
            }
            let globals = if i == 0 { project.global_usings.get() } else { None };
            for u in scope.usings.get().into_iter().flatten().chain(globals.into_iter().flatten()).filter(|u| u.alias.is_none()) {
                match u.target {
                    UsingTarget::Namespace(n) => {
                        for t in project.namespace(n).into_iter().flat_map(|n| &n.extensions) {
                            from_type(t, &mut out);
                        }
                    }
                    UsingTarget::Type(t) => {
                        if let Some(d) = t.def() {
                            from_type(d, &mut out);
                        }
                    }
                    UsingTarget::Unresolved => {}
                }
            }
            index = scope.parent;
        }
        out
    }

    /// Marks the usings that bring an extension method into scope.
    pub(super) fn mark_extension(&self, member: MemberRef<'a>) {
        let scopes = self.project.scopes_of(self.file);
        let mut index = Some(self.env_scope);
        while let Some(i) = index {
            let mut ns = scopes[i].name;
            loop {
                if ns == member.container.namespace {
                    return;
                }
                if ns.is_empty() {
                    break;
                }
                ns = ns.rsplit_once('.').map_or("", |(o, _)| o);
            }
            index = scopes[i].parent;
        }
        let mut index = Some(self.env_scope);
        while let Some(i) = index {
            let globals = if i == 0 { self.project.global_usings.get() } else { None };
            for u in scopes[i].usings.get().into_iter().flatten().chain(globals.into_iter().flatten()).filter(|u| u.alias.is_none()) {
                let provides = match u.target {
                    UsingTarget::Namespace(n) => n == member.container.namespace,
                    UsingTarget::Type(t) => t.def() == Some(member.container),
                    UsingTarget::Unresolved => false,
                };
                if provides {
                    u.mark();
                    return;
                }
            }
            index = scopes[i].parent;
        }
    }

    fn element_access(&mut self, node: Node<'a>, receiver: Ty<'a>) -> Ty<'a> {
        let args = self.arguments(node.args());
        match receiver.kind {
            TyKind::Array(e, _) => {
                let ranged = args.first().is_some_and(|a| a.ty.is(Special::Range));
                let ty = if ranged { receiver } else { e };
                return self.set(node, ty, Sym::None);
            }
            TyKind::Pointer(t) => return self.set(node, t, Sym::None),
            TyKind::Dynamic => return self.set(node, receiver, Sym::None),
            _ => {}
        }
        let mut found = self.project.lookup(receiver, "this[]");
        if found.is_empty() {
            // Metadata indexers may be declared under their attribute name; they are normalized to `this[]`.
            found = self.project.lookup(receiver, "Item").into_iter().filter(|f| f.member.kind == MemberKind::Indexer).collect();
        }
        // An inline array is a struct whose only field stands for all elements.
        let inline = receiver.def().filter(|d| found.is_empty() && d.attribute("InlineArrayAttribute").is_some());
        if let Some(field) = inline.and_then(|d| d.members().all.iter().find(|m| m.kind == MemberKind::Field && !m.is_static())) {
            let ranged = args.first().is_some_and(|a| a.ty.is(Special::Range));
            let element = self.project.lookup(receiver, field.name).first().map_or_else(|| Ty::error(self.project.world), |f| f.ty());
            return self.set(node, if ranged { Ty::error(self.project.world) } else { element }, Sym::None);
        }
        // Implicit Index/Range support on countable types.
        if let Some(a) = args.first().filter(|a| args.len() == 1 && (a.ty.is(Special::Index) || a.ty.is(Special::Range))) {
            let direct = found.iter().any(|f| f.member.params.first().is_some_and(|p| p.ty.same(a.ty)));
            if !direct {
                let ty = if a.ty.is(Special::Range) {
                    receiver
                } else {
                    found.iter().find(|f| f.member.params.len() == 1).map_or_else(|| Ty::error(self.project.world), |f| f.ty())
                };
                return self.set(node, ty, Sym::None);
            }
        }
        match self.resolve(&found, &args, &[]) {
            Some(r) => {
                let ty = r.found.ty();
                self.set(node, ty, Sym::None);
                self.commit_call(node, &r, &args, ty);
                ty
            }
            None => self.unresolved(node, &args),
        }
    }

    // ---- calls ----

    fn invocation(&mut self, node: Node<'a>) -> Ty<'a> {
        let Some(callee) = node.expr() else { return Ty::error(self.project.world) };
        if callee.is(Kind::Identifier) && callee.text() == "nameof" && self.find_local("nameof").is_none() && self.find_member("nameof").is_none() {
            return self.nameof(node);
        }
        let callee_ty = self.value(callee);
        let args = self.arguments(node.args());
        let Some(info) = self.info(callee).copied() else { return self.unresolved(node, &args) };
        if callee_ty.is_dynamic() || args.iter().any(|a| a.ty.is_dynamic()) && info.flags & METHOD_GROUP == 0 {
            return self.set(node, callee_ty, Sym::None);
        }
        if let TyKind::FnPointer(types) = callee_ty.kind {
            for (a, t) in args.iter().zip(&types[1..]) {
                self.coerce(a.node, *t);
            }
            return self.set(node, types[0], Sym::None);
        }
        if info.flags & METHOD_GROUP == 0 {
            // Delegate-typed value.
            if let Some(invoke) = callee_ty.def().and_then(|d| d.invoke()) {
                let found = [Found { member: invoke, owner: callee_ty }];
                let ty = found[0].ty();
                if let Some(r) = self.resolve(&found, &args, &[]) {
                    self.set(node, ty, Sym::None);
                    self.commit_call(node, &r, &args, ty);
                } else {
                    self.unknown_targets(&args);
                }
                return ty;
            }
            return self.unresolved(node, &args);
        }
        let Some(first) = info.sym.member() else { return self.unresolved(node, &args) };
        let name_node = callee.name().filter(|_| !callee.is(Kind::GenericName)).unwrap_or(callee);
        let mut resolved = None;
        if info.flags & REDUCED == 0 {
            let candidates = self.group_members(first, info.owner, callee);
            resolved = self.resolve(&candidates, &args, info.type_args);
        }
        let mut reduced = false;
        if resolved.as_ref().is_none_or(|r| r.guess) {
            // Extension methods, called on a value or, when static, on a type.
            if let Some((receiver, is_type)) = self.receiver_of(callee) {
                if let Some(r) = self.resolve_extension(first.name, receiver, is_type, &args, info.type_args) {
                    if resolved.is_none() || !r.guess {
                        resolved = Some(r);
                        reduced = true;
                    }
                }
            }
        }
        let Some(r) = resolved else { return self.unresolved(node, &args) };
        let ty = r.result_type();
        self.set(node, ty, Sym::None);
        if reduced {
            self.mark_extension(r.found.member);
        }
        self.commit_call(node, &r, &args, ty);
        if reduced {
            self.slot(node).flags |= REDUCED;
        }
        let i = *self.slot(node);
        for n in [callee, name_node] {
            let slot = self.slot(n);
            slot.sym = i.sym;
            slot.owner = i.owner;
            slot.type_args = i.type_args;
            slot.flags = METHOD_GROUP | i.flags & (REDUCED | GUESS);
        }
        // A `Color Color` receiver resolved to an instance method keeps its value meaning.
        ty
    }

    /// A call nothing is known about. Its arguments still use what they mention.
    fn unresolved(&mut self, node: Node<'a>, args: &[super::overload::Arg<'a>]) -> Ty<'a> {
        self.unknown_targets(args);
        self.set(node, Ty::error(self.project.world), Sym::None)
    }

    fn unknown_targets(&mut self, args: &[super::overload::Arg<'a>]) {
        for a in args {
            self.coerce(a.node, Ty::error(self.project.world));
        }
    }

    /// Receiver of a method call and whether it is a type name; `None` for simple names.
    fn receiver_of(&self, callee: Node<'a>) -> Option<(Ty<'a>, bool)> {
        match callee.kind() {
            Kind::MemberAccessExpression => {
                let left = callee.expr()?;
                let info = self.info(left)?;
                Some((info.ty, info.flags & TYPE_NAME != 0))
            }
            Kind::MemberBindingExpression => self.conditional.last().map(|t| (*t, false)),
            _ => None,
        }
    }

    /// All overloads of a method group.
    fn group_members(&self, first: MemberRef<'a>, owner: Ty<'a>, callee: Node<'a>) -> Vec<Found<'a>> {
        if first.decl.is_some_and(|d| d.is(Kind::LocalFunctionStatement)) {
            return vec![Found { member: first, owner: Ty::error(self.project.world) }];
        }
        let lookup_from = match callee.kind() {
            Kind::MemberAccessExpression => callee.expr().map_or(owner, |l| {
                let t = self.known_ty(l);
                if let (TyKind::Pointer(p), "->") = (t.kind, callee.op()) { p } else { t }
            }),
            Kind::MemberBindingExpression => self.conditional.last().copied().unwrap_or(owner),
            _ => {
                // Simple name: the enclosing type that supplied the first member.
                let mut current = self.enclosing;
                loop {
                    match current {
                        Some(t) if !self.project.lookup(t.self_ty(), first.name).is_empty() => break t.self_ty(),
                        Some(t) => current = t.container,
                        None => break owner,
                    }
                }
            }
        };
        self.project.lookup(lookup_from, first.name).into_iter().filter(|f| f.member.is_method()).collect()
    }

    fn nameof(&mut self, node: Node<'a>) -> Ty<'a> {
        let arg = node.args().next().and_then(Node::expr);
        let mut value = None;
        if let Some(a) = arg {
            self.value(a);
            let last = if a.is_any(&[Kind::MemberAccessExpression, Kind::AliasQualifiedName]) { a.name().unwrap_or(a) } else { a };
            let last = if last.is(Kind::GenericName) { last.name().unwrap_or(last) } else { last };
            value = Some(Const::Str(identifier(last).to_string()));
        }
        let ty = self.set(node, self.special(Special::String).with_ann(self.project.world, Ann::NotNull), Sym::None);
        self.set_constant(node, value);
        ty
    }

    /// Constructor call on a creation-like node.
    pub(super) fn creation_call(&mut self, node: Node<'a>, ty: Ty<'a>) {
        let args = self.arguments(node.args());
        self.set(node, ty, Sym::None);
        if ty.is_delegate() {
            if let Some(a) = args.first() {
                self.coerce(a.node, ty);
            }
            return;
        }
        let constructors = self.project.constructors(ty);
        if let Some(r) = self.resolve(&constructors, &args, &[]) {
            self.commit_call(node, &r, &args, ty);
        } else {
            self.unknown_targets(&args);
        }
    }

    pub(super) fn object_initializer(&mut self, node: Node<'a>, ty: Ty<'a>) {
        self.set(node, ty, Sym::None);
        for item in node.named().collect::<Vec<_>>() {
            if item.is(Kind::AssignmentExpression) && item.op() == "=" {
                let (Some(left), Some(right)) = (item.left(), item.right()) else { continue };
                let target = match left.kind() {
                    Kind::Identifier => {
                        let found = self.project.lookup(ty, identifier(left));
                        self.found(left, &found, &[])
                    }
                    Kind::ElementBindingExpression => self.element_access(left, ty),
                    _ => self.value(left),
                };
                self.set(item, target, Sym::None);
                if right.is(Kind::InitializerExpression) {
                    self.object_initializer(right, target);
                } else {
                    self.value(right);
                    self.coerce(right, target);
                }
            } else {
                // Collection element: `Add(a)` or `Add(a, b)`.
                let nodes: Vec<Node<'a>> = if item.is(Kind::InitializerExpression) { item.named().collect() } else { vec![item] };
                let args = self.expressions(&nodes);
                let add: Vec<Found<'a>> = self.project.lookup(ty, "Add").into_iter().filter(|f| f.member.is_method()).collect();
                let resolved = self.resolve(&add, &args, &[]).filter(|r| !r.guess).or_else(|| self.resolve_extension("Add", ty, false, &args, &[]));
                if item.is(Kind::InitializerExpression) {
                    self.set(item, Ty::error(self.project.world), Sym::None);
                }
                if let Some(r) = resolved {
                    self.coerce_arguments(&r, &args);
                    if r.found.member.is_extension() {
                        self.mark_extension(r.found.member);
                    }
                    if item.is(Kind::InitializerExpression) {
                        self.slot(item).sym = Sym::Member(r.found.member);
                    }
                }
            }
        }
    }

    pub(super) fn array_initializer(&mut self, node: Node<'a>, ty: Ty<'a>) {
        self.set(node, ty, Sym::None);
        let Some(element) = ty.element() else {
            for e in node.named().collect::<Vec<_>>() {
                self.value(e);
            }
            return;
        };
        for e in node.named().collect::<Vec<_>>() {
            if e.is(Kind::InitializerExpression) {
                // Nested braces of a multidimensional array.
                self.array_initializer(e, ty);
            } else {
                self.value(e);
                self.coerce(e, element);
            }
        }
    }

    // ---- operators ----

    fn unary(&mut self, node: Node<'a>) -> Ty<'a> {
        let Some(e) = node.expr() else { return Ty::error(self.project.world) };
        let ty = self.value(e);
        let op = node.op();
        let constant = self.info(e).and_then(|i| i.constant);
        if op == "!" && node.is(Kind::PostfixUnaryExpression) {
            let info = self.info(e).copied();
            let ty = if ty.is_known() { ty.with_ann(self.project.world, if ty.ann == Ann::Nullable { Ann::NotNull } else { ty.ann }) } else { ty };
            self.set(node, ty, Sym::None);
            if let Some(i) = info {
                let slot = self.slot(node);
                slot.constant = i.constant;
                slot.flags = i.flags & METHOD_GROUP;
            }
            return ty;
        }
        match op {
            "&" => return self.set(node, Ty::pointer(self.project.world, ty), Sym::None),
            "*" => {
                let target = if let TyKind::Pointer(t) = ty.kind { t } else { Ty::error(self.project.world) };
                return self.set(node, target, Sym::None);
            }
            "^" => return self.set(node, self.special(Special::Index), Sym::None),
            _ => {}
        }
        if !ty.is_known() {
            return self.set(node, if op == "!" { self.special(Special::Boolean) } else { Ty::error(self.project.world) }, Sym::None);
        }
        let inner = ty.strip_nullable();
        let builtin = inner.is_numeric() || inner.is_bool() || inner.is_enum() || matches!(inner.kind, TyKind::Pointer(_));
        if !builtin {
            let name = declare::operator_name(op, 1);
            let member = self
                .project
                .base_chain(inner)
                .find_map(|t| t.def()?.members().named(name).iter().copied().find(|m| m.kind == MemberKind::Operator).map(|m| Found { member: m, owner: t }));
            return match member {
                Some(f) => self.set(node, f.ty(), Sym::Member(f.member)),
                None => self.set(node, if ty.is_dynamic() { ty } else { Ty::error(self.project.world) }, Sym::None),
            };
        }
        let promoted = match op {
            "++" | "--" | "!" => inner,
            "~" | "+" | "-" => match inner.special() {
                Special::SByte | Special::Byte | Special::Int16 | Special::UInt16 | Special::Char => self.special(Special::Int32),
                Special::UInt32 if op == "-" => self.special(Special::Int64),
                _ => inner,
            },
            _ => inner,
        };
        // `-2147483648` is an int even though the literal alone is a uint.
        let result = if op == "-" && inner.is(Special::UInt32) && constant.and_then(Const::as_int) == Some(2_147_483_648) {
            self.special(Special::Int32)
        } else {
            promoted
        };
        let result = if ty.nullable_underlying().is_some() { self.project.world.nullable(result) } else { result };
        self.set(node, result, Sym::None);
        let folded = match (op, constant) {
            ("-", Some(Const::Int(v))) => Some(Const::Int(-v)),
            ("-", Some(Const::Float(v))) => Some(Const::Float(-v)),
            ("-", Some(Const::Decimal(d))) => Some(Const::Decimal(d.strip_prefix('-').map_or_else(|| format!("-{d}"), str::to_string))),
            ("+", Some(c)) => Some(c.clone()),
            ("~", Some(Const::Int(v))) => Some(Const::Int(wrap(!v, result.special()))),
            ("!", Some(Const::Bool(b))) => Some(Const::Bool(!b)),
            _ => None,
        };
        self.set_constant(node, folded);
        result
    }

    fn binary(&mut self, node: Node<'a>) -> Ty<'a> {
        // Left-deep chains (long string concatenations) are bound iteratively.
        let mut chain = vec![node];
        while let Some(l) = chain[chain.len() - 1].left().filter(|l| l.is(Kind::BinaryExpression)) {
            chain.push(l);
        }
        let mut ty = Ty::error(self.project.world);
        for (i, n) in chain.iter().rev().enumerate() {
            let left = if i == 0 { self.opt(n.left()) } else { ty };
            ty = self.binary_with(*n, left);
        }
        ty
    }

    fn binary_with(&mut self, node: Node<'a>, left: Ty<'a>) -> Ty<'a> {
        let (Some(l), Some(r)) = (node.left(), node.right()) else { return Ty::error(self.project.world) };
        let right = self.value(r);
        let op = node.op();
        let bool_ty = self.special(Special::Boolean);
        if op == "??" {
            return self.coalesce(node, l, r, left, right);
        }
        let comparison = matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=");
        if left.is_dynamic() || right.is_dynamic() {
            let ty = if left.is_dynamic() { left } else { right };
            return self.set(node, ty, Sym::None);
        }
        if left.is_typeless() && right.is_known() {
            self.coerce(l, right);
        }
        if right.is_typeless() && left.is_known() {
            self.coerce(r, left);
        }
        let (lc, rc) = (self.info(l).and_then(|i| i.constant), self.info(r).and_then(|i| i.constant));
        let (a, b) = (left.strip_nullable(), right.strip_nullable());
        let lifted = left.nullable_underlying().is_some() || right.nullable_underlying().is_some();
        let left_type = left;
        let folded = |a: Option<&Const>, b: Option<&Const>| {
            if matches!(op, "<<" | ">>" | ">>>") {
                return shift(op, a?, b?, left_type.special());
            }
            fold(op, a?, b?)
        };

        // User-defined operators win when either operand is a non-builtin type.
        let builtin = |t: Ty<'a>| {
            t.special() != Special::None && !matches!(t.special(), Special::ReadOnlySpan | Special::Span | Special::Index | Special::Range | Special::Type)
                || t.is_enum()
        };
        if left.is_known() && !builtin(a) || right.is_known() && !builtin(b) {
            if let Some(f) = self.user_operator(op, (a, lc), (b, rc)) {
                let mut ty = f.ty();
                if lifted && !comparison && ty.is_value_type() {
                    ty = self.project.world.nullable(ty);
                }
                self.set(node, ty, Sym::Member(f.member));
                self.slot(node).owner = f.owner;
                for (e, p) in [l, r].into_iter().zip(f.member.params) {
                    self.coerce(e, f.map(p.ty));
                }
                return ty;
            }
        }
        if comparison || matches!(op, "&&" | "||") {
            let mut constant = folded(lc, rc);
            if comparison && a.is_numeric() && b.is_numeric() {
                if let Some(p) = self.promote(a, b, lc, rc) {
                    let target = if lifted { self.project.world.nullable(p) } else { p };
                    self.coerce(l, target);
                    self.coerce(r, target);
                    if p.is(Special::Decimal) {
                        constant = lc.zip(rc).and_then(|(x, y)| fold(op, &converted_constant(x, p)?, &converted_constant(y, p)?));
                    }
                }
            } else if a.is_enum() && rc.is_some() && !b.is_enum() {
                self.coerce(r, a);
            } else if b.is_enum() && lc.is_some() && !a.is_enum() {
                self.coerce(l, b);
            } else if left.kind == TyKind::Default && right.is_known() {
                self.coerce(l, right);
            } else if (right.kind == TyKind::Default || right.kind == TyKind::Null) && left.is_known() {
                self.coerce(r, left);
            }
            self.set(node, bool_ty, Sym::None);
            // Comparisons of non-constants with null are not constants; `null == null` is.
            self.set_constant(node, constant);
            return bool_ty;
        }
        if op == "+" && (a.is_string() || b.is_string()) {
            let ty = self.set(node, self.special(Special::String).with_ann(self.project.world, Ann::NotNull), Sym::None);
            self.set_constant(node, folded(lc, rc));
            return ty;
        }
        if matches!(a.kind, TyKind::Pointer(_)) || matches!(b.kind, TyKind::Pointer(_)) {
            let both = matches!((a.kind, b.kind), (TyKind::Pointer(_), TyKind::Pointer(_)));
            let ty = if both {
                self.special(Special::Int64)
            } else if matches!(a.kind, TyKind::Pointer(_)) {
                a
            } else {
                b
            };
            return self.set(node, ty, Sym::None);
        }
        if a.is_delegate() || b.is_delegate() {
            let ty = if a.is_delegate() { left } else { right };
            return self.set(node, ty, Sym::None);
        }
        if a.is_enum() || b.is_enum() {
            let ty = match op {
                "-" if a.is_enum() && b.is_enum() => a.def().map_or_else(|| Ty::error(self.project.world), |d| self.special(d.enum_underlying())),
                _ if a.is_enum() => a,
                _ => b,
            };
            let ty2 = if lifted { self.project.world.nullable(ty) } else { ty };
            self.set(node, ty2, Sym::None);
            self.fold(node, folded(lc, rc), ty);
            return ty2;
        }
        if a.is_bool() && b.is_bool() {
            let ty = if lifted { self.project.world.nullable(bool_ty) } else { bool_ty };
            self.set(node, ty, Sym::None);
            self.set_constant(node, folded(lc, rc));
            return ty;
        }
        if a.is_numeric() && b.is_numeric() {
            let shift = matches!(op, "<<" | ">>" | ">>>");
            let promoted = if shift {
                self.promote(a, self.special(Special::Int32), None, None).map(|t| if a.is(Special::UInt32) { a } else { t })
            } else {
                self.promote(a, b, lc, rc)
            };
            let Some(ty) = promoted else { return self.set(node, Ty::error(self.project.world), Sym::None) };
            let ty = if shift && a.is(Special::UInt64) { a } else { ty };
            let result = if lifted { self.project.world.nullable(ty) } else { ty };
            if !shift {
                self.coerce(l, result);
                self.coerce(r, result);
            }
            self.set(node, result, Sym::None);
            let constant = if ty.is(Special::Decimal) { None } else { folded(lc, rc) };
            self.fold(node, constant, ty);
            return result;
        }
        self.set(node, Ty::error(self.project.world), Sym::None)
    }

    /// Binary numeric promotion.
    fn promote(&self, a: Ty<'a>, b: Ty<'a>, ac: Option<&Const>, bc: Option<&Const>) -> Option<Ty<'a>> {
        use Special as S;
        let (x, y) = (a.special(), b.special());
        let either = |s: S| x == s || y == s;
        let small = |s: S| matches!(s, S::SByte | S::Byte | S::Int16 | S::UInt16 | S::Char | S::Int32);
        let non_negative = |s: S, c: Option<&Const>| matches!(s, S::Int32 | S::Int64) && c.and_then(Const::as_int).is_some_and(|v| v >= 0);
        let special = if either(S::Decimal) {
            if either(S::Double) || either(S::Single) {
                return None;
            }
            S::Decimal
        } else if either(S::Double) {
            S::Double
        } else if either(S::Single) {
            S::Single
        } else if either(S::UInt64) {
            S::UInt64
        } else if either(S::Int64) {
            S::Int64
        } else if either(S::UIntPtr) {
            S::UIntPtr
        } else if either(S::IntPtr) {
            if either(S::UInt32) { S::Int64 } else { S::IntPtr }
        } else if either(S::UInt32) {
            let (other, constant) = if x == S::UInt32 { (y, bc) } else { (x, ac) };
            if matches!(other, S::SByte | S::Int16 | S::Int32) && !non_negative(other, constant) { S::Int64 } else { S::UInt32 }
        } else if small(x) && small(y) {
            S::Int32
        } else {
            return None;
        };
        Some(self.special(special))
    }

    fn user_operator(&self, op: &str, a: (Ty<'a>, Option<&Const>), b: (Ty<'a>, Option<&Const>)) -> Option<Found<'a>> {
        let name = declare::operator_name(op, 2);
        let mut candidates: Vec<Found<'a>> = Vec::new();
        for (t, _) in [a, b] {
            for holder in self.project.base_chain(self.project.underlying(t)) {
                let Some(d) = holder.def() else { break };
                let before = candidates.len();
                for m in d.members().named(name) {
                    if m.kind == MemberKind::Operator && m.params.len() == 2 && !candidates.iter().any(|c| c.member == *m) {
                        candidates.push(Found { member: m, owner: holder });
                    }
                }
                if candidates.len() > before {
                    break;
                }
            }
        }
        let score = |f: &Found<'a>| -> Option<u8> {
            let mut total = 0;
            for ((t, c), p) in [a, b].into_iter().zip(f.member.params) {
                let target = f.map(p.ty);
                total += match self.project.implicit(t, c, target)? {
                    Conversion::Identity => 0,
                    Conversion::User => 3,
                    _ => 1,
                };
            }
            Some(total)
        };
        candidates.into_iter().filter_map(|c| Some((score(&c)?, c))).min_by_key(|(s, _)| *s).map(|(_, c)| c)
    }

    fn coalesce(&mut self, node: Node<'a>, l: Node<'a>, r: Node<'a>, left: Ty<'a>, right: Ty<'a>) -> Ty<'a> {
        let inner = left.strip_nullable();
        let ty = if left.is_error() {
            // Whatever the left side is may also be the result.
            if right.is_typeless() {
                self.coerce(r, left);
            }
            left
        } else if !left.is_known() {
            right
        } else if right.is_typeless() || !right.is_known() {
            self.coerce(r, inner);
            match right.kind {
                TyKind::Null | TyKind::Default => left,
                _ => inner.with_ann(self.project.world, if inner.ann == Ann::Nullable { Ann::NotNull } else { inner.ann }),
            }
        } else if left.nullable_underlying().is_some() && self.classify(r, inner).is_some() {
            self.coerce(r, inner);
            inner
        } else if self.classify(r, left).is_some() {
            self.coerce(r, left);
            left.with_ann(self.project.world, if left.nullable_underlying().is_some() { Ann::Oblivious } else { right.ann })
        } else {
            self.coerce(l, right);
            right
        };
        self.set(node, ty, Sym::None)
    }

    fn assignment(&mut self, node: Node<'a>) -> Ty<'a> {
        let (Some(l), Some(r)) = (node.left(), node.right()) else { return Ty::error(self.project.world) };
        let op = node.op();
        let deconstruction = op == "=" && (l.is(Kind::TupleExpression) || l.is(Kind::DeclarationExpression));
        if deconstruction {
            let mut source = self.value(r);
            if let (TyKind::Tuple(parts, names), true) = (source.kind, l.is(Kind::TupleExpression)) {
                // Give typeless parts (null, default, lambdas) the type of their targets.
                let targets: Vec<Node<'a>> = l.find_all(Kind::Argument).filter_map(Node::expr).collect();
                if parts.iter().any(|p| !p.is_known()) && targets.len() == parts.len() {
                    let mut types = Vec::new();
                    for (t, p) in targets.iter().zip(parts) {
                        types.push(if p.is_known() {
                            *p
                        } else if t.is(Kind::DeclarationExpression) {
                            t.ty().map_or_else(|| Ty::error(self.project.world), |n| self.env().ty(n))
                        } else {
                            self.value(*t)
                        });
                    }
                    source = Ty::tuple(self.project.world, &types, names);
                    self.coerce(r, source);
                }
            }
            self.deconstruct(l, source);
            return self.set(node, source, Sym::None);
        }
        if l.is(Kind::Identifier) && l.text() == "_" && self.find_local("_").is_none() && self.find_member("_").is_none() {
            let ty = self.value(r);
            self.set(l, ty, Sym::None);
            return self.set(node, ty, Sym::None);
        }
        let target = self.value(l);
        if r.is(Kind::InitializerExpression) {
            self.object_initializer(r, target);
            return self.set(node, target, Sym::None);
        }
        let value = self.value(r);
        match op {
            "=" => {
                self.coerce(r, target);
                self.set(node, target, Sym::None)
            }
            "??=" => {
                let inner = target.strip_nullable();
                let to = if value.is_known() && self.classify(r, inner).is_none() { target } else { inner };
                self.coerce(r, to);
                self.set(node, to, Sym::None)
            }
            _ => {
                let binary = &op[..op.len() - 1];
                let event = self.info(l).and_then(|i| i.sym.member()).is_some_and(|m| m.is_event()) || target.is_delegate();
                if event {
                    self.coerce(r, target);
                    return self.set(node, target, Sym::None);
                }
                let (a, b) = (target.strip_nullable(), value.strip_nullable());
                let primitive = a.is_numeric() || a.is_enum() || a.is_string() || a.is_bool();
                let user = if primitive && (b.is_numeric() || b.is_enum() || b.is_string() || b.is_bool()) || !target.is_known() || !value.is_known() {
                    None
                } else {
                    self.user_operator(binary, (a, None), (b, self.info(r).and_then(|i| i.constant)))
                };
                if user.is_none() && a.is_numeric() && self.info(r).is_some_and(|i| i.constant.is_some()) {
                    self.coerce(r, a);
                }
                self.set(node, target, user.map_or(Sym::None, |f| Sym::Member(f.member)))
            }
        }
    }

    fn conditional_expression(&mut self, node: Node<'a>) -> Ty<'a> {
        self.condition(node);
        let (Some(a), Some(b)) = (node.child(Field::Consequence), node.child(Field::Alternative)) else { return Ty::error(self.project.world) };
        let (x, y) = (self.value(a), self.value(b));
        let ty = self.common_type(&[(a, x), (b, y)]);
        match ty {
            Some(t) => {
                self.coerce(a, t);
                self.coerce(b, t);
                let constant = node.condition().and_then(|c| self.info(c)?.constant?.as_bool()).and_then(|c| {
                    let (x, y) = (self.info(a)?.constant?, self.info(b)?.constant?);
                    Some(if c { x.clone() } else { y.clone() })
                });
                self.set(node, t, Sym::None);
                self.set_constant(node, constant);
                t
            }
            None => self.set(node, Ty::typeless(self.project.world), Sym::None),
        }
    }

    fn switch_expression(&mut self, node: Node<'a>) -> Ty<'a> {
        let input = self.opt(node.expr());
        let mut arms = Vec::new();
        for arm in node.find_all(Kind::SwitchExpressionArm).collect::<Vec<_>>() {
            self.scoped(|b| {
                if let Some(p) = arm.child(Field::Pattern) {
                    b.pattern(p, input);
                }
                if let Some(w) = arm.find(Kind::WhenClause) {
                    b.condition(w);
                }
                if let Some(e) = arm.expr() {
                    let ty = b.value(e);
                    arms.push((e, ty));
                    // Lambdas and other typeless results need the pattern variables in scope to bind.
                    b.set(arm, ty, Sym::None);
                }
            });
        }
        match self.common_type(&arms) {
            Some(t) => {
                for (e, _) in &arms {
                    self.coerce(*e, t);
                }
                self.set(node, t, Sym::None)
            }
            None => self.set(node, Ty::typeless(self.project.world), Sym::None),
        }
    }

    pub(super) fn best_common(&mut self, elements: &[Node<'a>]) -> Option<Ty<'a>> {
        let typed: Vec<(Node<'a>, Ty<'a>)> = elements.iter().map(|e| (*e, self.value(*e))).collect();
        self.common_type(&typed)
    }

    /// Best common type of a set of expressions: the one every other converts to.
    pub(super) fn common_type(&mut self, items: &[(Node<'a>, Ty<'a>)]) -> Option<Ty<'a>> {
        let mut candidates: Vec<Ty<'a>> = Vec::new();
        for (_, t) in items {
            if t.is_error() {
                return Some(Ty::error(self.project.world));
            }
            match candidates.iter_mut().find(|c| c.same(*t)) {
                Some(known) => {
                    // Tuple elements only keep the names that all expressions agree on.
                    if let (TyKind::Tuple(parts, a), TyKind::Tuple(_, b)) = (known.kind, t.kind) {
                        if a != b {
                            let name = |i: usize| a.get(i).copied().flatten().filter(|n| b.get(i).copied().flatten() == Some(*n));
                            *known =
                                Ty::tuple(self.project.world, parts, &(0..parts.len()).map(name).collect::<Vec<_>>()).with_ann(self.project.world, known.ann);
                        }
                    }
                }
                None if t.is_known() => candidates.push(*t),
                None => {}
            }
        }
        let mut best: Option<Ty<'a>> = None;
        for c in candidates {
            if items.iter().all(|(n, _)| self.classify(*n, c).is_some()) {
                match best {
                    Some(b) if self.project.implicit(b, None, c).is_some() => best = Some(c),
                    None => best = Some(c),
                    _ => {}
                }
            }
        }
        let best = best?;
        let nullable = items.iter().any(|(_, t)| t.ann == Ann::Nullable);
        Some(if nullable && (best.is_reference_type() || best.is_type_param()) { best.with_ann(self.project.world, Ann::Nullable) } else { best })
    }

    pub(super) fn awaited(&self, ty: Ty<'a>) -> Ty<'a> {
        match ty.special() {
            Special::Task | Special::ValueTask => return self.special(Special::Void),
            Special::TaskT | Special::ValueTaskT => return ty.args()[0],
            _ => {}
        }
        if !ty.is_known() || ty.is_dynamic() {
            return ty;
        }
        let awaiter = self.project.lookup(ty, "GetAwaiter").first().map(|f| f.ty()).or_else(|| {
            self.extension_candidates("GetAwaiter").into_iter().find_map(|m| {
                let args = self.infer_receiver(m, m.params.first()?.ty, ty)?;
                Some(m.ty.substitute(self.project.world, &|p| m.type_params.iter().position(|q| *q == p).and_then(|i| args.get(i).copied())))
            })
        });
        awaiter.and_then(|a| self.project.lookup(a, "GetResult").first().map(|f| f.ty())).unwrap_or_else(|| Ty::error(self.project.world))
    }

    // ---- queries ----

    fn query(&mut self, node: Node<'a>, continued: Ty<'a>) -> Ty<'a> {
        // Type of the sequence built so far; its shape decides IEnumerable vs IQueryable results.
        let mut source = continued;
        for clause in node.named().collect::<Vec<_>>() {
            match clause.kind() {
                Kind::FromClause | Kind::JoinClause => {
                    let ty = self.opt(clause.expr());
                    if clause.is(Kind::FromClause) && source.is_error() {
                        source = ty;
                    }
                    let element = match clause.ty() {
                        Some(t) => self.type_syntax(t),
                        None => self.element_type(ty, false),
                    };
                    if let Some(l) = clause.left() {
                        self.value(l);
                    }
                    if let Some(n) = clause.name() {
                        self.declare(identifier(n), LocalKind::Range, element, clause);
                    }
                    if let Some(r) = clause.right() {
                        self.value(r);
                    }
                    if let Some(into) = clause.find(Kind::JoinIntoClause) {
                        // The joined variable leaves scope in favor of the group.
                        let group = self.sequence(source, element);
                        if let Some(n) = into.name() {
                            self.declare(identifier(n), LocalKind::Range, group, into);
                        }
                    }
                }
                Kind::LetClause => {
                    let ty = self.opt(clause.expr());
                    if let Some(n) = clause.name() {
                        let ty = self.inferred_local(ty);
                        self.declare(identifier(n), LocalKind::Range, ty, clause);
                    }
                }
                Kind::WhereClause => self.condition(clause),
                Kind::OrderByClause => {
                    for o in clause.find_all(Kind::Ordering).filter_map(Node::expr).collect::<Vec<_>>() {
                        self.value(o);
                    }
                }
                Kind::SelectClause => {
                    let ty = self.opt(clause.expr());
                    let ty = if ty.is_known() { ty } else { Ty::error(self.project.world) };
                    source = self.sequence(source, ty);
                }
                Kind::GroupClause => {
                    let element = self.opt(clause.expr());
                    let key = self.opt(clause.child(Field::Key));
                    let grouping = self
                        .project
                        .world
                        .find("System.Linq", "IGrouping", 2)
                        .map_or_else(|| Ty::error(self.project.world), |d| Ty::named(self.project.world, d, &[key, element]));
                    source = self.sequence(source, grouping);
                }
                Kind::QueryContinuation => {
                    let element = self.element_type(source, false);
                    source = self.scoped(|b| {
                        if let Some(n) = clause.name() {
                            b.declare(identifier(n), LocalKind::Range, element, clause);
                        }
                        b.query(clause, source)
                    });
                }
                _ => {}
            }
        }
        let linq = self.project.world.find("System.Linq", "Enumerable", 0);
        if let Some(m) = linq.and_then(|t| t.members().named("Select").first().copied()) {
            self.mark_extension(m);
        }
        source
    }

    fn sequence(&self, source: Ty<'a>, element: Ty<'a>) -> Ty<'a> {
        let (ns, name) = if self.project.implements(source, "System.Linq", "IQueryable", 1).is_some() {
            ("System.Linq", "IQueryable")
        } else if source.is_error() {
            return Ty::error(self.project.world);
        } else {
            ("System.Collections.Generic", "IEnumerable")
        };
        self.project
            .world
            .find(ns, name, 1)
            .map_or_else(|| Ty::error(self.project.world), |d| Ty::named(self.project.world, d, &[element]).with_ann(self.project.world, Ann::NotNull))
    }
}

/// `x`, `a.x` and `a?.x` give tuple elements and anonymous members the name `x`.
pub fn inferred_name<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        Kind::Identifier => Some(node).filter(|n| n.text() != "_"),
        Kind::MemberAccessExpression | Kind::MemberBindingExpression => node.name().filter(|n| n.is(Kind::Identifier)),
        Kind::ConditionalAccessExpression => inferred_name(node.child(Field::Value)?),
        _ => None,
    }
}

fn numeric_like<'a>(ty: Ty<'a>) -> bool {
    let t = ty.strip_nullable();
    t.is_numeric() || t.is_enum()
}

fn default_constant<'a>(ty: Ty<'a>) -> Option<Const> {
    if ty.is_integral() || ty.is_enum() {
        Some(Const::Int(0))
    } else if ty.is_floating() {
        Some(Const::Float(0.0))
    } else if ty.is_bool() {
        Some(Const::Bool(false))
    } else if ty.is(Special::Decimal) {
        Some(Const::Decimal("0".into()))
    } else if ty.is_reference_type() {
        Some(Const::Null)
    } else {
        None
    }
}
