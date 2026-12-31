//! Parentheses, qualifiers, namespaces and branch structure.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::Const;
use cslint_lint::semantic::symbol::Special;
use cslint_lint::semantic::world::{Named, UsingTarget};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["ArrangeRedundantParentheses", "IDE0047"], kinds: &[Kind::ParenthesizedExpression], run: parentheses },
    Check {
        ids: &["RedundantNameQualifier", "RedundantBaseQualifier", "UseSymbolAlias"],
        kinds: &[Kind::QualifiedName, Kind::MemberAccessExpression, Kind::AliasQualifiedName],
        run: name_qualifier,
    },
    Check { ids: &["CheckNamespace", "IDE0130"], kinds: &[Kind::CompilationUnit], run: check_namespace },
    Check { ids: &["RedundantIfElseBlock"], kinds: &[Kind::ElseClause], run: redundant_else },
    Check { ids: &["ConvertIfStatementToReturnStatement"], kinds: &[Kind::IfStatement], run: if_to_return },
    Check { ids: &["ConvertToConstant.Local"], kinds: &[Kind::VariableDeclarator], run: local_constant },
    Check { ids: &["PossibleUnintendedReferenceComparison"], kinds: &[Kind::BinaryExpression], run: reference_comparison },
    Check { ids: &["RedundantToStringCallForValueType", "RedundantToStringCall"], kinds: &[Kind::InvocationExpression], run: to_string },
];

/// Binding strength of an expression; higher binds tighter.
pub fn strength<'a>(node: Node<'a>) -> u8 {
    match node.kind() {
        Kind::AssignmentExpression
        | Kind::LambdaExpression
        | Kind::AnonymousMethodExpression
        | Kind::ThrowExpression
        | Kind::RefExpression
        | Kind::QueryExpression => 1,
        Kind::ConditionalExpression => 2,
        Kind::BinaryExpression => match node.op() {
            "??" => 3,
            "||" => 4,
            "&&" => 5,
            "|" => 6,
            "^" => 7,
            "&" => 8,
            "==" | "!=" => 9,
            "<" | ">" | "<=" | ">=" => 10,
            "<<" | ">>" | ">>>" => 11,
            "+" | "-" => 12,
            _ => 13,
        },
        Kind::IsExpression | Kind::IsPatternExpression | Kind::AsExpression => 10,
        Kind::SwitchExpression | Kind::WithExpression | Kind::RangeExpression => 14,
        Kind::PrefixUnaryExpression | Kind::CastExpression | Kind::AwaitExpression => 15,
        _ => 16,
    }
}

fn parentheses<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(inner), Some(parent), Some(open), Some(close)) = (node.expr(), node.parent(), node.find(Kind::LParen), node.find(Kind::RParen)) else { return };
    let redundant = match parent.kind() {
        Kind::ParenthesizedExpression
        | Kind::Argument
        | Kind::ReturnStatement
        | Kind::VariableDeclarator
        | Kind::ArrowExpressionClause
        | Kind::PropertyDeclaration
        | Kind::EnumMemberDeclaration => true,
        // Already delimited by the statement's own parentheses.
        Kind::IfStatement | Kind::WhileStatement | Kind::DoStatement | Kind::SwitchStatement | Kind::ForStatement => true,
        Kind::AssignmentExpression => node.field() == Field::Right,
        Kind::LambdaExpression => !inner.is(Kind::AssignmentExpression),
        // Operands that need no precedence knowledge at all.
        Kind::BinaryExpression
        | Kind::ConditionalExpression
        | Kind::MemberAccessExpression
        | Kind::ElementAccessExpression
        | Kind::PrefixUnaryExpression
        | Kind::IsPatternExpression
        | Kind::AsExpression => {
            if strength(inner) < 16 {
                let (outer, own) = (strength(parent), strength(inner));
                // Arithmetic and comparisons have well-known precedence. Shifts, bitwise operators and
                // `&&` under `||` keep their clarifying parentheses.
                let familiar = |s: u8| matches!(s, 9 | 10 | 12 | 13);
                // Unary forms and type tests bind visibly tighter than the operators around them.
                let single = inner.is_any(&[Kind::AwaitExpression, Kind::IsExpression, Kind::IsPatternExpression, Kind::AsExpression]);
                let branch = parent.is(Kind::ConditionalExpression) && node.field() != Field::Condition;
                branch && own >= 12 && !inner.is(Kind::ConditionalExpression)
                    || parent.is(Kind::BinaryExpression) && own > outer && (single || inner.is(Kind::BinaryExpression) && own == 11 && outer == 10)
                    || parent.is(Kind::BinaryExpression)
                        && inner.is(Kind::BinaryExpression)
                        && familiar(own)
                        && (familiar(outer) || matches!(outer, 4 | 5))
                        && (own > outer || own == outer && node.field() == Field::Left)
                    || parent.is(Kind::ConditionalExpression) && node.field() == Field::Condition && strength(inner) > 3
            } else {
                true
            }
        }
        _ => false,
    };
    // `(a < b, c > d)`-like ambiguities and interpolation holes need the parentheses.
    let ambiguous = parent.is(Kind::Argument) && inner.op() == "<" || node.ancestor(Kind::Interpolation).is_some() && inner.is(Kind::ConditionalExpression);
    if redundant && !ambiguous && !inner.is(Kind::Error) {
        // Keep keywords and operands apart: `return(x)`.
        let glued = open.prev_leaf().is_some_and(|p| p.end() == open.start() && p.text().ends_with(|c: char| c.is_alphanumeric()));
        let first = if glued && !parent.is_any(&[Kind::IfStatement, Kind::WhileStatement]) { replace(open, " ") } else { delete(open.start()..inner.start()) };
        // The SDK keeps parentheses that show the order of operators with different precedence.
        let operator = |n: Node<'a>| super::codestyle::precedence(n).map(|(p, _)| p);
        let clarifying = operator(inner).is_some_and(|own| parent.is(Kind::ConditionalExpression) || operator(parent).is_some_and(|outer| outer != own));
        for id in ["ArrangeRedundantParentheses", "IDE0047"].into_iter().take(if clarifying { 1 } else { 2 }) {
            ctx.report_fix(id, open, "These parentheses do not change the meaning", Safety::Safe, vec![first.clone(), delete(inner.end()..close.end())]);
        }
    }
}

fn use_symbol_alias<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) -> bool {
    if node.ancestor(Kind::UsingDirective).is_some() {
        return false;
    }
    let sym = ctx.model.sym(node);
    let ty = if matches!(sym, Sym::Type(_)) { Some(ctx.model.ty(node)) } else { None };
    let mut scope = Some(ctx.project.scope_at(node));
    while let Some(i) = scope {
        let Some(s) = ctx.project.scopes_of(node.file()).get(i) else { break };
        for u in s.usings.get().into_iter().flatten() {
            let Some(alias) = u.alias else { continue };
            if node.text() == alias || node.text().len() <= alias.len() {
                continue;
            }
            let same = match (&sym, &u.target, ty) {
                (Sym::Namespace(n), UsingTarget::Namespace(target), _) => n == target,
                (Sym::Type(_), UsingTarget::Type(target), Some(t)) => t.is_known() && t.same(*target),
                _ => false,
            };
            if same {
                ctx.report_fix("UseSymbolAlias", node, format!("The alias `{alias}` already names this symbol"), Safety::Safe, vec![replace(node, alias)]);
                return true;
            }
        }
        scope = s.parent;
    }
    false
}

fn name_qualifier<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if use_symbol_alias(ctx, node) {
        return;
    }
    if node.is(Kind::MemberAccessExpression) && node.expr().is_some_and(|e| e.is(Kind::Base)) {
        redundant_base(ctx, node, name);
        return;
    }
    if node.is(Kind::AliasQualifiedName) {
        // `global::System.Text` where `System` means the same.
        let root = cslint_lint::semantic::world::name_and_arity(name).0;
        let env = ctx.project.env(node, ctx.model.enclosing_type(node));
        let same = matches!(env.simple(node.file(), root, 0), Some(Named::Namespace(n)) if n == root);
        let hidden =
            ctx.model.locals().any(|l| l.name == root) || ctx.model.enclosing_type(node).is_some_and(|t| !ctx.project.lookup(t.self_ty(), root).is_empty());
        if node.text().starts_with("global") && same && !hidden && node.ancestor(Kind::UsingDirective).is_none() {
            let range = node.start()..name.start();
            // For another framework, a namespace of the project may hide the root one.
            let edits = if cslint_rules_base::edits::one_target(ctx) { vec![delete(range.clone())] } else { vec![] };
            ctx.report_fix("RedundantNameQualifier", range, "The name resolves without this qualifier", Safety::Safe, edits);
        }
        return;
    }
    let Some(qualifier) = node.child(Field::Qualifier).or_else(|| node.expr()) else { return };
    let info = ctx.model.sym(node);
    if qualifier.text() == "object" && ctx.model.member(node).is_some_and(|m| m.is_static() && m.container.self_ty().is(Special::Object)) {
        // An own member with this name would be called instead.
        let hidden = ctx.model.locals().any(|l| l.name == name.text())
            || ctx
                .model
                .enclosing_type(node)
                .is_none_or(|t| ctx.project.lookup(t.self_ty(), name.text()).iter().any(|f| !f.member.container.self_ty().is(Special::Object)));
        let range = node.start()..name.start();
        if !hidden {
            ctx.report_fix("RedundantNameQualifier", range.clone(), "Every type inherits this member", Safety::Safe, vec![delete(range)]);
        }
        return;
    }
    let Sym::Type(target) = info else { return };
    if !matches!(ctx.model.sym(qualifier), Sym::Type(_) | Sym::Namespace(_)) || node.ancestor(Kind::UsingDirective).is_some() {
        return;
    }
    let arity = target.arity;
    // The bare name means the nested type of the current instance: `Outer<>.Inner` and `Outer<int>.Inner` differ from it.
    let own = target.self_ty().args();
    let outer = own.len().saturating_sub(arity);
    if outer > 0 {
        // `<>` binds to the type's own parameters, so only the syntax tells it apart.
        let unbound = qualifier.walk().any(|n| n.is(Kind::TypeArgumentList) && n.named().next().is_none());
        if unbound || !ctx.model.ty(node).args().get(..outer).is_some_and(|args| args.iter().zip(own).all(|(a, b)| a.same(*b))) {
            return;
        }
    }
    let env = ctx.project.env(node, ctx.model.enclosing_type(node));
    // Locals, members and other types of that name take precedence over the type.
    let text = cslint_lint::semantic::world::name_and_arity(name).0;
    let hidden =
        ctx.model.locals().any(|l| l.name == text) || ctx.model.enclosing_type(node).is_some_and(|t| !ctx.project.lookup(t.self_ty(), text).is_empty());
    if !hidden && !env.is_ambiguous(node.file(), text, arity) && matches!(env.simple(node.file(), text, arity), Some(Named::Type(t)) if t == target) {
        let mut edits = ctx.pin_imports(target.self_ty());
        edits.push(delete(node.start()..name.start()));
        if !cslint_rules_base::edits::same_everywhere(ctx) {
            edits.clear();
        }
        ctx.report_fix("RedundantNameQualifier", node.start()..name.start(), "The name resolves without this qualifier", Safety::Safe, edits);
    }
}

fn redundant_base<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, name: Node<'a>) {
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    // Declaring the member here makes `base.` meaningful: it names the inherited one.
    if !t.members().named(name.text()).is_empty() {
        return;
    }
    let owner = node.ancestors().find(|a| a.kind().is_member_declaration() || a.kind().is_function_boundary());
    let shadowed = ctx.model.locals().any(|l| l.name == name.text() && l.function() == owner && l.decl.start() < node.start());
    if shadowed || node.ancestors().any(|a| a.is(Kind::UsingDirective)) {
        return;
    }
    let range = node.start()..name.start();
    ctx.report_fix("RedundantBaseQualifier", range.clone(), "The member resolves without `base.`", Safety::Suggestion, vec![delete(range)]);
}

fn check_namespace<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let info = &ctx.project.info;
    let Ok(relative) = ctx.file.path.strip_prefix(&info.dir) else { return };
    if info.path.is_none() {
        return;
    }
    let mut expected = info.root_namespace.clone();
    let mut folder = String::new();
    for part in relative.parent().into_iter().flat_map(|p| p.components()) {
        let clean: String = part.as_os_str().to_string_lossy().replace([' ', '-'], "_");
        if !folder.is_empty() {
            folder.push('\\');
        }
        folder.push_str(&part.as_os_str().to_string_lossy().to_lowercase());
        if info.settings.skipped_folders.contains(&folder) {
            continue;
        }
        if !expected.is_empty() {
            expected.push('.');
        }
        expected.push_str(&clean);
    }
    let message = format!("The file location suggests the namespace `{expected}`");
    let valid = !expected.is_empty()
        && expected.split('.').all(|p| p.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && p.chars().all(|c| c.is_alphanumeric() || c == '_'));
    let mut namespaces: Vec<(String, Node<'a>)> = Vec::new();
    for n in node.named().filter(|n| n.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration])) {
        let Some(name) = n.name() else { continue };
        namespaces.push((name.leaves().map(Node::text).collect(), name));
    }
    // A name other files import or declare belongs to more than this file, and one the file
    // itself mentions outside its declaration is used by its own code.
    let used_elsewhere = |text: &str| {
        ctx.project.files.iter().any(|f| f.path != ctx.file.path && f.text.contains(text))
            || ctx.file.text.matches(text).count() > namespaces.iter().filter(|(a, _)| a == text).count()
    };
    // Moving a file out of a namespace hides the types of other files in it and its parents.
    let breaks_types = |actual: &str| {
        ctx.model.nodes().any(|(n, i)| match i.sym {
            Sym::Type(t) => {
                let related = t.namespace == actual || actual.starts_with(&format!("{}.", t.namespace));
                let local = t.decls.get().is_some_and(|d| d.iter().any(|d| n.file().root().contains(*d)));
                related && !local
            }
            _ => false,
        })
    };
    let single = namespaces.iter().all(|(a, _)| a.eq_ignore_ascii_case(&namespaces[0].0));
    for (actual, name) in &namespaces {
        if !actual.eq_ignore_ascii_case(&expected) {
            let edits = if valid && single && !used_elsewhere(actual) && !breaks_types(actual) { vec![replace(*name, expected.as_str())] } else { vec![] };
            ctx.report_fix("IDE0130", *name, message.clone(), Safety::Suggestion, edits);
        }
    }
    let types = [
        Kind::ClassDeclaration,
        Kind::StructDeclaration,
        Kind::InterfaceDeclaration,
        Kind::EnumDeclaration,
        Kind::RecordDeclaration,
        Kind::DelegateDeclaration,
    ];
    // `partial class Program` next to top-level statements has to stay global.
    let program = node.named().any(|n| n.kind().is_statement() || n.is(Kind::GlobalStatement));
    let top_type = node.named().find(|n| n.is_any(&types) && !program);
    let has_namespace = !namespaces.is_empty();
    let first = namespaces.first().map_or(String::new(), |(a, _)| a.clone());
    if !has_namespace && top_type.is_none() {
        return;
    }
    let nl = ctx.file.newline();
    let trimmed = ctx.file.text.trim_end();
    let report = |ctx: &mut Ctx<'a, '_>, name: Node<'a>, edits: Vec<Edit>| {
        ctx.report_fix("CheckNamespace", name, message.clone(), Safety::Suggestion, edits);
    };
    if has_namespace {
        // A file that also has global types has no single namespace to correct.
        if first.eq_ignore_ascii_case(&expected) || !single || top_type.is_some() {
            return;
        }
        if !valid || used_elsewhere(&first) || breaks_types(&first) {
            for (_, name) in &namespaces {
                report(ctx, *name, vec![]);
            }
        } else {
            for (_, name) in &namespaces {
                report(ctx, *name, vec![replace(*name, expected.as_str())]);
            }
        }
    } else if let Some(ty) = top_type {
        let Some(name) = ty.name().filter(|_| !expected.is_empty()) else { return };
        let type_names: Vec<&str> = node.named().filter_map(Node::name).map(Node::text).collect();
        let referenced = ctx.project.files.iter().any(|f| f.path != ctx.file.path && type_names.iter().any(|t| f.text.contains(t)));
        let start = ctx.file.line_range(ty.line()).start;
        // A comment above the type would stay outside.
        let commented = ctx.file.has_trivia(ty.first_leaf().prev_leaf().map_or(0, Node::end)..ty.start());
        let edits = if valid && !referenced && !commented {
            vec![insert(start, format!("namespace {expected}{nl}{{{nl}")), insert(trimmed.len() as u32, format!("{nl}}}"))]
        } else {
            vec![]
        };
        report(ctx, name, edits);
    }
}

/// Control never reaches the end of the statement.
pub fn never_completes<'a>(node: Node<'a>) -> bool {
    match node.kind() {
        Kind::ReturnStatement | Kind::ThrowStatement | Kind::BreakStatement | Kind::ContinueStatement | Kind::GotoStatement => true,
        Kind::YieldStatement => node.has(Kind::KwBreak),
        Kind::Block => node.named().last().is_some_and(never_completes),
        Kind::IfStatement => {
            node.child(Field::Consequence).is_some_and(never_completes) && node.child(Field::Alternative).and_then(Node::body).is_some_and(never_completes)
        }
        _ => false,
    }
}

fn redundant_else<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(owner) = node.parent() else { return };
    let keyword = node.find(Kind::KwElse).unwrap_or(node);
    // An `else` without statements does nothing; a comment in it still deserves a manual look.
    if let Some(body) = node.body().filter(|b| b.is(Kind::Block) && b.named().next().is_none()) {
        let start = node.prev_leaf().map_or(node.start(), Node::end);
        let edits = if body.has_comments() { vec![] } else { vec![delete(start..node.end())] };
        ctx.report_fix("RedundantIfElseBlock", keyword, "This `else` does nothing", Safety::Safe, edits);
        return;
    }
    // Every branch before this `else` must leave.
    let mut current = owner;
    loop {
        if !current.child(Field::Consequence).is_some_and(never_completes) {
            return;
        }
        match current.parent().filter(|p| p.is(Kind::ElseClause)).and_then(Node::parent) {
            Some(outer) => current = outer,
            None => break,
        }
    }
    let Some(body) = node.body() else { return };
    if !current.parent().is_some_and(|p| p.is_any(&[Kind::Block, Kind::SwitchSection])) {
        return;
    }
    // Unwrapping a block moves its locals into the outer scope, so only declaration-free bodies are fixed.
    let declares = body.descendants().any(|n| ctx.model.declared(n).is_some());
    let edits =
        if body.is(Kind::Block) || declares || owner != current { vec![] } else { vec![Edit { range: keyword.start()..body.start(), text: String::new() }] };
    ctx.report_fix("RedundantIfElseBlock", keyword, "The branches above already leave, so `else` is not needed", Safety::Safe, edits);
}

fn single_return<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let inner = if node.is(Kind::Block) {
        let statements: Vec<Node<'a>> = node.named().collect();
        match statements[..] {
            [s] => s,
            _ => return None,
        }
    } else {
        node
    };
    inner.expr().filter(|_| inner.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement]))
}

fn if_to_return<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.parent_kind() == Kind::ElseClause {
        return;
    }
    let (Some(condition), Some(a)) = (node.condition(), node.child(Field::Consequence).and_then(single_return)) else { return };
    let (b, end) = match node.child(Field::Alternative) {
        Some(e) => match e.body().and_then(single_return) {
            Some(b) => (b, node.end()),
            None => return,
        },
        None => match node.next_named().filter(|n| n.is(Kind::ReturnStatement)) {
            Some(n) => match n.expr() {
                Some(b) => (b, n.end()),
                None => return,
            },
            None => return,
        },
    };
    // `throw` is only possible in the guard.
    let throws = a.parent_kind() == Kind::ThrowStatement;
    if b.parent_kind() == Kind::ThrowStatement || throws && node.child(Field::Alternative).is_some() {
        return;
    }
    let simple = |n: Node<'a>| {
        let from_end = |d: Node<'a>| d.is(Kind::PrefixUnaryExpression) && d.op() == "^";
        let range_index = n.is(Kind::ElementAccessExpression) && n.walk().any(|d| d.is(Kind::RangeExpression) || from_end(d));
        !n.is_any(&[
            Kind::ConditionalExpression,
            Kind::ThrowExpression,
            Kind::RefExpression,
            Kind::LambdaExpression,
            Kind::BinaryExpression,
            Kind::PrefixUnaryExpression,
            Kind::ParenthesizedExpression,
        ]) && (!n.is(Kind::ElementAccessExpression) || range_index)
            && n.is_single_line()
    };
    // `x is T y` reads better as a statement of its own, unlike `x is not T y` before the use of `y`.
    let names_value = condition
        .walk()
        .any(|n| n.is_any(&[Kind::DeclarationPattern, Kind::RecursivePattern]) && n.parent_kind() == Kind::IsPatternExpression && n.name().is_some());
    let bools = a.is(Kind::BooleanLiteral) && b.is(Kind::BooleanLiteral);
    if !simple(a)
        || !simple(b)
        || !condition.is_single_line() && !condition.is(Kind::InvocationExpression)
        || !throws && names_value
        || throws && b.descendants().any(|n| n.is(Kind::ThrowExpression))
    {
        return;
    }
    // A compound guard is easier to read as its own statement, and an assignment would take in the whole conditional.
    if !bools && (matches!(condition.op(), "||" | "&&") || condition.is(Kind::AssignmentExpression)) {
        return;
    }
    if node.child(Field::Alternative).is_none() && ctx.file.comments_in(node.end()..end).next().is_some() {
        return;
    }
    let keyword = node.find(Kind::KwIf).unwrap_or(node);
    // `[]` has no type of its own.
    let typed = |n: Node<'a>| !n.is(Kind::CollectionExpression) && ctx.model.ty(n).is_known();
    let text = if bools {
        if a.text() == b.text() || !ctx.model.ty(condition).is_bool() {
            return;
        }
        if a.text() == "true" { condition.text().to_string() } else { format!("!({})", condition.text()) }
    } else {
        // `c ? a : b` must still convert to the return type.
        if !throws && !typed(a) && !typed(b) {
            return;
        }
        // `x is T ? [] : y` could also start with the type `T?[]`.
        let ambiguous =
            condition.is(Kind::ConditionalExpression) || a.is(Kind::CollectionExpression) && condition.is_any(&[Kind::IsExpression, Kind::IsPatternExpression]);
        let test = if ambiguous { format!("({})", condition.text()) } else { condition.text().to_string() };
        format!("{test} ? {}{} : {}", if throws { "throw " } else { "" }, a.text(), b.text())
    };
    // `null` and `[]` take the type of the other value, which must be the one they had.
    let adapts = |n: Node<'a>, other: Node<'a>| {
        let ty = ctx.model.ty(other);
        !typed(n) && typed(other) && !ty.is_value_type() && !ty.is_type_param() && ctx.model.converted(n).same(ty)
    };
    let same = throws || typed(a) && typed(b) && ctx.model.ty(a).same(ctx.model.ty(b)) || adapts(a, b) || adapts(b, a);
    let edits = if bools || same { vec![Edit { range: node.start()..end, text: format!("return {text};") }] } else { vec![] };
    ctx.report_fix("ConvertIfStatementToReturnStatement", keyword, "Both paths return; one `return` is enough", Safety::Safe, edits);
}

/// The compiler would compute the surrounding expression from the constant and reject an overflow.
pub fn may_fold<'a>(ctx: &Ctx<'a, '_>, name: Node<'a>) -> bool {
    let whole = cslint_lint::usage::access_expression(name).outer_paren();
    let Some(parent) = whole.parent().filter(|_| ctx.model.ty(name).is_numeric()) else { return false };
    match parent.kind() {
        Kind::BinaryExpression if matches!(parent.op(), "+" | "-" | "*" | "/" | "%") => {
            let other = if parent.left() == Some(whole) { parent.right() } else { parent.left() };
            other.is_some_and(|o| {
                o.walk().filter(|n| n.is(Kind::Identifier)).all(|n| match ctx.model.sym(n) {
                    Sym::Local(l) => l.kind == LocalKind::Local || l.kind == LocalKind::Const,
                    Sym::Member(m) => m.is_field(),
                    _ => true,
                })
            })
        }
        Kind::PrefixUnaryExpression => parent.op() == "-",
        Kind::CastExpression => true,
        _ => false,
    }
}

fn local_constant<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(local) = ctx.model.declared(node).filter(|l| l.kind == LocalKind::Local) else { return };
    let Some(declaration) = node.parent().filter(|d| d.parent_kind() == Kind::LocalDeclarationStatement) else { return };
    let (Some(value), Some(name), Some(ty)) = (node.child(Field::Value), node.name(), declaration.ty()) else { return };
    let constant = ctx.model.constant(value).is_some_and(|c| *c != Const::Null);
    let primitive = local.ty.is_numeric() || local.ty.is_bool() || local.ty.is_string() || local.ty.is_enum();
    if !constant || !primitive || value.is(Kind::DefaultExpression) || declaration.find_all(Kind::VariableDeclarator).count() != 1 {
        return;
    }
    let mut read = false;
    let mut folds = false;
    for (n, i) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier)) {
        if i.sym == Sym::Local(local) {
            if cslint_lint::usage::access_of(n) != cslint_lint::usage::Access::Read {
                return;
            }
            read = true;
            folds |= may_fold(ctx, n);
        }
    }
    if read {
        // `const var` is not allowed.
        let keyword = if ty.is(Kind::ImplicitType) { format!("const {}", local.ty.bare(ctx.project.world).display()) } else { format!("const {}", ty.text()) };
        ctx.report_fix(
            "ConvertToConstant.Local",
            name,
            format!("`{}` never changes and can be a constant", local.name),
            Safety::Safe,
            if folds { vec![] } else { vec![replace(ty, keyword)] },
        );
    }
}

fn reference_comparison<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r), Some(op)) = (node.left(), node.right(), node.operator()) else { return };
    if !matches!(op.text(), "==" | "!=") || ctx.model.member(node).is_some() {
        return;
    }
    let (a, b) = (ctx.model.ty(l), ctx.model.ty(r));
    let class = |t: cslint_lint::semantic::ty::Ty<'a>| {
        t.def().is_some_and(|d| d.is_class() && !d.is_record() && d.special == cslint_lint::semantic::symbol::Special::None)
    };
    if !class(a) || !class(b) {
        return;
    }
    // Comparing references is suspicious only when the type defines its own equality.
    let overrides_equals = ctx.project.base_chain(a).filter_map(|t| t.def()).any(|d| {
        d.special != cslint_lint::semantic::symbol::Special::Object && d.members().named("Equals").iter().any(|m| m.is_override() && m.params.len() == 1)
    });
    if overrides_equals {
        ctx.report(
            "PossibleUnintendedReferenceComparison",
            op,
            format!("`{}` overrides `Equals`, but this compares references", a.bare(ctx.project.world).display()),
        );
    }
}

fn to_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name)) = (callee.expr(), callee.name()) else { return };
    if name.text() != "ToString" || node.args().next().is_some() || receiver.is(Kind::Base) || node.outer_paren() != node {
        return;
    }
    let concatenated = node.parent().is_some_and(|p| {
        // The other operand must already make this a string concatenation.
        p.is(Kind::BinaryExpression) && p.op() == "+" && {
            let other = if p.left() == Some(node) { p.right() } else { p.left() };
            other.is_some_and(|o| ctx.model.ty(o).is_string())
        }
    });
    let interpolated = node.parent().is_some_and(|p| p.is(Kind::Interpolation) && !p.has(Kind::InterpolationFormat) && !p.has(Kind::InterpolationAlignment));
    let ty = ctx.model.ty(receiver);
    // `builder.Append(x.ToString())` has an overload that takes the object itself.
    let appended = !ty.is_value_type()
        && node
            .parent()
            .filter(|p| p.is(Kind::Argument))
            .and_then(Node::parent)
            .and_then(Node::parent)
            .is_some_and(|call| call.args().count() == 1 && ctx.model.call(call).is_some_and(|m| m.is("System.Text", "StringBuilder", "Append")));
    if !(concatenated || interpolated || appended) || !ty.is_known() {
        return;
    }
    let dot = receiver.end();
    let id = if ty.is_value_type() { "RedundantToStringCallForValueType" } else { "RedundantToStringCall" };
    // Without the call a null receiver no longer throws.
    let safety = if ty.is_value_type() { Safety::Safe } else { Safety::Suggestion };
    ctx.report_fix(id, dot..node.end(), "The conversion to string happens anyway", safety, vec![delete(dot..node.end())]);
}
