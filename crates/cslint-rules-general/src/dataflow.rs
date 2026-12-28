//! Rules that follow the values of local variables.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, flow, insert, replace};
use cslint_rules_base::statements::whole_lines;
use rustc_hash::FxHashMap;

pub const CHECKS: &[Check] = &[
    Check { ids: &["RedundantAssignment", "TooWideLocalVariableScope"], kinds: &[Kind::CompilationUnit], run: dead_values },
    Check { ids: &["TailRecursiveCall"], kinds: &[Kind::InvocationExpression], run: tail_call },
];

/// Evaluating the expression changes nothing and cannot fail.
fn is_pure(ctx: &Ctx, node: Node) -> bool {
    let node = node.unparen();
    node.kind().is_literal()
        || node.is(Kind::DefaultExpression)
        || ctx.model.constant(node).is_some()
        || matches!(ctx.model.sym(node), Sym::Local(_)) && node.is(Kind::Identifier)
}

fn dead_values(ctx: &mut Ctx, _: Node) {
    let live = flow::liveness(ctx.model);
    let mut uses: FxHashMap<LocalRef, Vec<Node>> = FxHashMap::default();
    for (n, i) in ctx.model.nodes() {
        if let Sym::Local(l) = i.sym {
            if n.is(Kind::Identifier) && live.tracked.contains(&l) {
                uses.entry(l).or_default().push(n);
            }
        }
    }
    let read = |uses: &[Node]| {
        uses.iter().any(|u| {
            let whole = u.outer_paren();
            let written = whole.parent().is_some_and(|p| {
                p.is(Kind::AssignmentExpression) && whole.field() == Field::Left && p.op() == "=" || p.is(Kind::Argument) && p.has_modifier("out")
            });
            !written
        })
    };
    for write in &live.dead {
        if write.is(Kind::VariableDeclarator) {
            let (Some(local), Some(name), Some(value)) = (ctx.model.declared(*write), write.name(), write.child(Field::Value)) else { continue };
            // A variable nobody reads is a different finding.
            if !uses.get(&local).is_some_and(|u| read(u)) {
                continue;
            }
            let eq = write.find(Kind::Eq).map_or(value.start(), Node::start);
            // Without a value the type must be spelled out. Restating it also keeps this edit from being
            // combined with one that turns the type into `var`.
            let ty = write.parent().and_then(Node::ty);
            let spelled = ty.and_then(|t| if t.text() == "var" { local.ty.special().keyword() } else { Some(t.text()) });
            let edits = match (ty, spelled) {
                (Some(t), Some(s)) if is_pure(ctx, value) => vec![replace(t, s), delete(name.end()..value.end())],
                _ => vec![],
            };
            // Restating a default is noise; computing something for nothing is worth pointing at the variable.
            let at = if is_pure(ctx, value) && !value.is(Kind::Identifier) { eq..value.end() } else { name.range() };
            ctx.report_fix("RedundantAssignment", at, format!("Nothing reads this initial value of `{}`", local.name), Safety::Safe, edits);
        } else if write.is(Kind::AssignmentExpression) && write.op() == "=" {
            let (Some(left), Some(value), Some(op)) = (write.left(), write.right(), write.operator()) else { continue };
            let statement = write.parent().filter(|p| p.is(Kind::ExpressionStatement) && p.parent_kind() == Kind::Block);
            let edits = match statement {
                Some(s) if is_pure(ctx, value) => vec![delete(whole_lines(s))],
                _ => vec![],
            };
            ctx.report_fix(
                "RedundantAssignment",
                left.start()..op.end(),
                format!("Nothing reads the value assigned to `{}`", left.text()),
                Safety::Safe,
                edits,
            );
        }
    }
    for local in &live.dead_parameters {
        let overwritten = uses.get(local).is_some_and(|u| u.iter().any(|n| access_of(*n) == Access::Write));
        if let Some(name) = local.decl.name().filter(|_| overwritten) {
            ctx.report("RedundantAssignment", name, format!("The argument for `{}` is overwritten before anything reads it", local.name));
        }
    }
    for (local, uses) in &uses {
        if local.kind == LocalKind::Local && local.decl.is(Kind::VariableDeclarator) {
            wide_scope(ctx, local, uses, live.dead.contains(&local.decl));
        }
    }
}

/// The variable never carries a value into the block that holds all its uses.
fn wide_scope(ctx: &mut Ctx, local: LocalRef, uses: &[Node], dead_initializer: bool) {
    let declarator = local.decl;
    let value = declarator.child(Field::Value);
    let Some(statement) = declarator.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement)) else { return };
    let (Some(home), Some(name)) = (statement.parent(), declarator.name()) else { return };
    if value.is_some_and(|v| !dead_initializer || !is_pure(ctx, v)) {
        return;
    }
    let mut uses = uses.to_vec();
    uses.sort_by_key(|n| n.start());
    let [first, ..] = uses[..] else { return };
    let Some(inner) = first.ancestors().filter(|a| a.is(Kind::Block)).find(|b| uses.iter().all(|u| b.contains(*u))) else { return };
    if inner == home || !home.contains(inner) {
        return;
    }
    // Only a first use of the form `x = value;` can absorb the declaration.
    let absorb = first.parent().filter(|a| a.is(Kind::AssignmentExpression) && a.op() == "=" && first.field() == Field::Left).and_then(Node::parent);
    let single = statement.descendants().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1;
    let ty = declarator.parent().and_then(Node::ty);
    let edits = match (absorb, ty) {
        (Some(s), Some(t)) if single && s.is(Kind::ExpressionStatement) && s.parent() == Some(inner) && t.text() != "var" => {
            vec![delete(whole_lines(statement)), replace(first, format!("{} {}", t.text(), local.name))]
        }
        _ => vec![],
    };
    ctx.report_fix("TooWideLocalVariableScope", name, format!("`{}` is only needed in a nested block", local.name), Safety::Safe, edits);
}

fn tail_call(ctx: &mut Ctx, node: Node) {
    let Some(statement) = node.parent() else { return };
    let Some(owner) = node.ancestors().find(|a| a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement]) || a.kind().is_function_boundary()) else {
        return;
    };
    let Some(callee) = ctx.model.call(node).filter(|m| m.decl == Some(owner) && !m.is_overridable()) else { return };
    let own_receiver = node.expr().is_some_and(|e| e.is_any(&[Kind::Identifier, Kind::GenericName]) || e.expr().is_some_and(|r| r.is(Kind::This)));
    if !own_receiver || owner.has_modifier("async") {
        return;
    }
    let tail = match statement.kind() {
        Kind::ReturnStatement => {
            !statement.ancestors().take_while(|a| *a != owner).any(|a| a.is_any(&[Kind::TryStatement, Kind::UsingStatement, Kind::LockStatement]))
        }
        Kind::ExpressionStatement if callee.ty.is_void() => ends_function(statement, owner),
        _ => false,
    };
    let name = node.expr().and_then(|e| e.name().or(Some(e)));
    if let Some(n) = name.filter(|_| tail) {
        let message = format!("This recursive call to `{}` comes last and can become a loop", callee.name);
        let edits = (|| {
            if !owner.is(Kind::MethodDeclaration) && !owner.is(Kind::LocalFunctionStatement) {
                return None;
            }
            let body = owner.body().filter(|b| b.is(Kind::Block))?;
            let params: Vec<Node> = owner.params().collect();
            if params.is_empty() || params.iter().any(|p| p.modifiers().next().is_some() || p.name().is_none()) {
                return None;
            }
            let args: Vec<Node> = node.args().collect();
            if args.len() != params.len() || args.iter().any(|a| a.name().is_some()) {
                return None;
            }
            let exprs: Vec<Node> = args.iter().filter_map(|a| a.expr()).collect();
            if exprs.len() != params.len() {
                return None;
            }
            let same_call = |c: Node| ctx.model.call(c) == Some(callee);
            if owner.walk_same_function().filter(|c| c.is(Kind::InvocationExpression) && *c != node && same_call(*c)).next().is_some() {
                return None;
            }
            let names: Vec<String> = params.iter().filter_map(|p| p.name()).map(|n| n.text().to_string()).collect();
            let values: Vec<String> = exprs.iter().map(|e| e.text().to_string()).collect();
            let assignment =
                if names.len() == 1 { format!("{} = {};", names[0], values[0]) } else { format!("({}) = ({});", names.join(", "), values.join(", ")) };
            let replacement = format!("{{ {assignment} continue; }}");
            let close = body.last_leaf();
            if close.text() != "}" {
                return None;
            }
            Some(vec![insert(body.start() + 1, " while (true) {"), insert(close.start(), "} "), replace(statement, replacement)])
        })()
        .unwrap_or_default();
        ctx.report_fix("TailRecursiveCall", n, message, Safety::Suggestion, edits);
    }
}

/// Nothing runs between the statement and the end of the function.
fn ends_function(statement: Node, owner: Node) -> bool {
    let mut at = statement;
    while let Some(parent) = at.parent() {
        match parent.kind() {
            Kind::Block => match at.next_named() {
                None => {}
                Some(n) => return n.is(Kind::ReturnStatement) && n.expr().is_none(),
            },
            Kind::IfStatement | Kind::ElseClause => {}
            _ => return parent == owner,
        }
        at = parent;
    }
    false
}
