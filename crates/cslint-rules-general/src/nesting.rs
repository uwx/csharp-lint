//! Rules about reducing nesting.
use cslint_lint::semantic::symbol::Special;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[Check { ids: &["InvertIf"], kinds: &[Kind::IfStatement], run: invert_if }];

/// What leaves the surrounding function or loop when nothing follows `statement`.
fn exit_after<'a>(statement: Node<'a>) -> Option<&'static str> {
    let mut at = statement;
    loop {
        let parent = at.parent()?;
        match parent.kind() {
            Kind::Block if at.next_named().is_some() => return None,
            Kind::Block | Kind::IfStatement | Kind::ElseClause => at = parent,
            Kind::ForStatement | Kind::ForeachStatement | Kind::WhileStatement | Kind::DoStatement => return Some("continue;"),
            Kind::MethodDeclaration
            | Kind::ConstructorDeclaration
            | Kind::AccessorDeclaration
            | Kind::LocalFunctionStatement
            | Kind::LambdaExpression
            | Kind::AnonymousMethodExpression
            | Kind::DestructorDeclaration => {
                let iterator = parent.body().is_some_and(|b| b.walk_same_function().any(|n| n.is(Kind::YieldStatement)));
                return Some(if iterator { "yield break;" } else { "return;" });
            }
            _ => return None,
        }
    }
}

fn invert_if<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(then), Some(condition), Some(block)) = (node.child(Field::Consequence), node.condition(), node.parent().filter(|p| p.is(Kind::Block))) else {
        return;
    };
    if node.child(Field::Alternative).is_some() {
        return;
    }
    let statements: Vec<Node<'a>> = if then.is(Kind::Block) { then.named().collect() } else { vec![then] };
    // A guard with one simple statement is as flat as it gets.
    let compound = |n: Node<'a>| {
        n.kind().is_loop()
            || n.is_any(&[
                Kind::IfStatement,
                Kind::SwitchStatement,
                Kind::TryStatement,
                Kind::UsingStatement,
                Kind::LockStatement,
                Kind::FixedStatement,
                Kind::Block,
            ])
    };
    if statements.is_empty() || statements.len() == 1 && !compound(statements[0]) {
        return;
    }
    let follower = node.next_named();
    let exit = match follower {
        None => exit_after(node).map(str::to_string),
        Some(n) if n.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement]) && n.next_named().is_none() => Some(n.text().to_string()),
        Some(_) => None,
    };
    let Some(exit) = exit else { return };
    let keyword = node.find(Kind::KwIf).unwrap_or(node);
    let edits = flatten(ctx, node, block, then, condition, &statements, follower, &exit).unwrap_or_default();
    ctx.report_fix("InvertIf", keyword, "Invert the condition and leave early to reduce nesting", Safety::Suggestion, edits);
}

#[allow(clippy::too_many_arguments)]
fn flatten<'a>(
    ctx: &Ctx<'a, '_>,
    node: Node<'a>,
    block: Node<'a>,
    then: Node<'a>,
    condition: Node<'a>,
    statements: &[Node<'a>],
    follower: Option<Node<'a>>,
    exit: &str,
) -> Option<Vec<Edit>> {
    let direct = block.parent().is_some_and(|p| !p.is_any(&[Kind::IfStatement, Kind::ElseClause]));
    let (open, close) = (then.find(Kind::LBrace)?, then.find(Kind::RBrace)?);
    let file = ctx.file;
    // Moving lines requires braces on lines of their own and no text whose content depends on indentation.
    let own_line = |n: Node<'a>| file.slice(file.line_range(n.line())).trim() == n.text();
    let multiline = then.walk().any(|n| (n.kind().is_string_literal() || n.is(Kind::InterpolatedStringExpression)) && !n.is_single_line());
    if !direct || !own_line(open) || !own_line(close) || multiline || !condition.is_single_line() {
        return None;
    }
    // A directive between the branches belongs to a different build.
    let end = follower.map_or(node.end(), Node::end);
    let (first, _) = file.line_col(node.start());
    let (last, _) = file.line_col(end);
    let lines = file.line_range(first).start..file.line_range(last).end;
    if file.slice(lines).lines().any(|l| l.trim_start().starts_with('#')) {
        return None;
    }
    // Names declared inside move into the surrounding block and must not clash there.
    let clash = ctx.model.locals().filter(|l| node.contains(l.decl)).any(|l| ctx.model.locals().any(|o| o != l && o.name == l.name && block.contains(o.decl)));
    if clash {
        return None;
    }
    let indent = file.indent_at(node.start());
    let mut edits = vec![Edit { range: condition.range(), text: negate(ctx, condition) }];
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    edits.push(Edit { range: file.line_range(open.line()), text: format!("{indent}{step}{exit}{nl}{nl}", nl = file.newline()) });
    for line in open.line() + 1..close.line() {
        let range = file.line_range(line);
        if file.slice(range.clone()).starts_with(step) {
            edits.push(delete(range.start..range.start + step.len() as u32));
        }
    }
    edits.push(delete(file.line_range(close.line())));
    // The jump that followed is unreachable when the body already leaves.
    if let Some(f) = follower.filter(|_| statements.last().is_some_and(|s| cslint_rules_style::structure::never_completes(*s))) {
        edits.push(delete(whole_lines(f)));
    }
    Some(edits)
}

/// The opposite of a condition, as source text.
pub fn negate<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>) -> String {
    let c = condition.unparen();
    let swapped = |op: &str| {
        let (l, r) = (c.left()?, c.right()?);
        Some(format!("{} {op} {}", l.text(), r.text()))
    };
    let simple = match c.kind() {
        Kind::PrefixUnaryExpression if c.op() == "!" => c.expr().map(|e| e.unparen().text().to_string()),
        Kind::BinaryExpression => match c.op() {
            // User-defined operators need not come in exact opposites.
            _ if ctx.model.member(c).is_some_and(|m| m.is_source()) => None,
            "==" => swapped("!="),
            "!=" => swapped("=="),
            op @ ("<" | ">" | "<=" | ">=") => {
                // Every comparison with NaN is false, and lifted comparisons with null are too.
                let ordered = [c.left(), c.right()].into_iter().flatten().all(|e| {
                    let t = ctx.model.ty(e);
                    t.is_numeric() && !matches!(t.special(), Special::Single | Special::Double) && t.nullable_underlying().is_none()
                });
                let opposite = match op {
                    "<" => ">=",
                    ">" => "<=",
                    "<=" => ">",
                    _ => "<",
                };
                if ordered { swapped(opposite) } else { None }
            }
            _ => None,
        },
        Kind::IsPatternExpression => match c.child(Field::Pattern) {
            Some(p) if p.is(Kind::ConstantPattern) => c.expr().map(|e| format!("{} is not {}", e.text(), p.text())),
            Some(p) if p.is(Kind::NegatedPattern) && p.first_named().is_some_and(|i| i.is(Kind::ConstantPattern)) => {
                c.expr().zip(p.first_named()).map(|(e, i)| format!("{} is {}", e.text(), i.text()))
            }
            _ => None,
        },
        Kind::InvocationExpression | Kind::MemberAccessExpression | Kind::Identifier | Kind::ElementAccessExpression => Some(format!("!{}", c.text())),
        Kind::BooleanLiteral => Some(if c.text() == "true" { "false" } else { "true" }.into()),
        _ => None,
    };
    simple.unwrap_or_else(|| format!("!({})", c.text()))
}
