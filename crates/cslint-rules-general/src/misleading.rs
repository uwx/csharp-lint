//! Code that reads differently from what it does, and boolean assignments with a shorter form.
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};
use cslint_rules_base::statements::whole_lines;
use rustc_hash::{FxHashMap, FxHashSet};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CSharp14OverloadResolutionWithSpanBreakingChange"], kinds: &[Kind::InvocationExpression], run: span_overload },
    Check { ids: &["MisleadingBodyLikeStatement", "BadChildStatementIndent"], kinds: &[Kind::Block], run: following_statements },
    Check {
        ids: &["ReplaceWithSimpleAssignment.True", "ReplaceWithSimpleAssignment.False", "RemoveRedundantOrStatement.True", "RemoveRedundantOrStatement.False"],
        kinds: &[Kind::AssignmentExpression],
        run: constant_compound,
    },
    Check {
        ids: &["ReplaceWithSingleAssignment.True", "ReplaceWithSingleAssignment.False"],
        kinds: &[Kind::LocalDeclarationStatement],
        run: declared_then_set,
    },
    Check { ids: &["InconsistentlySynchronizedField"], kinds: &[Kind::ClassDeclaration], run: half_locked },
];

/// Arrays convert to spans implicitly since C# 14, so extension calls in expression trees moved from
/// `Enumerable` to `MemoryExtensions`, which query providers and the interpreter may not support.
fn span_overload<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named("System", "MemoryExtensions")) else { return };
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(target), Some(name)) = (callee.expr(), callee.name()) else { return };
    let query = node.ancestors().any(|a| a.is(Kind::QueryExpression) && ctx.model.ty(a).is_named("System.Linq", "IQueryable", 1));
    if ctx.model.ty(target).strip_nullable().element().is_some() && (query || ctx.in_expression_tree(node)) {
        let message = format!("Since C# 14 this calls `MemoryExtensions.{}`, which this expression tree may not support", m.name);
        let helper = cslint_rules_base::edits::type_name(ctx, node, "System.Linq", "Enumerable");
        let mut args = vec![target.text().to_string()];
        args.extend(node.args().filter_map(Node::expr).map(|a| a.text().to_string()));
        let edits = vec![replace(node, format!("{helper}.{}({})", m.name, args.join(", ")))];
        ctx.report_fix("CSharp14OverloadResolutionWithSpanBreakingChange", name, message, Safety::Suggestion, edits);
    }
}

fn embedded<'a>(statement: Node<'a>) -> Option<Node<'a>> {
    match statement.kind() {
        Kind::IfStatement => match statement.child(Field::Alternative) {
            Some(other) => other.named().last(),
            None => statement.child(Field::Consequence).or_else(|| statement.body()),
        },
        Kind::ForStatement | Kind::ForeachStatement | Kind::WhileStatement | Kind::UsingStatement | Kind::LockStatement => statement.body(),
        _ => None,
    }
}

fn width(indent: &str) -> usize {
    indent.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

fn following_statements<'a>(ctx: &mut Ctx<'a, '_>, block: Node<'a>) {
    let statements: Vec<Node<'a>> = block.named().collect();
    for s in &statements {
        child_indent(ctx, *s);
    }
    for pair in statements.windows(2) {
        let (first, next) = (pair[0], pair[1]);
        let starts_line = |n: Node<'a>| ctx.file.line_col(n.start()).1 as usize == ctx.file.indent_at(n.start()).len();
        let indent = |n: Node<'a>| width(ctx.file.indent_at(n.start()));
        let whitespace = |n: Node<'a>| ctx.file.line_range(n.line()).start..n.start();
        let same_line = next.line() == first.end_line();
        if ctx.file.comments_in(first.end()..next.start()).next().is_some() {
            continue;
        }
        let declared = first.is(Kind::LocalDeclarationStatement) && first.has(Kind::KwUsing) && !first.text().starts_with("await");
        let body = embedded(first);
        let empty =
            body.is_some_and(|b| b.is(Kind::EmptyStatement) || b.is(Kind::Block) && b.named().next().is_none()) && first.child(Field::Alternative).is_none();
        let message = "This looks like the body of the statement before it, but always runs";
        if declared || empty {
            let leads = first == statements[0] && first.line() == block.line();
            if next.is(Kind::Block) {
                ctx.report("MisleadingBodyLikeStatement", next.start()..next.start() + 1, message);
            } else if leads {
                ctx.report("MisleadingBodyLikeStatement", next, message);
            } else if !same_line && next.line() == first.end_line() + 1 && starts_line(next) && (!starts_line(first) || indent(next) > indent(first)) {
                let edits =
                    if starts_line(first) { vec![Edit { range: whitespace(next), text: ctx.file.indent_at(first.start()).to_string() }] } else { vec![] };
                ctx.report_fix("MisleadingBodyLikeStatement", whitespace(next), message, Safety::Safe, edits);
            }
            continue;
        }
        let Some(body) = body.filter(|b| !b.is(Kind::Block)) else { continue };
        if !same_line && starts_line(first) && starts_line(next) && body.start() > first.start() && indent(next) > indent(first) {
            let edits = vec![Edit { range: whitespace(next), text: ctx.file.indent_at(first.start()).to_string() }];
            let message = "This statement is indented like a body, but always runs";
            ctx.report_fix("BadChildStatementIndent", whitespace(next), message, Safety::Safe, edits);
        }
    }
}

/// A body on its own line that is not indented.
fn child_indent<'a>(ctx: &mut Ctx<'a, '_>, statement: Node<'a>) {
    let body = if statement.is(Kind::DoStatement) { statement.body() } else { embedded(statement) };
    let Some(body) = body.filter(|b| !b.is_any(&[Kind::Block, Kind::EmptyStatement])) else { return };
    let line = ctx.file.line_range(body.line()).start;
    let on_its_own = ctx.file.slice(line..body.start()).trim().is_empty() && body.line() > statement.line();
    // Stacked loops or `using` statements of one kind share a level by convention.
    let stacks = |n: Node<'a>| n.is_any(&[Kind::ForStatement, Kind::ForeachStatement, Kind::WhileStatement, Kind::UsingStatement, Kind::LockStatement]);
    let nested = statement.kind() == body.kind() && stacks(body) || ctx.file.has_trivia(statement.start()..body.start());
    if on_its_own && !nested && width(ctx.file.indent_at(body.start())) <= width(ctx.file.indent_at(statement.start())) {
        let indent = ctx.file.indent_at(statement.start());
        let step = if indent.starts_with('\t') { "\t" } else { "    " };
        let edits = vec![Edit { range: line..body.start(), text: format!("{indent}{step}") }];
        ctx.report_fix("BadChildStatementIndent", line..body.start(), "Indent the body of the statement above", Safety::Safe, edits);
    }
}

fn constant_compound<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(Const::Bool(value)) = ctx.model.constant(right) else { return };
    let absorbs = match node.op() {
        "|=" => *value,
        "&=" => !*value,
        _ => return,
    };
    // Reading a property or an element may do something.
    let plain = left.is(Kind::Identifier) && (ctx.model.local(left).is_some() || ctx.model.member(left).is_some_and(|m| m.is_field()));
    let suffix = if *value { "True" } else { "False" };
    if absorbs {
        let edits = if plain { vec![replace(node, format!("{} = {}", left.text(), right.text()))] } else { vec![] };
        ctx.report_fix(&format!("ReplaceWithSimpleAssignment.{suffix}"), node, format!("The result is always `{value}`"), Safety::Safe, edits);
        return;
    }
    let Some(statement) = node.parent().filter(|p| p.is(Kind::ExpressionStatement)) else { return };
    let removable = plain && statement.parent_kind() == Kind::Block;
    let edits = if removable { vec![cslint_lint::delete(whole_lines(statement))] } else { vec![] };
    ctx.report_fix(&format!("RemoveRedundantOrStatement.{suffix}"), statement, "This assignment changes nothing", Safety::Safe, edits);
}

fn declared_then_set<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut declarators = node.descendants().filter(|n| n.is(Kind::VariableDeclarator));
    let (Some(declarator), None) = (declarators.next(), declarators.next()) else { return };
    let (Some(value), Some(local)) = (declarator.child(Field::Value), ctx.model.declared(declarator)) else { return };
    let Some(Const::Bool(initial)) = ctx.model.constant(value) else { return };
    let Some(test) = node.parent().and_then(|b| b.named().skip_while(|n| *n != node).nth(1)).filter(|n| n.is(Kind::IfStatement)) else { return };
    if test.child(Field::Alternative).is_some() {
        return;
    }
    let (Some(condition), Some(mut body)) = (test.condition(), embedded(test)) else { return };
    if body.is(Kind::Block) {
        let mut inner = body.named();
        let (Some(only), None) = (inner.next(), inner.next()) else { return };
        body = only;
    }
    let Some(set) = body.expr().filter(|e| body.is(Kind::ExpressionStatement) && e.is(Kind::AssignmentExpression) && e.op() == "=") else { return };
    if set.left().and_then(|l| ctx.model.local(l)) != Some(local) || set.right().and_then(|r| ctx.model.constant(r)) != Some(&Const::Bool(!initial)) {
        return;
    }
    let mentions = condition.walk().any(|n| ctx.model.local(n) == Some(local));
    let declares = condition.walk().any(|n| ctx.model.declared(n).is_some());
    let edits = if mentions || declares || !ctx.model.ty(condition).is_bool() {
        vec![]
    } else {
        let text = if *initial { super::nesting::negate(ctx, condition) } else { condition.unparen().text().to_string() };
        let text = format!("{}{text};", ctx.file.slice(node.start()..value.start()));
        vec![Edit { range: node.start()..test.end(), text }]
    };
    let id = if *initial { "ReplaceWithSingleAssignment.True" } else { "ReplaceWithSingleAssignment.False" };
    ctx.report_fix(id, node.start()..test.end(), format!("Assign the condition to `{}` directly", local.name), Safety::Safe, edits);
}

/// ReSharper weighs all fields of a class against each other. This only covers the plain case: the locks of
/// the class guard a single field, and at least as many members use it with a lock as without.
fn half_locked<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.descendants().any(|n| n.is(Kind::LockStatement)) {
        return;
    }
    let Some(t) = ctx.model.type_at(node) else { return };
    let fields: FxHashSet<MemberRef<'a>> = t
        .members()
        .all
        .iter()
        .map(|m| &**m)
        .filter(|m| {
            // Unchanging values are safe to share.
            let fixed = m.flags.has(Flags::READONLY) && (m.ty.is_value_type() || m.ty.is_string());
            m.is_field() && !m.flags.has(Flags::CONST) && !fixed
        })
        .collect();
    let mut guarded: FxHashSet<MemberRef<'a>> = FxHashSet::default();
    let mut with: FxHashMap<MemberRef<'a>, FxHashSet<Node<'a>>> = FxHashMap::default();
    let mut without: FxHashMap<MemberRef<'a>, Vec<(Node<'a>, Node<'a>)>> = FxHashMap::default();
    for n in node.descendants().filter(|n| n.is(Kind::Identifier)) {
        let Some(m) = ctx.model.member(n) else { continue };
        let Some(member) = n.ancestors().find(|a| a.is(Kind::AccessorDeclaration) || a.kind().is_member_declaration()) else { continue };
        let lock = n.ancestors().take_while(|a| *a != member).find(|a| a.is(Kind::LockStatement));
        // Which lock protects a helper depends on its callers.
        if m.is_method() && m.container == t && (lock.is_some() || member.is(Kind::ConstructorDeclaration)) {
            return;
        }
        if !fields.contains(&m) || n.ancestors().find(|a| a.kind().is_type_declaration()) != Some(node) {
            continue;
        }
        if member.is(Kind::ConstructorDeclaration) || member.is(Kind::FieldDeclaration) || lock.is_some_and(|l| l.expr().is_some_and(|e| e.contains(n))) {
            continue;
        }
        let whole = cslint_lint::usage::access_expression(n);
        let parent = whole.parent();
        if parent.is_some_and(|p| p.is(Kind::Argument) && (p.has_modifier("ref") || p.has_modifier("out"))) {
            return;
        }
        if lock.is_none() {
            without.entry(m).or_default().push((member, n));
            continue;
        }
        // A function made inside the lock may run after it.
        if n.ancestors().take_while(|a| Some(*a) != lock).any(|a| a.kind().is_function_boundary()) {
            return;
        }
        if parent.is_some_and(|p| p.is(Kind::AssignmentExpression) && matches!(p.op(), "=" | "??=") && p.left() == Some(whole)) {
            return;
        }
        guarded.insert(m);
        with.entry(m).or_default().insert(member);
    }
    let [field] = guarded.into_iter().collect::<Vec<_>>()[..] else { return };
    if field.kind != MemberKind::Field {
        return;
    }
    let Some(open) = without.remove(&field) else { return };
    let members: FxHashSet<Node<'a>> = open.iter().map(|(m, _)| *m).collect();
    if members.len() > with[&field].len() {
        return;
    }
    let lock_expr = node
        .descendants()
        .filter(|n| n.is(Kind::Identifier) && ctx.model.member(*n) == Some(field))
        .find_map(|n| n.ancestors().take_while(|a| !a.kind().is_member_declaration()).find(|a| a.is(Kind::LockStatement)).and_then(|l| l.expr()))
        .filter(|e| std::ptr::eq(e.file(), ctx.file));
    for (_, at) in open {
        let edits = lock_expr
            .and_then(|e| {
                let stmt = at
                    .ancestors()
                    .take_while(|a| !a.kind().is_member_declaration())
                    .find(|a| a.parent().is_some_and(|p| p.is_any(&[Kind::Block, Kind::SwitchSection])))?;
                if stmt.is(Kind::LocalDeclarationStatement) {
                    return None;
                }
                Some(vec![replace(stmt, format!("lock ({}) {{ {} }}", e.text(), stmt.text()))])
            })
            .unwrap_or_default();
        ctx.report_fix("InconsistentlySynchronizedField", at, format!("Other code only uses `{}` inside a `lock`", field.name), Safety::Suggestion, edits);
    }
}
