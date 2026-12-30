//! Statement-level redundancies and mistakes.
use cslint_lint::semantic::symbol::{Flags, Special};
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use std::ops::Range;

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS0642"], kinds: &[Kind::EmptyStatement], run: empty_statement },
    Check { ids: &["CS1522"], kinds: &[Kind::SwitchStatement], run: empty_switch },
    Check { ids: &["CA2200", "PossibleIntendedRethrow"], kinds: &[Kind::ThrowStatement], run: rethrow },
    Check { ids: &["RedundantCatchClause"], kinds: &[Kind::TryStatement], run: redundant_catch },
    Check { ids: &["RedundantJumpStatement"], kinds: &[Kind::ReturnStatement, Kind::ContinueStatement], run: redundant_jump },
    Check { ids: &["CS4014"], kinds: &[Kind::ExpressionStatement], run: not_awaited },
    Check { ids: &["EmptyRegion"], kinds: &[Kind::CompilationUnit], run: empty_region },
    Check { ids: &["UsingStatementResourceInitialization"], kinds: &[Kind::LocalDeclarationStatement], run: using_initializer },
];

/// The node's range widened to its full lines when nothing else shares them.
pub fn whole_lines<'a>(node: Node<'a>) -> Range<u32> {
    let file = node.file();
    let (first, last) = (file.line_range(node.line()), file.line_range(node.end_line()));
    let alone = file.slice(first.start..node.start()).trim().is_empty() && file.slice(node.end()..last.end).trim().is_empty();
    if alone { first.start..last.end } else { node.range() }
}

fn empty_statement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // `while (Step()) ;` is an idiom; the compiler only flags conditionals and block-taking statements.
    let suspicious = match node.parent_kind() {
        Kind::IfStatement => node.parent().is_some_and(|p| p.child(Field::Alternative).is_none()),
        Kind::ElseClause | Kind::LockStatement | Kind::UsingStatement | Kind::FixedStatement => true,
        Kind::WhileStatement | Kind::ForStatement | Kind::ForeachStatement => node.parent().and_then(Node::next_named).is_some_and(|n| n.is(Kind::Block)),
        _ => false,
    };
    if suspicious {
        ctx.report("CS0642", node, "This empty statement is the whole body; the semicolon may be a mistake");
    }
}

fn empty_switch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has(Kind::SwitchSection) {
        if let Some(brace) = node.find(Kind::LBrace) {
            ctx.report("CS1522", brace, "The switch has no sections");
        }
    }
}

fn rethrow<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(e) else { return };
    // Only the innermost catch can be rethrown with a bare `throw`.
    let catch = node.ancestors().take_while(|a| !a.kind().is_function_boundary()).find(|a| a.is(Kind::CatchClause));
    let Some(catch) = catch.filter(|c| c.find(Kind::CatchDeclaration) == Some(local.decl)) else { return };
    let reassigned = catch.descendants().any(|n| n.is(Kind::AssignmentExpression) && n.left().is_some_and(|l| ctx.model.local(l) == Some(local)));
    if !reassigned {
        for id in ["CA2200", "PossibleIntendedRethrow"] {
            ctx.report_fix(id, node, format!("`throw {};` resets the stack trace; use `throw;`", e.text()), Safety::Suggestion, vec![replace(node, "throw;")]);
        }
    }
}

fn redundant_catch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let clauses: Vec<Node<'a>> = node.find_all(Kind::CatchClause).collect();
    let only_rethrows = |c: &Node<'a>| {
        let statements: Vec<Node<'a>> = c.body().into_iter().flat_map(Node::named).collect();
        c.find(Kind::CatchFilterClause).is_none() && matches!(statements[..], [s] if s.is(Kind::ThrowStatement) && s.expr().is_none())
    };
    if clauses.len() == 1 && !node.has(Kind::FinallyClause) && only_rethrows(&clauses[0]) {
        let body = node.children().find(|c| c.is(Kind::Block));
        let edits = body.map(|b| vec![replace(node, b.text())]).unwrap_or_default();
        ctx.report_fix("RedundantCatchClause", clauses[0], "This clause only rethrows", Safety::Safe, edits);
        return;
    }
    // A rethrowing clause still matters when a later, broader clause would catch the exception.
    for c in clauses.iter().rev().take_while(|c| only_rethrows(c)) {
        let removable = clauses.len() > 1 || node.has(Kind::FinallyClause);
        let edits = if removable { vec![delete(whole_lines(*c))] } else { vec![] };
        ctx.report_fix("RedundantCatchClause", *c, "This clause only rethrows", Safety::Safe, edits);
    }
}

fn redundant_jump<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.expr().is_some() {
        return;
    }
    // Walk outwards while the statement is the last thing executed.
    let mut current = node;
    loop {
        let Some(parent) = current.parent() else { return };
        match parent.kind() {
            Kind::Block => {
                if current.next_named().is_some() {
                    return;
                }
            }
            Kind::IfStatement | Kind::ElseClause => {}
            k if k.is_loop() && node.is(Kind::ContinueStatement) => break,
            k if node.is(Kind::ReturnStatement) && (k.is_function_boundary() || k.is_member_declaration() || k == Kind::AccessorDeclaration) => {
                break;
            }
            _ => return,
        }
        current = parent;
    }
    if node.parent_kind() == Kind::Block {
        ctx.report_fix("RedundantJumpStatement", node, "Control leaves here anyway", Safety::Safe, vec![delete(whole_lines(node))]);
    }
}

fn not_awaited<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(call) = node.expr().filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let ty = ctx.model.ty(call);
    if !matches!(ty.special(), Special::Task | Special::TaskT | Special::ValueTask | Special::ValueTaskT) {
        return;
    }
    let function = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::GlobalStatement));
    let in_async = function.is_some_and(|f| f.has_modifier("async") || f.is(Kind::GlobalStatement));
    let callee_async = ctx.model.call(call).is_some_and(|m| m.flags.has(cslint_lint::semantic::symbol::Flags::ASYNC));
    if in_async || callee_async {
        let edits = if in_async { vec![cslint_lint::insert(call.start(), "await ")] } else { vec![] };
        ctx.report_fix("CS4014", call, "The task is neither awaited nor stored, so failures go unnoticed", Safety::Suggestion, edits);
    }
}

/// Sets the members in statements after the declaration.
fn assigned_after<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, object: Node<'a>, init: Node<'a>) -> Vec<Edit> {
    let name = object.parent().filter(|d| d.is(Kind::VariableDeclarator)).and_then(Node::name);
    let (Some(name), true) = (name, node.is(Kind::LocalDeclarationStatement) && node.parent_kind() == Kind::Block) else { return vec![] };
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
    let mut after = String::new();
    for set in init.named() {
        let (Some(member), Some(value)) = (set.left().filter(|l| l.is(Kind::Identifier)), set.right()) else { return vec![] };
        // `init` members can only be set here.
        let settable = ctx.model.member(member).is_some_and(|m| m.is_field() || m.setter.as_ref().is_some_and(|s| !s.init));
        if !settable || value.is(Kind::InitializerExpression) || ctx.model.member(member).is_some_and(|m| m.flags.has(Flags::REQUIRED)) {
            return vec![];
        }
        after.push_str(&format!("{nl}{indent}{}.{} = {};", name.text(), member.text(), value.text()));
    }
    let start = init.prev_leaf().map_or(init.start(), Node::end);
    let arguments = if object.find(Kind::ArgumentList).is_some() { "" } else { "()" };
    vec![Edit { range: start..init.end(), text: arguments.to_string() }, insert(node.end(), after)]
}

fn using_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has(Kind::KwUsing) || node.has(Kind::KwAwait) {
        return;
    }
    let object = node.find(Kind::VariableDeclaration).and_then(|d| d.find(Kind::VariableDeclarator)).and_then(|d| d.child(Field::Value));
    let Some(object) = object.filter(|v| v.is(Kind::ObjectCreationExpression)) else { return };
    let Some(init) = object.find(Kind::InitializerExpression) else { return };
    if init.named().any(|n| n.is(Kind::AssignmentExpression)) {
        let edits = assigned_after(ctx, node, object, init);
        ctx.report_fix(
            "UsingStatementResourceInitialization",
            node.find(Kind::KwUsing).unwrap_or(node),
            "If the initializer throws, the resource is created but not yet covered by `using`",
            Safety::Safe,
            edits,
        );
    }
}

fn empty_region<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let file = node.file();
    let regions: Vec<_> = file.directives.iter().filter(|d| d.active).collect();
    for pair in regions.windows(2) {
        let [open, close] = pair else { continue };
        if open.kind == DirectiveKind::Region && close.kind == DirectiveKind::Endregion && file.slice(open.end..close.start).trim().is_empty() {
            let range = file.line_range(file.line_col(open.start).0).start..file.line_range(file.line_col(close.start).0).end;
            ctx.report_directive_fix("EmptyRegion", open.start..open.end, "The region is empty", vec![delete(range)]);
        }
    }
}
