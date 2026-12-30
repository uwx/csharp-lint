//! Loops that LINQ or `foreach` express directly, and how collections are used.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{MemberKind, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};
use cslint_rules_base::edits::{fresh_name, spell_type, steady};
use rustc_hash::FxHashMap;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "LoopCanBeConvertedToQuery",
            "LoopCanBePartlyConvertedToQuery",
            "ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator",
            "ForeachCanBePartlyConvertedToQueryUsingAnotherGetEnumerator",
        ],
        kinds: &[Kind::ForeachStatement],
        run: foreach_to_query,
    },
    Check { ids: &["ForCanBeConvertedToForeach", "LoopCanBeConvertedToQuery"], kinds: &[Kind::ForStatement], run: counting_loop },
    Check {
        ids: &[
            "CollectionNeverQueried.Local",
            "PossibleMultipleEnumeration",
            "AccessToModifiedClosure",
            "AccessToDisposedClosure",
            "AccessToForEachVariableInClosure",
        ],
        kinds: &[Kind::CompilationUnit],
        run: variables,
    },
    Check {
        ids: &["CanSimplifyDictionaryLookupWithTryAdd", "CanSimplifyDictionaryLookupWithTryGetValue", "CA1854", "CA1864"],
        kinds: &[Kind::IfStatement],
        run: dictionary,
    },
];

fn statements<'a>(body: Node<'a>) -> Vec<Node<'a>> {
    if body.is(Kind::Block) { body.named().collect() } else { vec![body] }
}

fn single<'a>(body: Node<'a>) -> Option<Node<'a>> {
    match statements(body)[..] {
        [only] => Some(only),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Query {
    No,
    /// The loop starts with something LINQ can do, the rest stays.
    Partly,
    Whole,
}

/// A loop read as a query: filters, projections and nested loops, then whatever consumes the elements.
struct Pipeline<'a> {
    /// The loop itself, not one nested in it.
    root: Node<'a>,
    /// What stands for the current element, and for the elements of the loops around it.
    current: Vec<LocalRef<'a>>,
    outer: Vec<LocalRef<'a>>,
    /// The last filter; the element variable alone gives no reason for a query.
    filter: Option<Node<'a>>,
    operators: usize,
    /// Where the first operator ends. `Select((x, i) => ...)` knows the index, later operators do not.
    first_end: Option<u32>,
}

impl<'a> Pipeline<'a> {
    fn mentions(ctx: &Ctx<'a, '_>, nodes: &[Node<'a>], locals: &[LocalRef<'a>]) -> bool {
        nodes.iter().flat_map(|n| n.walk()).any(|n| n.is(Kind::Identifier) && ctx.model.local(n).is_some_and(|l| locals.contains(&l)))
    }

    fn step(&mut self, expression: Node<'a>) {
        self.operators += 1;
        // `var x = xs[i];` only names the element.
        if !expression.is(Kind::ElementAccessExpression) {
            self.first_end.get_or_insert(expression.end());
        }
    }

    /// The remaining statements stay in the loop, where only the last element variable is left.
    fn stop(&self, ctx: &Ctx<'a, '_>, rest: &[Node<'a>]) -> Query {
        if self.operators > 0 && !Self::mentions(ctx, rest, &self.outer) { Query::Partly } else { Query::No }
    }

    fn run(&mut self, ctx: &Ctx<'a, '_>, body: Node<'a>) -> Query {
        let mut rest = statements(body);
        loop {
            if self.is_sink(ctx, &rest) {
                return Query::Whole;
            }
            let Some((&first, after)) = rest.split_first() else { return self.stop(ctx, &rest) };
            match first.kind() {
                Kind::LocalDeclarationStatement => {
                    let mut all = first.find(Kind::VariableDeclaration).into_iter().flat_map(|d| d.find_all(Kind::VariableDeclarator));
                    let (Some(d), None) = (all.next(), all.next()) else { return self.stop(ctx, &rest) };
                    let (Some(value), Some(local)) = (d.child(Field::Value), ctx.model.declared(d)) else { return self.stop(ctx, &rest) };
                    let uses: Vec<Node<'a>> =
                        after.iter().flat_map(|s| s.walk()).filter(|n| n.is(Kind::Identifier) && ctx.model.local(*n) == Some(local)).collect();
                    if first.has(Kind::KwUsing) || !fits_lambda(ctx, value) || uses.iter().any(|n| access_of(*n) != Use::Read) {
                        return self.stop(ctx, &rest);
                    }
                    if !Self::mentions(ctx, after, &self.current) {
                        let alias = value.is(Kind::Identifier) && ctx.model.local(value).is_some_and(|l| self.current.contains(&l));
                        self.current = vec![local];
                        if !alias {
                            self.step(value);
                        }
                    } else if uses.len() == 1 {
                        // The value can be written where it is used.
                        self.current.push(local);
                        if !value.is(Kind::ElementAccessExpression) {
                            self.first_end.get_or_insert(value.end());
                        }
                    } else {
                        // The element and the value are both needed from here on, so nothing before is worth moving.
                        return Query::No;
                    }
                    rest = after.to_vec();
                }
                Kind::IfStatement => {
                    let (Some(condition), Some(then), None) = (first.condition(), first.child(Field::Consequence), first.child(Field::Alternative)) else {
                        return self.stop(ctx, &rest);
                    };
                    let leaves = |kind: Kind| !after.is_empty() && single(then).is_some_and(|s| s.is(kind));
                    if !fits_lambda(ctx, condition) || !after.is_empty() && !leaves(Kind::ContinueStatement) && !leaves(Kind::BreakStatement) {
                        return self.stop(ctx, &rest);
                    }
                    self.step(condition);
                    self.filter = Some(condition);
                    if leaves(Kind::BreakStatement) {
                        return self.stop(ctx, after);
                    }
                    rest = if after.is_empty() { statements(then) } else { after.to_vec() };
                }
                Kind::ForeachStatement if after.is_empty() && !first.has(Kind::KwAwait) => {
                    let variable =
                        first.name().and_then(|n| ctx.model.declared(n).or_else(|| ctx.model.declared(first))).filter(|v| v.kind == LocalKind::Foreach);
                    let (Some(source), Some(inner), Some(variable)) = (first.expr(), first.body(), variable) else { return self.stop(ctx, &rest) };
                    if !fits_lambda(ctx, source) {
                        return self.stop(ctx, &rest);
                    }
                    self.outer.append(&mut self.current);
                    self.current.push(variable);
                    self.step(source);
                    rest = statements(inner);
                }
                _ => return self.stop(ctx, &rest),
            }
        }
    }

    /// Statements that one LINQ operator at the end of the query replaces.
    fn is_sink(&self, ctx: &Ctx<'a, '_>, rest: &[Node<'a>]) -> bool {
        let Some(last) = rest.last() else { return false };
        let mentions = |n: Node<'a>| Self::mentions(ctx, &[n], &self.current) || Self::mentions(ctx, &[n], &self.outer);
        let flat = self.outer.is_empty();
        let jumps = last.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement]) || last.is(Kind::BreakStatement) && flat;
        // `if (xs.Any(...)) { ... }`
        if jumps && !rest.iter().any(|s| mentions(*s)) {
            return true;
        }
        match *rest {
            [s] if s.is(Kind::ReturnStatement) => {
                let default = |n: Node<'a>| n.is_any(&[Kind::NullLiteral, Kind::DefaultExpression]) || matches!(n.text(), "0" | "false");
                let next = self.root.next_named().filter(|n| n.is(Kind::ReturnStatement)).and_then(Node::expr);
                self.filter.is_some() && next.is_some_and(default)
            }
            [s] if s.is(Kind::YieldStatement) => {
                let body = self
                    .root
                    .parent()
                    .filter(|b| b.is(Kind::Block) && b.parent().is_some_and(|p| p.kind().is_function_boundary() || p.kind().is_member_declaration()));
                s.expr().is_some() && body.is_some_and(|b| !b.walk_same_function().any(|n| n.is(Kind::YieldStatement) && !self.root.contains(n)))
            }
            [s] => self.accumulates(ctx, s) || adds_to_list(ctx, s),
            // `if (...) { found = x; break; }`
            [s, leave] if leave.is(Kind::BreakStatement) && flat && self.filter.is_some() => {
                let assignment = s.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=");
                // `FirstOrDefault` can only replace a variable that starts out with the default.
                assignment.and_then(Node::left).filter(|l| self.is_result(ctx, *l)).and_then(|l| ctx.model.local(l)).is_some_and(|l| {
                    l.decl.child(Field::Value).is_none_or(|v| v.is_any(&[Kind::NullLiteral, Kind::DefaultExpression]) || matches!(v.text(), "0" | "false"))
                })
            }
            _ => false,
        }
    }

    /// A local that outlives the loop.
    fn is_result(&self, ctx: &Ctx<'a, '_>, n: Node<'a>) -> bool {
        ctx.model.local(n).is_some_and(|l| l.kind == LocalKind::Local && !self.root.contains(l.decl))
    }

    /// `s += x`, `s++`, `ok = f(x) && ok`, `if (x > max) max = x`: the loop computes one value.
    fn accumulates(&self, ctx: &Ctx<'a, '_>, statement: Node<'a>) -> bool {
        let Some(e) = statement.expr().filter(|_| statement.is(Kind::ExpressionStatement)) else { return false };
        match e.kind() {
            Kind::PostfixUnaryExpression | Kind::PrefixUnaryExpression => e.op() == "++" && e.expr().is_some_and(|l| self.is_result(ctx, l)),
            Kind::AssignmentExpression => {
                let (Some(l), Some(r)) = (e.left(), e.right()) else { return false };
                let ty = ctx.model.ty(l);
                let simple = ty.is_numeric() || ty.is_bool() || ty.is_string() || ty.is_value_type() && e.op() == "+=";
                let again = |n: Node<'a>| n.walk().any(|n| n.is(Kind::Identifier) && n.text() == l.text());
                let combines = if e.op() == "=" { again(r) || self.filter.is_some_and(again) } else { matches!(e.op(), "+=" | "-=" | "*=" | "&=" | "|=") };
                self.is_result(ctx, l) && simple && combines
            }
            _ => false,
        }
    }
}

/// Whether an expression can move into a lambda whose result is all that is left of it.
fn fits_lambda<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> bool {
    !e.walk().any(|n| match n.kind() {
        Kind::AwaitExpression | Kind::DeclarationExpression | Kind::RefExpression => true,
        // `is null` is the only pattern that an expression without patterns can say as well.
        Kind::IsPatternExpression => !n.right().is_some_and(|p| matches!(p.text(), "null" | "not null")),
        Kind::IsExpression | Kind::DeclarationPattern | Kind::VarPattern | Kind::TypePattern | Kind::RecursivePattern | Kind::ListPattern => true,
        Kind::Argument => n.has_modifier("ref") || n.has_modifier("out") && !n.expr().is_some_and(|e| e.unparen().text() == "_"),
        Kind::Identifier => ctx.model.local(n).is_some_and(|l| l.decl.has_modifier("ref") || l.decl.has_modifier("out") || l.decl.has_modifier("in")),
        _ => false,
    })
}

fn adds_to_list<'a>(ctx: &Ctx<'a, '_>, statement: Node<'a>) -> bool {
    let Some(call) = statement.expr().filter(|e| statement.is(Kind::ExpressionStatement) && e.is(Kind::InvocationExpression)) else { return false };
    // A list in a field may be watched by others.
    let own = call.expr().and_then(Node::expr).is_some_and(|l| ctx.model.local(l).is_some());
    own && ctx.model.call(call).is_some_and(|m| m.name == "Add" && m.container.is_named("System.Collections.Generic", "List"))
}

fn foreach_to_query<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(source), Some(body), Some(keyword)) = (node.expr(), node.body(), node.find(Kind::KwForeach)) else { return };
    if node.has(Kind::KwAwait) || ctx.project.implements(ctx.model.ty(source), "System.Collections.Generic", "IEnumerable", 1).is_none() {
        return;
    }
    // Deconstructed elements have no name a query could use.
    let variable = node.name().and_then(|n| ctx.model.declared(n).or_else(|| ctx.model.declared(node))).filter(|v| v.kind == LocalKind::Foreach);
    let Some(variable) = variable else { return };
    let mut pipeline = Pipeline { root: node, current: vec![variable], outer: Vec::new(), filter: None, operators: 0, first_end: None };
    let through_interface = enumerates_through_interface(ctx, source);
    match pipeline.run(ctx, body) {
        Query::Whole if through_interface => ctx.report("LoopCanBeConvertedToQuery", keyword, "A LINQ expression computes the same"),
        Query::Whole => ctx.report("ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator", keyword, "A LINQ expression computes the same"),
        Query::Partly if through_interface => ctx.report("LoopCanBePartlyConvertedToQuery", keyword, "The start of this loop fits a LINQ query"),
        Query::Partly => {
            ctx.report("ForeachCanBePartlyConvertedToQueryUsingAnotherGetEnumerator", keyword, "The start of this loop fits a LINQ query");
        }
        _ => {}
    }
}

/// LINQ would call the same enumerator as `foreach` does.
fn enumerates_through_interface<'a>(ctx: &Ctx<'a, '_>, source: Node<'a>) -> bool {
    let ty = ctx.model.ty(source);
    ty.element().is_some()
        || ty.is_type_param()
        || ctx.project.lookup(ty, "GetEnumerator").iter().find(|f| f.member.params.is_empty()).is_none_or(|f| f.member.ty.is_interface())
}

fn counting_loop<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(body), Some(condition), Some(keyword)) = (node.body(), node.condition(), node.find(Kind::KwFor)) else { return };
    let Some(declaration) = node.find(Kind::VariableDeclaration) else { return };
    let mut declarators = declaration.find_all(Kind::VariableDeclarator);
    let (Some(d), None) = (declarators.next(), declarators.next()) else { return };
    let Some(index) = ctx.model.declared(d).filter(|_| d.child(Field::Value).is_some_and(|v| v.text() == "0")) else { return };
    let limit = match (condition.is(Kind::BinaryExpression).then(|| condition.op()), condition.left(), condition.right()) {
        (Some("<"), Some(i), Some(limit)) | (Some(">"), Some(limit), Some(i)) if ctx.model.local(i) == Some(index) => limit,
        _ => return,
    };
    let counted = limit.is(Kind::MemberAccessExpression) && limit.name().is_some_and(|n| matches!(n.text(), "Length" | "Count"));
    let Some(collection) = limit.expr().filter(|_| counted) else { return };
    let steps = node.named().filter(|n| n.field() == Field::Update).collect::<Vec<_>>();
    let one = |n: Node<'a>| n.is_any(&[Kind::PostfixUnaryExpression, Kind::PrefixUnaryExpression]) && n.op() == "++";
    let collection_ty = ctx.model.ty(collection);
    let sequence = ctx.project.implements(collection_ty, "System.Collections.Generic", "IEnumerable", 1).is_some()
        || collection_ty.def().is_some_and(|d| d.namespace == "System" && matches!(d.name, "Span" | "ReadOnlySpan"));
    // `rows[0].Length` may be about another object each time.
    let stable = !collection.walk().any(|n| n.is_any(&[Kind::ElementAccessExpression, Kind::InvocationExpression]));
    if !matches!(steps[..], [s] if one(s)) || !sequence || !stable {
        return;
    }
    let of_collection = |n: Node<'a>| n.is(Kind::ElementAccessExpression) && n.expr().is_some_and(|e| e.same_code(collection));
    // Positions where the index is more than the way to the current element.
    let mut bare: Vec<u32> = Vec::new();
    for (n, _) in ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(index) && n.is(Kind::Identifier) && body.contains(*n)) {
        if access_of(n) != Use::Read {
            return;
        }
        let access = n.parent().filter(|a| a.is(Kind::Argument)).and_then(|a| a.parent()?.parent());
        match access.filter(|a| of_collection(*a) && a.args().count() == 1) {
            // Members of a struct element could be written through the indexer.
            Some(a) if access_of(a) != Use::Read || a.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && access_of(p) != Use::Read) => return,
            Some(_) => {}
            None => bare.push(n.start()),
        }
    }
    let changes = body
        .walk()
        .any(|n| n.is(Kind::MemberAccessExpression) && n.expr().is_some_and(|e| e.same_code(collection)) && n.parent_kind() == Kind::InvocationExpression);
    if changes || !body.walk().any(of_collection) {
        return;
    }
    // The variable of a `foreach` is a copy of the element.
    let changed = body.walk().any(|n| of_collection(n) && cslint_rules_base::edits::changed_in_place(ctx, n));
    if bare.is_empty() && !changed {
        // Nested loops may change together, so that they need different names.
        let depth = node.ancestors().filter(|a| a.is(Kind::ForStatement)).count();
        let item = fresh_name(node, &if depth == 0 { "item".to_string() } else { format!("inner{depth}") });
        let head = node.children().find(|c| c.is(Kind::LParen)).zip(node.children().find(|c| c.is(Kind::RParen)));
        // Unlike the loop over an empty length, enumerating these fails when they were never set.
        let fragile = ctx.model.ty(collection).def().is_some_and(|d| matches!(d.name, "ArraySegment" | "ImmutableArray"));
        let edits = head.filter(|_| !fragile).map_or(vec![], |(open, close)| {
            let mut edits = vec![replace(keyword, "foreach"), Edit { range: open.end()..close.start(), text: format!("var {item} in {}", collection.text()) }];
            edits.extend(body.walk().filter(|n| of_collection(*n)).map(|n| replace(n, item.clone())));
            edits
        });
        ctx.report_fix("ForCanBeConvertedToForeach", keyword, "The index only reads the elements in order", Safety::Suggestion, edits);
    }
    let mut pipeline = Pipeline { root: node, current: vec![index], outer: Vec::new(), filter: None, operators: 0, first_end: None };
    if pipeline.run(ctx, body) == Query::Whole && pipeline.first_end.is_none_or(|end| bare.iter().all(|at| *at < end)) {
        ctx.report("LoopCanBeConvertedToQuery", keyword, "A LINQ expression computes the same");
    }
}

fn is_collection<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> bool {
    ty.element().is_some()
        || ty.def().is_some_and(|d| d.namespace == "System.Collections.Generic")
            && ctx.project.implements(ty, "System.Collections.Generic", "ICollection", 1).is_some()
}

fn variables<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut uses: FxHashMap<LocalRef<'a>, Vec<Node<'a>>> = FxHashMap::default();
    for (n, i) in ctx.model.nodes() {
        if let Sym::Local(l) = i.sym {
            if n.is(Kind::Identifier) && n != l.decl && l.decl.name() != Some(n) {
                uses.entry(l).or_default().push(n);
            }
        }
    }
    for (local, mut nodes) in uses {
        nodes.sort_by_key(|n| n.start());
        never_queried(ctx, local, &nodes);
        enumerated_twice(ctx, local, &nodes);
        captured(ctx, local, &nodes);
    }
}

/// Everything done with the collection only fills it.
fn never_queried<'a>(ctx: &mut Ctx<'a, '_>, local: LocalRef<'a>, uses: &[Node<'a>]) {
    if local.kind != LocalKind::Local || !local.decl.is(Kind::VariableDeclarator) || !is_collection(ctx, local.ty) {
        return;
    }
    let created = |v: Node<'a>| {
        v.is_any(&[
            Kind::ObjectCreationExpression,
            Kind::ImplicitObjectCreationExpression,
            Kind::ArrayCreationExpression,
            Kind::ImplicitArrayCreationExpression,
            Kind::CollectionExpression,
            Kind::InitializerExpression,
        ])
    };
    if local.decl.child(Field::Value).is_some_and(|v| !created(v)) {
        return;
    }
    let fills = |n: &Node<'a>| {
        let Some(p) = n.parent() else { return false };
        match p.kind() {
            Kind::AssignmentExpression => {
                n.field() == Field::Left && p.op() == "=" && p.parent_kind() == Kind::ExpressionStatement && p.right().is_some_and(created)
            }
            Kind::ElementAccessExpression => access_of(p) == Use::Write && p.parent().is_some_and(|a| a.parent_kind() == Kind::ExpressionStatement),
            Kind::MemberAccessExpression => {
                let name = p.name().map_or("", Node::text);
                let call = p.parent().filter(|c| c.is(Kind::InvocationExpression));
                let discarded = call.is_some_and(|c| c.parent_kind() == Kind::ExpressionStatement);
                discarded && matches!(name, "Add" | "AddRange" | "Insert" | "InsertRange" | "Clear" | "Remove" | "RemoveAt" | "Push" | "Enqueue" | "TryAdd")
                    || local.ty.element().is_some() && name == "Length"
            }
            _ => false,
        }
    };
    if !uses.is_empty() && uses.iter().all(fills) {
        if let Some(name) = local.decl.name() {
            ctx.report("CollectionNeverQueried.Local", name, format!("`{}` is filled but its content is never used", local.name));
        }
    }
}

/// Both nodes can run one after the other.
fn both_run<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    for branch in a.ancestors().filter(|n| n.is_any(&[Kind::IfStatement, Kind::ConditionalExpression])) {
        if !branch.contains(b) {
            // The first one leaves the function from its own branch.
            let then = branch.child(Field::Consequence).filter(|t| t.contains(a));
            if branch.is(Kind::IfStatement) && then.is_some_and(cslint_rules_style::structure::never_completes) {
                return false;
            }
            continue;
        }
        let side = |n: Node<'a>| [Field::Consequence, Field::Alternative].into_iter().find(|f| branch.child(*f).is_some_and(|c| c.contains(n)));
        if side(a).zip(side(b)).is_some_and(|(x, y)| x != y) {
            return false;
        }
    }
    true
}

fn enumerated_twice<'a>(ctx: &mut Ctx<'a, '_>, local: LocalRef<'a>, uses: &[Node<'a>]) {
    if local.kind == LocalKind::BackingField
        || !(matches!(local.ty.special(), Special::IEnumerable | Special::IEnumerableT)
            || local.ty.is_named("System.Collections.Generic", "IAsyncEnumerable", 1))
    {
        return;
    }
    if uses.iter().any(|n| access_of(*n) != Use::Read) {
        return;
    }
    let enumerates = |n: &Node<'a>| {
        let Some(p) = n.parent() else { return false };
        if p.is(Kind::ForeachStatement) && p.expr() == Some(*n) {
            return true;
        }
        let call = p.parent().filter(|c| p.is(Kind::MemberAccessExpression) && p.expr() == Some(*n) && c.is(Kind::InvocationExpression));
        call.and_then(|c| ctx.model.call(c))
            .is_some_and(|m| m.container.is_named("System.Linq", "Enumerable") || matches!(m.name, "GetEnumerator" | "GetAsyncEnumerator" | "WithCancellation"))
    };
    let runs: Vec<Node<'a>> = uses.iter().copied().filter(enumerates).collect();
    let repeated: Vec<Node<'a>> =
        runs.iter().copied().filter(|a| runs.iter().any(|b| a != b && if a.start() < b.start() { both_run(*a, *b) } else { both_run(*b, *a) })).collect();
    let edits = (|| {
        if local.kind != LocalKind::Local || local.ty.special() != Special::IEnumerableT {
            return None;
        }
        let decl = local.decl;
        if !decl.is(Kind::VariableDeclarator) || !std::ptr::eq(decl.file(), ctx.file) {
            return None;
        }
        let declaration = decl.parent().filter(|d| d.is(Kind::VariableDeclaration))?;
        if declaration.find_all(Kind::VariableDeclarator).count() != 1 {
            return None;
        }
        let ty_node = declaration.ty()?;
        if ty_node.is(Kind::ImplicitType) {
            return None;
        }
        let value = decl.child(Field::Value)?;
        if value.is(Kind::NullLiteral) {
            return None;
        }
        let elem = local.ty.args().first().copied()?;
        let elem_text = spell_type(ctx, ty_node, elem);
        let list_ty = format!("System.Collections.Generic.List<{elem_text}>");
        Some(vec![replace(ty_node, list_ty.clone()), replace(value, format!("new {list_ty}({})", value.text()))])
    })()
    .unwrap_or_default();
    for n in repeated {
        ctx.report_fix("PossibleMultipleEnumeration", n, format!("`{}` may be enumerated more than once", local.name), Safety::Suggestion, edits.clone());
    }
}

/// Runs its delegate before returning.
fn runs_at_once<'a>(ctx: &Ctx<'a, '_>, lambda: Node<'a>) -> bool {
    let call = lambda.parent().filter(|a| a.is(Kind::Argument)).and_then(|a| a.parent()?.parent());
    call.is_some_and(|c| {
        c.is(Kind::InvocationExpression)
            && ctx.model.call(c).is_some_and(|m| {
                m.container.is_named("System.Linq", "Enumerable")
                    || m.container.name == "Array"
                    || m.container.is_named("System.Collections.Generic", "List") && !matches!(m.name, "Add" | "Insert")
                    || m.container.is_named("System.Threading.Tasks", "Task") && m.name == "Run"
                    || m.container.is_named("System.Threading.Tasks", "Parallel")
            })
    })
}

fn captured<'a>(ctx: &mut Ctx<'a, '_>, local: LocalRef<'a>, uses: &[Node<'a>]) {
    let owner = local.function();
    for n in uses {
        // The outermost closure between the use and the variable.
        let closure = n.ancestors().take_while(|a| !a.contains(local.decl)).filter(|a| a.kind().is_lambda() || a.is(Kind::LocalFunctionStatement)).last();
        let Some(closure) = closure.filter(|c| owner != Some(*c) && !runs_at_once(ctx, *c) && !ctx.in_expression_tree(*n)) else { continue };
        if local.kind == LocalKind::Foreach && ctx.project.info.lang_version.0 < 50 {
            ctx.report("AccessToForEachVariableInClosure", *n, format!("`{}` is captured by a closure inside the loop", local.name));
            continue;
        }
        if local.kind == LocalKind::Using
            || local
                .decl
                .parent()
                .is_some_and(|p| p.is(Kind::VariableDeclaration) && p.parent().is_some_and(|s| s.is(Kind::UsingStatement) || s.has(Kind::KwUsing)))
        {
            ctx.report("AccessToDisposedClosure", *n, format!("`{}` may be disposed when this runs", local.name));
            continue;
        }
        let loops = closure
            .ancestors()
            .take_while(|a| !a.contains(local.decl) || a.kind().is_loop() && !a.body().is_some_and(|b| b.contains(local.decl)))
            .filter(|a| a.kind().is_loop())
            .last();
        let changed = uses.iter().any(|w| {
            let write = access_of(*w) != Use::Read && !closure.contains(*w);
            write && (w.start() > closure.end() || loops.is_some_and(|l| l.contains(*w)))
        });
        if changed {
            ctx.report("AccessToModifiedClosure", *n, format!("`{}` changes after this closure captured it", local.name));
        }
    }
}

fn dictionary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(then)) = (node.condition().map(Node::unparen), node.child(Field::Consequence)) else { return };
    let missing = c.is(Kind::PrefixUnaryExpression) && c.op() == "!";
    let test = if missing { c.expr().map_or(c, Node::unparen) } else { c };
    let Some(access) = test.expr().filter(|e| test.is(Kind::InvocationExpression) && e.is(Kind::MemberAccessExpression)) else { return };
    let (Some(dictionary), Some(name)) = (access.expr(), access.name()) else { return };
    let known = ctx.model.call(test).is_some_and(|m| m.name == "ContainsKey" && m.kind == MemberKind::Method);
    let ty = ctx.model.ty(dictionary);
    if !known || !ty.def().is_some_and(|d| d.is_named("System.Collections.Generic", "Dictionary") || d.is_named("System.Collections.Generic", "IDictionary")) {
        return;
    }
    let Some(key) = test.args().next().and_then(Node::expr) else { return };
    let same_entry = |e: Node<'a>| {
        e.is(Kind::ElementAccessExpression)
            && e.expr().is_some_and(|d| d.same_code(dictionary))
            && e.args().next().and_then(Node::expr).is_some_and(|k| k.same_code(key))
    };
    let adds = |e: Node<'a>| {
        e.is(Kind::InvocationExpression)
            && e.expr().is_some_and(|a| {
                a.is(Kind::MemberAccessExpression) && a.name().is_some_and(|n| n.text() == "Add") && a.expr().is_some_and(|d| d.same_code(dictionary))
            })
            && e.args().next().and_then(Node::expr).is_some_and(|k| k.same_code(key))
    };
    let fills = |e: Node<'a>| {
        let made = e.right().is_some_and(|r| r.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::CollectionExpression]));
        adds(e) || e.is(Kind::AssignmentExpression) && e.op() == "=" && e.left().is_some_and(same_entry) && !made
    };
    if missing {
        let body = statements(then);
        let Some(e) = body.first().and_then(|s| s.expr()) else { return };
        let adds = adds(e);
        let value = if adds { e.args().nth(1).and_then(Node::expr) } else { e.right() };
        // The value is computed even when the key exists.
        let safety = if value.is_some_and(steady) { Safety::Safe } else { Safety::Suggestion };
        let alone = cslint_rules_base::edits::one_target(ctx)
            && body.len() == 1
            && node.child(Field::Alternative).is_none()
            && !ctx.project.lookup(ty, "TryAdd").is_empty();
        let edits: Vec<Edit> =
            value.filter(|_| alone).map(|v| replace(node, format!("{}.TryAdd({}, {});", dictionary.text(), key.text(), v.text()))).into_iter().collect();
        if fills(e) {
            ctx.report_fix("CanSimplifyDictionaryLookupWithTryAdd", name, "`TryAdd` looks the key up once", safety, edits.clone());
        }
        if adds && body.len() == 1 {
            // Only worth saying when the type has `TryAdd` itself.
            if !ctx.project.lookup(ty, "TryAdd").is_empty() {
                ctx.report_fix("CA1864", test, "`TryAdd` looks the key up once", safety, edits);
            }
        }
    } else if cslint_rules_style::structure::never_completes(then)
        && node.child(Field::Alternative).is_none()
        && node.next_named().and_then(Node::expr).is_some_and(fills)
    {
        ctx.report("CanSimplifyDictionaryLookupWithTryAdd", name, "`TryAdd` looks the key up once");
    } else if then.walk().any(|n| same_entry(n) && access_of(n) == Use::Read) {
        let reads: Vec<Node<'a>> = then.walk().filter(|n| same_entry(*n)).collect();
        // Other uses of the dictionary in the branch might change it.
        let mentions =
            then.walk().filter(|n| n.same_code(dictionary) && !n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(*n))).count();
        let plain = steady(dictionary) && steady(key) && reads.iter().all(|r| access_of(*r) == Use::Read) && mentions == reads.len();
        let changed = then.walk().any(|n| n.same_code(key) && access_of(n) != Use::Read);
        let edits: Vec<Edit> = if plain && !changed {
            let value = fresh_name(node, "value");
            let call = replace(test, format!("{}.TryGetValue({}, out var {value})", dictionary.text(), key.text()));
            [call, cslint_rules_base::edits::claim(node)].into_iter().chain(reads.iter().map(|r| replace(*r, value.clone()))).collect()
        } else {
            vec![]
        };
        ctx.report_fix("CanSimplifyDictionaryLookupWithTryGetValue", name, "`TryGetValue` looks the key up once", Safety::Safe, edits.clone());
        ctx.report_fix("CA1854", test, "`TryGetValue` looks the key up once", Safety::Safe, edits);
    }
}
