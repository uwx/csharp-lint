//! Shorter equivalents for common shapes of code.
use super::statements::whole_lines;
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::relations::Conversion;
use cslint_lint::semantic::symbol::{Access, Attr, Const, Flags, MemberKind, Special};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::semantic::world::Named;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["MergeIntoLogicalPattern"], kinds: &[Kind::BinaryExpression], run: logical_pattern },
    Check {
        ids: &["ConvertIfStatementToNullCoalescingAssignment", "ConvertIfStatementToNullCoalescingExpression", "IDE0074"],
        kinds: &[Kind::IfStatement],
        run: coalescing_assignment,
    },
    Check { ids: &["ConvertIfStatementToConditionalTernaryExpression"], kinds: &[Kind::IfStatement], run: if_to_ternary },
    Check {
        ids: &["CA1822", "MemberCanBeMadeStatic.Local", "MemberCanBeMadeStatic.Global"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration],
        run: make_static,
    },
    Check { ids: &["InlineOutVariableDeclaration", "IDE0018"], kinds: &[Kind::VariableDeclarator], run: inline_out },
    Check { ids: &["JoinDeclarationAndInitializer"], kinds: &[Kind::VariableDeclarator], run: join_declaration },
    Check { ids: &["RedundantCast", "IDE0004"], kinds: &[Kind::CastExpression, Kind::AsExpression], run: redundant_cast },
    Check {
        ids: &["SwitchStatementMissingSomeEnumCasesNoDefault", "SwitchStatementHandlesSomeKnownEnumValuesWithDefault"],
        kinds: &[Kind::SwitchStatement],
        run: enum_switch,
    },
    Check { ids: &["ArrangeObjectCreationWhenTypeNotEvident"], kinds: &[Kind::ImplicitObjectCreationExpression], run: hidden_new_type },
];

/// `x == 1 || x == 2` and `x < 1 || x > 9`.
fn logical_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(9) || node.op() != "||" || ctx.in_expression_tree(node) {
        return;
    }
    let (Some(l), Some(r), Some(op)) = (node.left().map(Node::unparen), node.right().map(Node::unparen), node.operator()) else { return };
    let part = |n: Node<'a>| -> Option<(Node<'a>, String)> {
        let (subject, value) = (n.left()?, n.right()?);
        let simple = subject.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) && ctx.model.constant(value).is_some();
        if !n.is(Kind::BinaryExpression) || !simple || ctx.model.member(n).is_some() || subject.descendants().any(|d| d.is(Kind::InvocationExpression)) {
            return None;
        }
        let pattern = match n.op() {
            "==" => value.text().to_string(),
            "!=" => format!("not {}", value.text()),
            o @ ("<" | ">" | "<=" | ">=") => format!("{o} {}", value.text()),
            _ => return None,
        };
        Some((subject, pattern))
    };
    let (Some((a, p)), Some((b, q))) = (part(l), part(r)) else { return };
    // The pattern constant must already have the subject's type.
    let typed = [l, r].iter().all(|n| n.right().is_some_and(|v| ctx.project.implicit(ctx.model.ty(v), ctx.model.constant(v), ctx.model.ty(a)).is_some()));
    if a.same_code(b) && ctx.model.sym(a) == ctx.model.sym(b) && typed {
        ctx.report_fix(
            "MergeIntoLogicalPattern",
            op,
            "Both comparisons test the same value",
            Safety::Safe,
            vec![replace(node, format!("{} is {p} or {q}", a.text()))],
        );
    }
}

fn only_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if !node.is(Kind::Block) {
        return Some(node);
    }
    let statements: Vec<Node<'a>> = node.named().collect();
    match statements[..] {
        [s] => Some(s),
        _ => None,
    }
}

fn only_assignment<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let statement = only_statement(node).filter(|s| s.is(Kind::ExpressionStatement))?;
    statement.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=")
}

fn coalescing_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(body)) = (node.condition(), node.child(Field::Consequence)) else { return };
    if node.child(Field::Alternative).is_some() || !ctx.project.info.lang_version.at_least(8) {
        return;
    }
    let subject = match c.kind() {
        Kind::BinaryExpression if c.op() == "==" && ctx.model.member(c).is_none() => match (c.left(), c.right()) {
            (Some(l), Some(r)) if r.is(Kind::NullLiteral) => l,
            (Some(l), Some(r)) if l.is(Kind::NullLiteral) => r,
            _ => return,
        },
        Kind::IsPatternExpression if c.child(Field::Pattern).is_some_and(|p| p.text() == "null") => match c.expr() {
            Some(e) => e,
            None => return,
        },
        _ => return,
    };
    let Some(assignment) = only_assignment(body) else { return };
    let (Some(target), Some(value)) = (assignment.left(), assignment.right()) else { return };
    if target.same_code(subject) && !value.is(Kind::InitializerExpression) && ctx.model.ty(subject).can_be_null() && !ctx.model.ty(subject).is_any_pointer() {
        let keyword = node.find(Kind::KwIf).unwrap_or(node);
        let text = format!("{} ??= {};", subject.text(), value.text());
        ctx.report_fix("IDE0074", keyword, "Use `??=`", Safety::Safe, vec![replace(node, text.as_str())]);
        // `var x = a; if (x == null) x = b;` is `var x = a ?? b;`
        let first = node.prev_named().and_then(|p| {
            if p.is(Kind::LocalDeclarationStatement) {
                let mut all = p.find(Kind::VariableDeclaration)?.find_all(Kind::VariableDeclarator);
                let only = all.next().filter(|_| all.next().is_none())?;
                return only.child(Field::Value).filter(|_| ctx.model.declared(only).is_some_and(|l| ctx.model.local(subject) == Some(l)));
            }
            let e = p.expr().filter(|e| p.is(Kind::ExpressionStatement) && e.is(Kind::AssignmentExpression) && e.op() == "=")?;
            e.right().filter(|_| e.left().is_some_and(|l| l.same_code(subject)))
        });
        match first {
            Some(first) => {
                let simple = |n: Node<'a>| {
                    n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ObjectCreationExpression])
                        || n.kind().is_literal()
                };
                let same = ctx.model.ty(first).can_be_null() && ctx.model.ty(first).same(ctx.model.ty(subject));
                let edits = if same && simple(first) && simple(value) && !value.walk().any(|n| n.same_code(subject)) {
                    vec![Edit { range: first.end()..node.end(), text: format!(" ?? {};", value.text()) }]
                } else {
                    vec![]
                };
                ctx.report_fix("ConvertIfStatementToNullCoalescingExpression", keyword, "Use `??`", Safety::Safe, edits);
            }
            None => ctx.report_fix("ConvertIfStatementToNullCoalescingAssignment", keyword, "Use `??=`", Safety::Safe, vec![replace(node, text.as_str())]),
        }
    }
}

fn if_to_ternary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(a), Some(b)) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative).and_then(Node::body)) else { return };
    if node.parent_kind() == Kind::ElseClause {
        return;
    }
    let (Some(x), Some(y)) = (only_assignment(a), only_assignment(b)) else {
        ternary_argument(ctx, node, c, a, b);
        return;
    };
    let (Some(t), Some(u), Some(v), Some(w)) = (x.left(), y.left(), x.right(), y.right()) else { return };
    let plain = |n: Node<'a>| {
        !n.is_any(&[Kind::ConditionalExpression, Kind::BinaryExpression, Kind::LambdaExpression, Kind::InitializerExpression]) && n.is_single_line()
    };
    let alike = ctx.model.ty(v).is_known() && ctx.model.ty(v).same(ctx.model.ty(w));
    let null = |n: Node<'a>, other: Node<'a>| n.is(Kind::NullLiteral) && ctx.model.ty(other).is_reference_type();
    let same_type = alike || null(v, w) || null(w, v);
    // Several tests and two values are too much for one expression.
    if c.walk().filter(|n| n.is(Kind::BinaryExpression) && matches!(n.op(), "&&" | "||")).count() > 1 {
        return;
    }
    let declares = c.walk().any(|n| ctx.model.declared(n).is_some());
    // `x is T ? x as T : ...` would only hide a missing pattern.
    let type_test = c.is(Kind::IsExpression);
    if t.same_code(u) && !type_test && plain(v) && plain(w) && same_type && !declares {
        let keyword = node.find(Kind::KwIf).unwrap_or(node);
        let text = format!("{} = {} ? {} : {};", t.text(), c.text(), v.text(), w.text());
        ctx.report_fix(
            "ConvertIfStatementToConditionalTernaryExpression",
            keyword,
            "Both branches assign the same target",
            Safety::Safe,
            vec![replace(node, text)],
        );
    }
}

/// Both branches make the same call with one different argument.
fn ternary_argument<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, c: Node<'a>, a: Node<'a>, b: Node<'a>) {
    let call = |n: Node<'a>| only_statement(n).filter(|s| s.is(Kind::ExpressionStatement)).and_then(Node::expr).filter(|e| e.is(Kind::InvocationExpression));
    let (Some(x), Some(y)) = (call(a), call(b)) else { return };
    let same_target = x.expr().zip(y.expr()).is_some_and(|(l, r)| l.same_code(r)) && ctx.model.call(x).is_some() && ctx.model.call(x) == ctx.model.call(y);
    let (left, right): (Vec<Node<'a>>, Vec<Node<'a>>) = (x.args().collect(), y.args().collect());
    let different: Vec<(Node<'a>, Node<'a>)> = left.iter().copied().zip(right.iter().copied()).filter(|(l, r)| !l.same_code(*r)).collect();
    let [(l, r)] = different[..] else { return };
    let (Some(v), Some(w)) = (l.expr(), r.expr()) else { return };
    let plain = |n: Node<'a>| {
        (n.kind().is_literal() || n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])) && n.parent().is_some_and(|p| p.modifiers().next().is_none())
    };
    let known = ctx.model.ty(v).is_known() && ctx.model.ty(v).same(ctx.model.ty(w));
    let single = !c.walk().any(|n| ctx.model.declared(n).is_some() || n.is(Kind::BinaryExpression) && matches!(n.op(), "&&" | "||"));
    if same_target && left.len() == right.len() && plain(v) && plain(w) && known && single {
        let argument = format!("{} ? {} : {}", c.text(), v.text(), w.text());
        let text = format!("{}{}{};", ctx.file.slice(x.start()..v.start()), argument, ctx.file.slice(v.end()..x.end()));
        let keyword = node.find(Kind::KwIf).unwrap_or(node);
        // The condition would run after the arguments before it.
        let edits = if left.first() == Some(&l) { vec![replace(node, text)] } else { vec![] };
        ctx.report_fix("ConvertIfStatementToConditionalTernaryExpression", keyword, "Both branches make the same call", Safety::Safe, edits);
    }
}

/// Test runners and web services call these on an instance; obsolete members are not worth changing.
fn stays_instance<'a>(a: &Attr<'a>) -> bool {
    let runner = |n: &str| ["Xunit", "NUnit.Framework", "Microsoft.VisualStudio.TestTools.UnitTesting", "System.Web.Services"].contains(&n);
    let Some(t) = a.ty.def() else { return true };
    if a.is("System.ObsoleteAttribute") {
        return true;
    }
    runner(t.namespace) || t.base().and_then(Ty::def).is_some_and(|b| runner(b.namespace))
}

fn make_static<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let fixed = m.flags.any(Flags::STATIC | Flags::ABSTRACT | Flags::VIRTUAL | Flags::OVERRIDE | Flags::EXTERN | Flags::PARTIAL | Flags::AUTO);
    if fixed
        || m.container.is_interface()
        || m.container.is_static()
        || m.attributes().iter().chain(m.container.attributes()).any(stays_instance)
        || ctx.project.is_contract(m)
    {
        return;
    }
    if node.ancestor(Kind::ExtensionDeclaration).is_some() || !m.flags.has(Flags::HAS_BODY) {
        return;
    }
    for (n, info) in ctx.model.nodes().filter(|(n, _)| node.contains(*n)) {
        let instance = match info.sym {
            Sym::Member(u) => {
                !u.is_static()
                    && u.kind != MemberKind::Constructor
                    && !u.decl.is_some_and(|d| d.is(Kind::LocalFunctionStatement))
                    // `x.Member<'a>` goes through its own receiver.
                    && n.is_any(&[Kind::Identifier, Kind::GenericName])
                    && !n.parent().is_some_and(|p| {
                        p.is_any(&[Kind::MemberAccessExpression, Kind::MemberBindingExpression, Kind::Subpattern]) && p.name() == Some(n)
                            || p.is(Kind::AssignmentExpression) && p.parent_kind() == Kind::InitializerExpression && n.field() == Field::Left
                    })
            }
            // Primary constructor parameters are instance state.
            Sym::Local(l) => {
                l.kind == LocalKind::Parameter && l.function().is_some_and(|f| f.kind().is_type_declaration()) || l.kind == LocalKind::BackingField
            }
            Sym::None => n.is_any(&[Kind::This, Kind::Base]) || n.is(Kind::Identifier) && info.ty.is_error(),
            _ => false,
        };
        if instance {
            return;
        }
    }
    let message = format!("`{}` does not use instance state and can be static", m.name);
    let edits = static_edits(ctx, node, m);
    ctx.report_fix("CA1822", name, message.clone(), Safety::Safe, edits.clone());
    let used = ctx.usage.member(m);
    if used.reads + used.writes == 0 {
        return;
    }
    if m.access == Access::Private {
        ctx.report_fix("MemberCanBeMadeStatic.Local", name, message, Safety::Safe, edits);
    } else {
        ctx.report("MemberCanBeMadeStatic.Global", name, message);
    }
}

/// Callers that name an instance would have to change, so the fix is for members that only this file can use, and by name.
fn static_edits<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> Vec<Edit> {
    let here = m.access == Access::Private && m.container.decls.get().is_some_and(|d| d.len() == 1);
    let by_name = ctx.model.nodes().filter(|(_, i)| i.sym.member() == Some(m)).all(|(n, _)| {
        !n.is(Kind::MemberAccessExpression)
            && !n.parent().is_some_and(|p| p.is_any(&[Kind::MemberAccessExpression, Kind::MemberBindingExpression]) && p.name() == Some(n))
    });
    if !here || !by_name {
        return vec![];
    }
    let access = ["public", "private", "protected", "internal"];
    let after = node.modifiers().filter(|w| access.contains(&w.text())).last().and_then(Node::next_leaf);
    let first = node.children().find(|c| !c.is(Kind::AttributeList)).unwrap_or(node);
    vec![insert(after.unwrap_or(first).start(), "static ")]
}

/// Uses of a local in source order.
fn uses<'a>(ctx: &Ctx<'a, '_>, declarator: Node<'a>) -> Vec<Node<'a>> {
    let Some(local) = ctx.model.declared(declarator) else { return Vec::new() };
    ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(local)).map(|(n, _)| n).collect()
}

/// The local declaration statement when it declares nothing else.
fn sole_statement<'a>(declarator: Node<'a>) -> Option<Node<'a>> {
    let declaration = declarator.parent()?;
    let statement = declaration.parent().filter(|s| s.is(Kind::LocalDeclarationStatement))?;
    (declaration.find_all(Kind::VariableDeclarator).count() == 1).then_some(statement)
}

fn inline_out<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(name), Some(block)) = (node.name(), node.ancestor(Kind::Block)) else { return };
    if node.parent().and_then(Node::parent).is_none_or(|s| !s.is(Kind::LocalDeclarationStatement) || s.modifiers().next().is_some()) {
        return;
    }
    // An initializer is lost, so it must be a constant.
    if node.child(Field::Value).is_some_and(|v| ctx.model.constant(v).is_none() && !v.is(Kind::DefaultExpression)) {
        return;
    }
    let uses = uses(ctx, node);
    let Some(first) = uses.first().copied() else { return };
    // A variable nobody reads is reported as such instead.
    if uses.iter().all(|u| cslint_lint::usage::access_of(*u) == cslint_lint::usage::Access::Write) {
        return;
    }
    let argument = first.parent().filter(|a| a.is(Kind::Argument) && a.has_modifier("out"));
    let (Some(_), Some(ty), Some(local)) = (argument, node.parent().and_then(Node::ty), ctx.model.declared(node)) else { return };
    // The variable is visible from the enclosing statement on; loops and nested functions narrow that.
    let Some(statement) = first.ancestors().find(|a| a.kind().is_statement()) else { return };
    let narrow = statement.kind().is_loop() || first.ancestors().take_while(|a| *a != statement).any(|a| a.kind().is_lambda());
    let scope = if narrow { statement } else { statement.parent().unwrap_or(statement) };
    if uses.iter().any(|u| !scope.contains(*u)) || !block.contains(scope) {
        return;
    }
    // `ready && TryGet(out x)` may skip the call and read the initial value afterwards.
    if node.child(Field::Value).is_some() && !cslint_lint::flow::liveness(ctx.model).dead.contains(&node) {
        return;
    }
    let edits = match sole_statement(node) {
        Some(s) if ctx.model.ty(first).same(local.ty) => {
            let written = if ty.is(Kind::ImplicitType) { "var" } else { ty.text() };
            vec![delete(whole_lines(s)), Edit { range: first.range(), text: format!("{written} {}", first.text()) }]
        }
        _ => vec![],
    };
    let statement = sole_statement(node).unwrap_or(name);
    for (id, at) in [("InlineOutVariableDeclaration", name), ("IDE0018", statement)] {
        ctx.report_fix(id, at, format!("Declare `{}` where it is assigned", local.name), Safety::Safe, edits.clone());
    }
}

fn join_declaration<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.child(Field::Value).is_some() {
        return;
    }
    let Some(declaration) = node.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement)) else { return };
    let (Some(name), Some(ty)) = (node.name(), node.parent().and_then(Node::ty)) else { return };
    let uses = uses(ctx, node);
    let Some(first) = uses.first().copied() else { return };
    let Some(assignment) = first.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.op() == "=" && first.field() == Field::Left) else { return };
    let Some(statement) = assignment.parent().filter(|s| s.is(Kind::ExpressionStatement)) else { return };
    // Same block, so every later use stays in scope.
    if statement.parent() != declaration.parent() || assignment.right().is_none_or(|r| r.contains(first) || uses.iter().any(|u| r.contains(*u))) {
        return;
    }
    let edits = match sole_statement(node) {
        Some(s) => vec![delete(whole_lines(s)), Edit { range: first.start()..first.start(), text: format!("{} ", ty.text()) }],
        None => vec![],
    };
    ctx.report_fix("JoinDeclarationAndInitializer", name, "Declare the variable where it gets its value", Safety::Safe, edits);
}

fn redundant_cast<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(ty)) = (node.expr(), node.ty()) else { return };
    let (from, to) = (ctx.model.ty(e), ctx.model.ty(ty));
    if !from.is_known() || from.has_error() || to.has_error() || from.is_dynamic() || to.is_dynamic() || ctx.model.member(node).is_some() {
        return;
    }
    let identity = from.same(to);
    let mut outer = node;
    while let Some(p) = outer.parent().filter(|p| p.is(Kind::ParenthesizedExpression)) {
        outer = p;
    }
    // An upcast is also redundant where the context converts to a type the operand reaches by itself.
    let upcast = matches!(ctx.project.implicit(from, None, to), Some(Conversion::Reference)) && {
        let returned = outer.parent().is_some_and(|p| p.is_any(&[Kind::ReturnStatement, Kind::ArrowExpressionClause]));
        returned && converts(ctx, from, ctx.model.converted(node))
    };
    // A lambda has to be cast before it can be invoked, and the cast often supplies the delegate type.
    if e.unparen().kind().is_lambda() || e.unparen().is(Kind::AnonymousMethodExpression) {
        return;
    }
    // These get their type from the cast unless the place they stand in asks for the same one.
    let untyped = [Kind::CollectionExpression, Kind::ImplicitObjectCreationExpression, Kind::NullLiteral];
    if e.unparen().is_any(&untyped) || e.unparen().is(Kind::DefaultExpression) && e.unparen().ty().is_none() {
        let typed = outer.parent().is_some_and(|p| match p.kind() {
            Kind::VariableDeclarator => p.parent().and_then(Node::ty).is_some_and(|t| !t.is(Kind::ImplicitType)),
            Kind::AssignmentExpression => outer.field() == Field::Right,
            Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::PropertyDeclaration => true,
            _ => false,
        });
        if !typed || !ctx.model.converted(outer).same(to) {
            return;
        }
    }
    let boxing = from.is_type_param()
        && to.is(Special::Object)
        && ctx.model.converted(node).is(Special::Object)
        && node.parent().is_some_and(|p| {
            p.is_any(&[
                Kind::Argument,
                Kind::ReturnStatement,
                Kind::ArrowExpressionClause,
                Kind::AssignmentExpression,
                Kind::InitializerExpression,
                Kind::VariableDeclarator,
            ])
        });
    if !identity && !upcast && !boxing && !implied_numeric(ctx, outer, e, from, to) {
        return;
    }
    let (range, edits) = if node.is(Kind::AsExpression) {
        (e.end()..node.end(), vec![delete(e.end()..node.end())])
    } else {
        let close = node.find(Kind::RParen).map_or(ty.end(), Node::end);
        (node.start()..close, vec![delete(node.start()..e.start())])
    };
    // `-(int)x` style neighbours could glue operators together without the cast.
    let edits = if e.is(Kind::PrefixUnaryExpression) { vec![] } else { edits };
    // The declared type makes the cast redundant; restating it keeps `var` from replacing it at the same time.
    let mut edits = edits;
    let declared = outer.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty);
    if let Some(t) = declared.filter(|_| !edits.is_empty() && !identity) {
        edits.push(replace(t, t.text()));
    }
    for id in ["RedundantCast", "IDE0004"] {
        ctx.report_fix(id, range.clone(), format!("The value already is `{}`", from.bare(ctx.project.world).display()), Safety::Safe, edits.clone());
    }
}

/// Whether the short name of `ty`, and of its type arguments, means that type at `node`.
pub fn is_nameable<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, ty: Ty<'a>) -> bool {
    if let Some(element) = ty.element() {
        return is_nameable(ctx, node, element);
    }
    let TyKind::Named(def, args) = ty.kind else { return ty.is_type_param() };
    let env = ctx.project.env(node, ctx.model.enclosing_type(node));
    let visible = def.special.keyword().is_some()
        || def.container.is_some_and(|c| is_nameable(ctx, node, Ty::named(ctx.project.world, c, &[])))
        || !env.is_ambiguous(node.file(), def.name, def.arity) && matches!(env.simple(node.file(), def.name, def.arity), Some(Named::Type(t)) if t == def);
    visible && args.iter().all(|a| is_nameable(ctx, node, *a))
}

/// A numeric cast the surrounding operator or target performs anyway.
fn implied_numeric<'a>(ctx: &Ctx<'a, '_>, outer: Node<'a>, operand: Node<'a>, from: Ty<'a>, to: Ty<'a>) -> bool {
    if !from.is_numeric() || !to.is_numeric() {
        return false;
    }
    let constant = ctx.model.constant(operand);
    let implicit = matches!(ctx.project.implicit(from, constant, to), Some(Conversion::Numeric | Conversion::Constant));
    let Some(parent) = outer.parent().filter(|_| implicit) else { return false };
    match parent.kind() {
        Kind::BinaryExpression if matches!(parent.op(), "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!=") => {
            let other = if parent.left() == Some(outer) { parent.right() } else { parent.left() };
            let other = other.map_or_else(|| Ty::error(ctx.project.world), |o| ctx.model.ty(o));
            // `uint` with a signed operand is computed as `long` with or without the cast.
            let widens = from.is(Special::UInt32) && to.is(Special::Int64) && matches!(other.special(), Special::Int32 | Special::Int16 | Special::SByte);
            other.same(to) || widens
        }
        Kind::AssignmentExpression => outer.field() == Field::Right && parent.left().is_some_and(|l| ctx.model.ty(l).same(to)),
        Kind::VariableDeclarator => parent.parent().and_then(Node::ty).is_some_and(|t| !t.is(Kind::ImplicitType) && ctx.model.ty(t).same(to)),
        _ => false,
    }
}

fn converts<'a>(ctx: &Ctx<'a, '_>, from: Ty<'a>, to: Ty<'a>) -> bool {
    to.is_known() && matches!(ctx.project.implicit(from, None, to), Some(Conversion::Identity | Conversion::Reference))
}

fn enum_switch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(keyword)) = (node.expr(), node.find(Kind::KwSwitch)) else { return };
    let Some(def) = ctx.model.ty(e).def().filter(|d| d.is_enum()) else { return };
    let mut handled: Vec<i128> = Vec::new();
    let mut default = false;
    for label in node.find_all(Kind::SwitchSection).flat_map(Node::named) {
        match label.kind() {
            Kind::DefaultLabel => default = true,
            Kind::CaseLabel => {
                // Anything beyond plain constants makes coverage unclear.
                if label.has(Kind::WhenClause) {
                    return;
                }
                let constant = label.child(Field::Pattern).and_then(Node::expr).and_then(|c| ctx.model.constant(c)).and_then(Const::as_int);
                match constant {
                    Some(v) => handled.push(v),
                    None => return,
                }
            }
            _ => {}
        }
    }
    let missing: Vec<&str> = def
        .members()
        .all
        .iter()
        .filter(|m| m.kind == MemberKind::EnumMember)
        .filter(|m| m.constant().and_then(Const::as_int).is_some_and(|v| !handled.contains(&v)))
        .map(|m| m.name)
        .collect();
    // A `default` that throws is there for values the enum does not name.
    let refuses = node.find_all(Kind::SwitchSection).filter(|s| s.has(Kind::DefaultLabel)).any(|s| s.has(Kind::ThrowStatement));
    if missing.is_empty() && refuses || handled.is_empty() {
        return;
    }
    if missing.is_empty() {
        ctx.report("SwitchStatementHandlesSomeKnownEnumValuesWithDefault", keyword, "Every named value has a case; `default` only sees unnamed ones");
        return;
    }
    let shown = missing.iter().take(3).map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
    let more = if missing.len() > 3 { format!(" and {} more", missing.len() - 3) } else { String::new() };
    if default {
        let section = node.find_all(Kind::SwitchSection).find(|s| s.has(Kind::DefaultLabel));
        let label = section.and_then(|s| s.find(Kind::DefaultLabel));
        let edits = label
            .map(|d| {
                let ty = super::edits::spell_type(ctx, d, ctx.model.ty(e));
                let nl = ctx.file.newline();
                let indent = ctx.file.indent_at(d.start());
                let line = ctx.file.line_range(d.line()).start;
                let alone = ctx.file.slice(line..d.start()).trim().is_empty();
                let labels: Vec<String> = missing.iter().map(|m| format!("case {ty}.{m}:")).collect();
                if alone {
                    let text: String = labels.iter().map(|l| format!("{indent}{l}{nl}")).collect();
                    vec![cslint_lint::insert(line, text)]
                } else {
                    vec![cslint_lint::insert(d.start(), labels.join(" ") + " ")]
                }
            })
            .unwrap_or_default();
        let message = format!("Only `default` handles {shown}{more}");
        ctx.report_fix("SwitchStatementHandlesSomeKnownEnumValuesWithDefault", keyword, message, Safety::Safe, edits);
    } else {
        let constants: Vec<Node<'a>> = node.find_all(Kind::SwitchSection).flat_map(Node::named).filter_map(|l| l.child(Field::Pattern)?.expr()).collect();
        let edits = super::edits::enum_cases(ctx, node, def, &constants);
        ctx.report_fix("SwitchStatementMissingSomeEnumCasesNoDefault", keyword, format!("Nothing handles {shown}{more}"), Safety::Suggestion, edits);
    }
}

fn hidden_new_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(parent) = node.parent() else { return };
    // A declaration, or an element of a collection whose type is spelled out, shows the type.
    // An expression body sits right next to the return type.
    let nested = parent.is(Kind::InitializerExpression) && parent.parent_kind() == Kind::AssignmentExpression;
    if !nested && !parent.is_any(&[Kind::Argument, Kind::ReturnStatement, Kind::AssignmentExpression, Kind::CollectionExpression]) {
        return;
    }
    // The elements of a collection right behind its declared type.
    let declared = parent.is(Kind::CollectionExpression)
        && matches!(parent.parent_kind(), Kind::VariableDeclarator | Kind::PropertyDeclaration | Kind::ArrowExpressionClause);
    if declared {
        return;
    }
    let ty = ctx.model.converted(node).strip_nullable();
    let Some(new) = node.find(Kind::KwNew).filter(|_| ty.is_known() && !ty.has_error()) else { return };
    let text = format!("new {}", ty.bare(ctx.project.world).display());
    let mut edits = Vec::new();
    if is_nameable(ctx, node, ty) {
        edits = ctx.pin_imports(ty);
        edits.push(replace(new, text));
    }
    ctx.report_fix("ArrangeObjectCreationWhenTypeNotEvident", new, "Name the created type; it is not visible here", Safety::Safe, edits);
}
