//! The SDK's `IDE` code-style rules. Preferences come from `.editorconfig`, with the SDK's defaults.
//!
//! Some defaults contradict ReSharper's, such as explicit types against `var`. Their fixes are only
//! offered when the option is set, so that two fixes never undo each other.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::{Access, Const, Flags, MemberKind, MemberRef, Special, TypeParamRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_expression, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, flow, insert, replace};
use cslint_rules_base::edits::{negated_test, one_type, operand, replace_operation};
use cslint_rules_base::statements::whole_lines;

const TYPES: &[Kind] =
    &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration, Kind::EnumDeclaration, Kind::DelegateDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["IDE0053"], kinds: &[Kind::LambdaExpression], run: lambda_body },
    Check { ids: &["IDE0008"], kinds: &[Kind::VariableDeclaration, Kind::ForeachStatement, Kind::DeclarationExpression], run: explicit_type },
    Check { ids: &["IDE0010", "IDE0066", "ConvertSwitchStatementToSwitchExpression"], kinds: &[Kind::SwitchStatement], run: switch_statement },
    Check { ids: &["IDE0072"], kinds: &[Kind::SwitchExpression], run: switch_expression },
    Check {
        ids: &["IDE0011"],
        kinds: &[
            Kind::IfStatement,
            Kind::ElseClause,
            Kind::ForStatement,
            Kind::ForeachStatement,
            Kind::WhileStatement,
            Kind::DoStatement,
            Kind::UsingStatement,
            Kind::LockStatement,
            Kind::FixedStatement,
        ],
        run: braces,
    },
    Check { ids: &["IDE0017", "IDE0028", "IDE0090"], kinds: &[Kind::ObjectCreationExpression], run: creation },
    Check { ids: &["IDE0019"], kinds: &[Kind::AsExpression], run: as_then_null },
    Check { ids: &["IDE0020"], kinds: &[Kind::CastExpression], run: is_then_cast },
    Check {
        ids: &["IDE0021", "IDE0022", "IDE0023", "IDE0024", "IDE0061"],
        kinds: &[
            Kind::ConstructorDeclaration,
            Kind::MethodDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::OperatorDeclaration,
            Kind::LocalFunctionStatement,
        ],
        run: member_body,
    },
    Check { ids: &["IDE0025", "IDE0026"], kinds: &[Kind::PropertyDeclaration, Kind::IndexerDeclaration], run: property_body },
    Check { ids: &["IDE0027"], kinds: &[Kind::AccessorDeclaration], run: accessor_body },
    Check { ids: &["IDE0029", "IDE0030", "IDE0031", "MergeConditionalExpression"], kinds: &[Kind::ConditionalExpression], run: null_ternary },
    Check { ids: &["IDE0034"], kinds: &[Kind::DefaultExpression], run: default_literal },
    Check { ids: &["IDE0036", "IDE0040", "ArrangeModifiersOrder", "ArrangeTypeModifiers", "ArrangeTypeMemberModifiers"], kinds: TYPES, run: type_modifiers },
    Check {
        ids: &["IDE0036", "IDE0040", "ArrangeModifiersOrder"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::FieldDeclaration,
            Kind::EventDeclaration,
            Kind::EventFieldDeclaration,
            Kind::ConstructorDeclaration,
        ],
        run: member_modifiers,
    },
    Check { ids: &["IDE0037", "RedundantAnonymousTypePropertyName"], kinds: &[Kind::AnonymousObjectMember, Kind::Argument], run: inferred_name },
    Check { ids: &["IDE0039", "ConvertToLocalFunction"], kinds: &[Kind::VariableDeclarator], run: local_function },
    Check { ids: &["IDE0041", "IDE0071", "IDE0120"], kinds: &[Kind::InvocationExpression], run: calls },
    Check { ids: &["IDE0121"], kinds: &[Kind::InvocationExpression], run: linq_type_check },
    Check { ids: &["IDE0320"], kinds: &[Kind::LambdaExpression, Kind::AnonymousMethodExpression], run: static_anonymous_function },
    Check { ids: &["IDE0041"], kinds: &[Kind::BinaryExpression], run: object_null_test },
    Check { ids: &["IDE0045", "IDE0046"], kinds: &[Kind::IfStatement], run: if_to_conditional },
    Check { ids: &["IDE0048"], kinds: &[Kind::BinaryExpression, Kind::IsExpression, Kind::IsPatternExpression], run: clarifying_parentheses },
    Check { ids: &["IDE0051", "IDE0052"], kinds: &[Kind::VariableDeclarator, Kind::MethodDeclaration, Kind::PropertyDeclaration], run: private_members },
    Check { ids: &["IDE0056", "UseIndexFromEndExpression"], kinds: &[Kind::ElementAccessExpression], run: index_from_end },
    Check { ids: &["IDE0057"], kinds: &[Kind::InvocationExpression], run: substring },
    Check { ids: &["IDE0058"], kinds: &[Kind::ExpressionStatement], run: ignored_value },
    Check { ids: &["IDE0059"], kinds: &[Kind::CompilationUnit], run: unread_values },
    Check {
        ids: &["IDE0060", "UnusedParameter.Local", "UnusedParameter.Global"],
        kinds: &[
            Kind::LambdaExpression,
            Kind::AnonymousMethodExpression,
            Kind::MethodDeclaration,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::ConstructorDeclaration,
            Kind::LocalFunctionStatement,
        ],
        run: unused_parameters,
    },
    Check { ids: &["IDE0062", "LocalFunctionCanBeMadeStatic"], kinds: &[Kind::LocalFunctionStatement], run: static_local_function },
    Check { ids: &["IDE0063"], kinds: &[Kind::UsingStatement], run: simple_using },
    Check { ids: &["IDE0065"], kinds: &[Kind::UsingDirective], run: using_placement },
    Check { ids: &["IDE0074"], kinds: &[Kind::AssignmentExpression], run: compound_coalesce },
    Check { ids: &["IDE0078", "IDE0083"], kinds: &[Kind::PrefixUnaryExpression, Kind::BinaryExpression], run: patterns },
    Check { ids: &["IDE0079"], kinds: &[], run: unnecessary_suppressions },
    Check { ids: &["IDE0082"], kinds: &[Kind::MemberAccessExpression], run: type_name },
    Check { ids: &["IDE0370"], kinds: &[Kind::PostfixUnaryExpression], run: unnecessary_forgiving },
    Check { ids: &["IDE0160", "IDE0161"], kinds: &[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration], run: namespace_style },
    Check { ids: &["IDE0170"], kinds: &[Kind::Subpattern], run: nested_property_pattern },
    Check { ids: &["IDE0180", "SwapViaDeconstruction"], kinds: &[Kind::LocalDeclarationStatement], run: swap },
    Check { ids: &["IDE0200"], kinds: &[Kind::LambdaExpression], run: method_group },
    Check {
        ids: &["IDE0230", "IDE0300"],
        kinds: &[Kind::ArrayCreationExpression, Kind::ImplicitArrayCreationExpression, Kind::InitializerExpression],
        run: arrays,
    },
    Check { ids: &["IDE0301"], kinds: &[Kind::InvocationExpression, Kind::MemberAccessExpression], run: empty_collection },
    Check {
        ids: &["IDE0251", "StructMemberCanBeMadeReadOnly"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration],
        run: readonly_member,
    },
    Check { ids: &["IDE0330"], kinds: &[Kind::VariableDeclarator], run: lock_object },
    Check { ids: &["SuggestVarOrType_DeconstructionDeclarations"], kinds: &[Kind::AssignmentExpression], run: deconstruction_style },
    Check { ids: &["CanReplaceCastWithShorterTypeArgument"], kinds: &[Kind::CastExpression], run: shorter_cast_type_arg },
    Check { ids: &["IDE0410"], kinds: &[Kind::GotoStatement], run: labeled_jump },
    Check { ids: &["IDE1005"], kinds: &[Kind::IfStatement], run: conditional_invoke },
];

/// A boolean preference; the severity suffix of `true:warning` is dropped when options are read.
fn prefers<'a>(ctx: &Ctx<'a, '_>, key: &str, default: bool) -> bool {
    ctx.option(key).map_or(default, |v| v.eq_ignore_ascii_case("true"))
}

fn explicit_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = node.ty().filter(|t| t.text() == "var") else { return };
    // `var (a, b)` stands for several types.
    if node.has(Kind::ParenthesizedDesignation) {
        if !prefers(ctx, "csharp_style_var_elsewhere", false) {
            ctx.report("IDE0008", t, "Spell out the types");
        }
        return;
    }
    let ty = if node.is(Kind::ForeachStatement) {
        ctx.model.declared(node).map(|l| l.ty)
    } else if node.is(Kind::DeclarationExpression) {
        let name = node.children().find(|c| c.is(Kind::Identifier) && *c != t);
        name.and_then(|n| ctx.model.locals().find(|l| l.decl == n || l.decl == node)).map(|l| l.ty)
    } else {
        if node.parent_kind() == Kind::FieldDeclaration {
            return;
        }
        node.find(Kind::VariableDeclarator).and_then(|d| ctx.model.declared(d)).map(|l| l.ty)
    };
    let Some(ty) = ty.filter(|t| t.is_known() && !t.has_error()) else { return };
    let value = node.find(Kind::VariableDeclarator).and_then(|d| d.child(Field::Value));
    let anonymous = value.is_some_and(|v| v.walk().any(|n| n.is(Kind::AnonymousObjectCreationExpression)));
    let key = var_option(ty, value);
    if anonymous || prefers(ctx, key, false) {
        return;
    }
    let edits = if ctx.option(key).is_some() && cslint_rules_base::refactor::is_nameable(ctx, node, ty) { vec![replace(t, ty.display())] } else { vec![] };
    ctx.report_fix("IDE0008", t, "Spell out the type", Safety::Safe, edits);
}

/// The option that decides between `var` and the type's name.
pub fn var_option<'a>(ty: Ty<'a>, value: Option<Node<'a>>) -> &'static str {
    let apparent = value.is_some_and(|v| {
        v.is_any(&[Kind::ObjectCreationExpression, Kind::CastExpression, Kind::AsExpression, Kind::ArrayCreationExpression, Kind::TupleExpression])
            || v.kind().is_literal()
    });
    if ty.special().keyword().is_some() {
        "csharp_style_var_for_built_in_types"
    } else if apparent {
        "csharp_style_var_when_type_is_apparent"
    } else {
        "csharp_style_var_elsewhere"
    }
}

/// Enum members without a case, or `None` when the cases are not all plain constants.
fn uncovered<'a>(ctx: &Ctx<'a, '_>, governing: Node<'a>, constants: &[Node<'a>]) -> Option<usize> {
    let ty = ctx.model.ty(governing);
    let ty = ty.nullable_underlying().unwrap_or(ty);
    if !ty.is_known() || ty.has_error() {
        return None;
    }
    // Other types only need a default.
    let Some(def) = ty.def().filter(|d| d.is_enum()) else { return Some(0) };
    let handled: Vec<i128> = constants.iter().filter_map(|c| ctx.model.constant(*c).and_then(Const::as_int)).collect();
    Some(
        def.members()
            .all
            .iter()
            .filter(|m| m.kind == MemberKind::EnumMember && m.constant().and_then(Const::as_int).is_some_and(|v| !handled.contains(&v)))
            .count(),
    )
}

fn sections<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    node.descendants().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)).collect()
}

/// The `switch` expression for a statement whose sections each return or assign one value.
fn switched<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, governing: Node<'a>, sections: &[Node<'a>], default: bool) -> Vec<Edit> {
    let arm = |s: Node<'a>| -> Option<(Node<'a>, Option<Node<'a>>)> {
        let first = s.named().find(|n| n.kind().is_statement())?;
        let e = first.expr()?;
        if first.is(Kind::ExpressionStatement) { Some((e.right()?, e.left())) } else { Some((e, None)) }
    };
    let (newline, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
    let (mut arms, mut last, mut values, mut target) = (String::new(), None, Vec::new(), None);
    let value_text = |s: Kind, v: Node<'a>| if s == Kind::ThrowStatement { format!("throw {}", v.text()) } else { v.text().to_string() };
    for s in sections {
        let Some((value, assigned)) = arm(*s) else { return vec![] };
        let kind = s.named().find(|n| n.kind().is_statement()).map_or(Kind::ReturnStatement, Node::kind);
        target = target.or(assigned);
        if kind != Kind::ThrowStatement {
            values.push(value);
        }
        let text = value_text(kind, value);
        if s.has(Kind::DefaultLabel) {
            last = Some(text);
            continue;
        }
        let labels: Vec<Node<'a>> = s.children().filter(|l| l.is(Kind::CaseLabel)).collect();
        let mut patterns = Vec::new();
        for l in &labels {
            let Some(p) = l.child(Field::Pattern) else { return vec![] };
            let guard = l.find(Kind::WhenClause);
            if labels.len() > 1 && (guard.is_some() || p.is_any(&[Kind::DeclarationPattern, Kind::VarPattern])) {
                return vec![];
            }
            patterns.push(guard.map_or(p.text().to_string(), |g| format!("{} {}", p.text(), g.text())));
        }
        if patterns.is_empty() {
            return vec![];
        }
        arms += &format!("{indent}    {} => {text},{newline}", patterns.join(" or "));
    }
    let mut end = node.end();
    let last = match (last, target) {
        (Some(l), _) => l,
        (None, Some(t)) if t.text() == "_" => return vec![],
        (None, Some(t)) => {
            values.push(t);
            t.text().to_string()
        }
        (None, None) => {
            let Some((next, value)) = node.next_named().and_then(|n| Some((n, n.expr()?))).filter(|_| !default) else { return vec![] };
            end = next.end();
            if !next.is(Kind::ThrowStatement) {
                values.push(value);
            }
            value_text(next.kind(), value)
        }
    };
    if !one_type(ctx, &values) || values.iter().any(|v| v.is(Kind::RefExpression)) {
        return vec![];
    }
    let head = target.map_or("return".to_string(), |t| format!("{} =", t.text()));
    let on = cslint_rules_base::edits::receiver(governing.unparen());
    vec![Edit { range: node.start()..end, text: format!("{head} {on} switch{newline}{indent}{{{newline}{arms}{indent}    _ => {last},{newline}{indent}}};") }]
}

fn switch_statement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(governing) = node.condition().or_else(|| node.expr()) else { return };
    let keyword = node.find(Kind::KwSwitch).unwrap_or(node);
    let sections = sections(node);
    let constants: Vec<Node<'a>> = sections
        .iter()
        .flat_map(|s| s.find_all(Kind::CaseLabel))
        .filter_map(|l| l.child(Field::Pattern))
        .filter_map(|p| p.expr().or_else(|| p.first_named()))
        .collect();
    let default = sections.iter().any(|s| s.has(Kind::DefaultLabel));
    if uncovered(ctx, governing, &constants).is_some_and(|n| n > 0 || !default) {
        let named = ctx.model.ty(governing);
        let def = named.nullable_underlying().unwrap_or(named).def().filter(|_| !default);
        let edits = def.map_or(vec![], |d| cslint_rules_base::edits::enum_cases(ctx, node, d, &constants));
        ctx.report_fix("IDE0010", keyword, "Some values of the enum have no case", Safety::Suggestion, edits);
    }
    // Every section must produce one value the same way.
    let falls_to_return = node.next_named().is_some_and(|n| n.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement]));
    let shape = |s: &Node<'a>| -> Option<Option<&'a str>> {
        let body: Vec<Node<'a>> = s.named().filter(|n| n.kind().is_statement()).collect();
        match body[..] {
            [r] if r.is(Kind::ReturnStatement) => r.expr().map(|_| None),
            [t] if t.is(Kind::ThrowStatement) => Some(Some("throw")),
            [a, b] if b.is(Kind::BreakStatement) => {
                let e = a.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=")?;
                e.left().map(|l| Some(l.text()))
            }
            _ => None,
        }
    };
    let shapes: Option<Vec<_>> = sections.iter().map(shape).collect();
    if let Some(shapes) = shapes.filter(|s| !s.is_empty() && prefers(ctx, "csharp_style_prefer_switch_expression", true)) {
        let mut values = shapes.iter().filter(|s| **s != Some("throw"));
        let first = values.next();
        let returns = first == Some(&None);
        if first.is_some() && values.all(|v| Some(v) == first) && (default || returns && falls_to_return) {
            for id in ["IDE0066", "ConvertSwitchStatementToSwitchExpression"] {
                let edits = switched(ctx, node, governing, &sections, default);
                ctx.report_fix(id, keyword, "A switch expression says the same with less", Safety::Safe, edits);
            }
        } else if first.is_some() && !returns && !default && shapes.iter().all(|v| Some(v) == first) {
            // The variable keeps its value when nothing matches: `_ => x`.
            let edits = switched(ctx, node, governing, &sections, default);
            ctx.report_fix("ConvertSwitchStatementToSwitchExpression", keyword, "A switch expression says the same with less", Safety::Safe, edits);
        }
    }
}

/// Arms that name the enum members the switch expression leaves out.
fn missing_arms<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, governing: Node<'a>, constants: &[Node<'a>], arms: &[Node<'a>]) -> Vec<Edit> {
    let ty = ctx.model.ty(governing);
    let ty = ty.nullable_underlying().unwrap_or(ty);
    let Some(def) = ty.def().filter(|d| d.is_enum() && d.container.is_none()) else { return vec![] };
    let handled: Vec<i128> = constants.iter().filter_map(|c| ctx.model.constant(*c).and_then(Const::as_int)).collect();
    let missing: Vec<&str> = def
        .members()
        .all
        .iter()
        .filter(|m| m.kind == MemberKind::EnumMember && m.constant().and_then(Const::as_int).is_some_and(|v| !handled.contains(&v)))
        .map(|m| m.name)
        .collect();
    let Some(first) = arms.first() else { return vec![] };
    // Other patterns, such as `not A` or `> A`, may already cover a member.
    let other = [
        Kind::DeclarationPattern,
        Kind::VarPattern,
        Kind::TypePattern,
        Kind::RecursivePattern,
        Kind::RelationalPattern,
        Kind::NegatedPattern,
        Kind::AndPattern,
    ];
    if arms.iter().filter_map(|a| a.child(Field::Pattern)).any(|p| p.walk().any(|n| n.is_any(&other))) {
        return vec![];
    }
    if missing.is_empty() {
        return vec![];
    }
    let enum_name = cslint_rules_base::edits::type_name(ctx, node, def.namespace, def.name);
    let nl = ctx.file.newline();
    let indent = ctx.file.indent_at(first.start());
    let arms_text =
        |indent: &str| -> String { missing.iter().map(|m| format!("{indent}{enum_name}.{m} => throw new System.NotImplementedException(),{nl}")).collect() };
    let target = arms.iter().find(|a| a.child(Field::Pattern).is_some_and(|p| p.is(Kind::DiscardPattern))).copied().unwrap_or(node.last_leaf());
    let line = ctx.file.line_range(target.line());
    // The arm in front may end the list without a comma.
    let before = target.first_leaf().prev_leaf().filter(|p| !p.is_any(&[Kind::Comma, Kind::LBrace]));
    let mut edits: Vec<Edit> = before.map(|p| insert(p.end(), ",")).into_iter().collect();
    if ctx.file.slice(line.start..target.start()).trim().is_empty() {
        edits.push(insert(line.start, arms_text(indent)));
    } else {
        edits.push(insert(target.start(), format!("{nl}{indent}{}{nl}{indent}", arms_text(indent).trim())));
    }
    edits
}

fn switch_expression<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(governing) = node.expr() else { return };
    let arms: Vec<Node<'a>> = node.descendants().filter(|n| n.is(Kind::SwitchExpressionArm) && n.ancestor(Kind::SwitchExpression) == Some(node)).collect();
    let patterns: Vec<Node<'a>> = arms.iter().filter(|a| !a.has(Kind::WhenClause)).filter_map(|a| a.child(Field::Pattern)).collect();
    let discard = patterns.iter().any(|p| p.is(Kind::DiscardPattern));
    let constants: Vec<Node<'a>> =
        patterns.iter().flat_map(|p| p.walk()).filter(|p| p.is(Kind::ConstantPattern)).filter_map(|p| p.expr().or_else(|| p.first_named())).collect();
    if uncovered(ctx, governing, &constants).is_some_and(|n| n > 0 || !discard) {
        // A discard already handles the rest, and arms in front of it would take that away.
        let edits = if discard { vec![] } else { missing_arms(ctx, node, governing, &constants, &arms) };
        ctx.report_fix("IDE0072", node.find(Kind::KwSwitch).unwrap_or(node), "Some values of the enum have no arm", Safety::Suggestion, edits);
    }
}

fn braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let body = if node.is(Kind::IfStatement) { node.child(Field::Consequence) } else { node.body() };
    let Some(body) = body.filter(|b| !b.is(Kind::Block)) else { return };
    // `else if` and stacked `using` read as one construct.
    let stacked = node.is(Kind::ElseClause) && body.is(Kind::IfStatement)
        || node.is_any(&[Kind::UsingStatement, Kind::FixedStatement, Kind::LockStatement]) && body.is(node.kind());
    let preference = ctx.option("csharp_prefer_braces").unwrap_or("true");
    if stacked || preference == "false" || preference == "when_multiline" && node.is_single_line() {
        return;
    }
    let mut edits = Vec::new();
    // Only the plain two-line layout is rewritten.
    let nl = ctx.file.newline();
    let previous = body.prev_leaf().map_or(node.start(), Node::end);
    if body.is_single_line() && !ctx.file.has_trivia(previous..body.start()) && ctx.option("csharp_prefer_braces").is_some() {
        let indent = ctx.file.indent_at(node.start());
        edits.push(Edit { range: previous..body.start(), text: format!("{nl}{indent}{{{nl}{indent}    ") });
        edits.push(insert(body.end(), format!("{nl}{indent}}}")));
    }
    ctx.report_fix("IDE0011", node.first_leaf(), "Put the body in braces", Safety::Safe, edits);
}

/// Moves the statements that fill a new object into its initializer.
fn with_initializer<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, filled: &[Node<'a>]) -> Vec<Edit> {
    if node.has(Kind::InitializerExpression) || node.child(Field::Initializer).is_some() {
        return vec![];
    }
    let (newline, indent) = (ctx.file.newline(), ctx.file.indent_at(node.ancestors().find(|a| a.kind().is_statement()).unwrap_or(node).start()));
    let mut text = format!("{newline}{indent}{{{newline}");
    let mut edits = Vec::new();
    let names: Vec<&str> = filled.iter().filter(|a| a.parent_kind() == Kind::AssignmentExpression).filter_map(|a| a.name()).map(Node::text).collect();
    // An initializer may set each member only once.
    if names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) {
        return vec![];
    }
    for access in filled {
        let Some(e) = access.parent() else { return vec![] };
        let Some(statement) = e.parent() else { return vec![] };
        let item = match (e.is(Kind::AssignmentExpression), access.name(), e.right(), e.args().next().and_then(Node::expr)) {
            (true, Some(name), Some(value), _) => format!("{} = {}", name.text(), value.text()),
            (false, _, _, Some(value)) if value.is(Kind::AssignmentExpression) => format!("({})", value.text()),
            (false, _, _, Some(value)) => value.text().to_string(),
            _ => return vec![],
        };
        text += &format!("{indent}    {item},{newline}");
        edits.push(delete(whole_lines(statement)));
    }
    edits.push(insert(node.end(), format!("{text}{indent}}}")));
    edits
}

fn creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(parent), Some(ty)) = (node.parent(), node.ty()) else { return };
    let keyword = node.find(Kind::KwNew).unwrap_or(node);
    let created = ctx.model.ty(node);
    let declared = match parent.kind() {
        Kind::VariableDeclarator => parent.parent().and_then(Node::ty).filter(|t| t.text() != "var"),
        Kind::PropertyDeclaration => parent.ty(),
        Kind::ArrowExpressionClause => {
            parent.parent().filter(|o| o.is_any(&[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::LocalFunctionStatement])).and_then(Node::ty)
        }
        _ => None,
    };
    let same = declared.is_some_and(|d| ctx.model.ty(d).same(created) && !created.has_error());
    if same && ctx.project.info.lang_version.at_least(9) && prefers(ctx, "csharp_style_implicit_object_creation_when_type_is_apparent", true) {
        let edits = if node.child(Field::Arguments).is_some() {
            vec![delete(keyword.end()..ty.end())]
        } else {
            vec![replace(ty, "()"), delete(keyword.end()..ty.start())]
        };
        let edits = if ctx.option("csharp_style_implicit_object_creation_when_type_is_apparent").is_some() { edits } else { vec![] };
        ctx.report_fix("IDE0090", keyword, "The declaration already names the type", Safety::Safe, edits);
    }
    // Statements that go on to fill the new object.
    let collection = ctx.project.implements(created, "System.Collections", "IEnumerable", 0).is_some();
    let (statement, target) = match parent.kind() {
        Kind::VariableDeclarator => (parent.parent().and_then(Node::parent), parent.name()),
        Kind::AssignmentExpression if parent.op() == "=" => (parent.parent(), parent.left()),
        _ => (None, None),
    };
    let mut filled = Vec::new();
    if let (Some(statement), Some(target)) = (statement.filter(|s| s.is_any(&[Kind::LocalDeclarationStatement, Kind::ExpressionStatement])), target) {
        let on_target = |e: Node<'a>| e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|r| r.text() == target.text());
        let mentions = |e: Node<'a>| e.walk().any(|n| n.is(Kind::Identifier) && n.text() == target.text());
        let mut next = statement.next_named();
        while let Some(e) = next.filter(|s| s.is(Kind::ExpressionStatement)).and_then(Node::expr) {
            let adds = filled.first().is_some_and(|f: &Node<'a>| f.parent_kind() == Kind::InvocationExpression);
            let access = if e.is(Kind::AssignmentExpression) && e.op() == "=" && !adds {
                e.left().filter(|l| on_target(*l) && e.right().is_some_and(|r| !mentions(r)))
            } else if e.is(Kind::InvocationExpression) && collection && (adds || filled.is_empty()) {
                e.expr().filter(|c| on_target(*c) && c.name().is_some_and(|n| n.text() == "Add") && e.args().count() == 1 && e.args().all(|a| !mentions(a)))
            } else {
                None
            };
            let Some(a) = access else { break };
            filled.push(a);
            next = next.and_then(Node::next_named);
        }
    }
    let prefer = |ctx: &Ctx<'a, '_>, key| prefers(ctx, key, true);
    let sets_members = filled.first().is_some_and(|f| f.parent_kind() == Kind::AssignmentExpression);
    // `T x = new T(...)` where `T` can be filled through `Add`.
    let assigned = parent.is(Kind::AssignmentExpression) && parent.op() == "=" && parent.left().is_some_and(|l| ctx.model.ty(l).same(created))
        || parent.is(Kind::ReturnStatement) && ctx.model.converted(node).same(created);
    // Capacities and other collections have a counterpart in a collection expression.
    let convertible = node.args().next().is_none()
        || ctx
            .model
            .call(node)
            .is_some_and(|m| matches!(m.params, [p] if p.ty.is(Special::Int32) || p.ty.is_interface() || p.ty.element().is_some() || p.ty.same(created)));
    let fillable = !ctx.project.lookup(created, "Add").is_empty() && !created.has_error();
    if sets_members && prefer(ctx, "dotnet_style_object_initializer") {
        // An initializer that throws would leave the resource of a `using` undisposed.
        let disposed = node.ancestors().find(|a| a.is(Kind::LocalDeclarationStatement)).is_some_and(|s| s.has(Kind::KwUsing));
        let edits = if disposed { vec![] } else { with_initializer(ctx, node, &filled) };
        ctx.report_fix("IDE0017", keyword, "Set these members in an object initializer", Safety::Safe, edits);
        for a in filled {
            ctx.report("IDE0017", a.start()..a.name().map_or(a.end(), Node::start), "This belongs in the object initializer");
        }
    } else if collection {
        let expression = (same || assigned)
            && fillable
            && convertible
            && ctx.project.info.lang_version.at_least(12)
            && ctx.option("dotnet_style_prefer_collection_expression").is_none_or(|v| v != "false" && v != "never");
        if !filled.is_empty() && prefer(ctx, "dotnet_style_collection_initializer") || expression {
            let library = created.def().is_some_and(|d| d.namespace.starts_with("System.Collections"));
            let edits = if !filled.is_empty() {
                with_initializer(ctx, node, &filled)
            } else if expression && library && node.args().next().is_none() && parent.left().is_none_or(|l| l.text() != "_") {
                match node.child(Field::Initializer).or_else(|| node.find(Kind::InitializerExpression)) {
                    None => vec![replace(node, "[]")],
                    Some(i) if i.named().any(|e| e.is_any(&[Kind::AssignmentExpression, Kind::InitializerExpression])) => vec![],
                    Some(i) if i.is_single_line() => vec![replace(node, format!("[{}]", ctx.file.slice(i.first_leaf().end()..i.last_leaf().start()).trim()))],
                    Some(i) => vec![Edit { range: node.start()..i.first_leaf().end(), text: "[".into() }, replace(i.last_leaf(), "]")],
                }
            } else {
                vec![]
            };
            ctx.report_fix("IDE0028", keyword, "Fill the collection where it is created", Safety::Safe, edits);
            for a in filled {
                ctx.report("IDE0028", a.start()..a.end(), "This element belongs in the initializer");
            }
        }
    }
}

/// `x != null` and its spellings; returns the tested expression and whether it tests for null.
pub fn null_test<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<(Node<'a>, bool)> {
    let node = node.unparen();
    match node.kind() {
        Kind::BinaryExpression if matches!(node.op(), "==" | "!=") => {
            let (l, r) = (node.left()?, node.right()?);
            let is_null = node.op() == "==";
            if ctx.model.member(node).is_some_and(|m| m.is_source()) {
                return None;
            }
            if r.is(Kind::NullLiteral) { Some((l.unparen(), is_null)) } else { l.is(Kind::NullLiteral).then_some((r.unparen(), is_null)) }
        }
        Kind::IsPatternExpression => {
            let p = node.child(Field::Pattern)?;
            let null = |p: Node<'a>| p.is(Kind::ConstantPattern) && p.first_named().is_some_and(|e| e.is(Kind::NullLiteral));
            if null(p) {
                return Some((node.expr()?.unparen(), true));
            }
            (p.is(Kind::NegatedPattern) && p.first_named().is_some_and(null)).then_some((node.expr()?.unparen(), false))
        }
        _ => None,
    }
}

fn as_then_null<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(declarator) = node.parent().filter(|p| p.is(Kind::VariableDeclarator)) else { return };
    let Some(statement) = declarator.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement)) else { return };
    let (Some(name), Some(next)) = (declarator.name(), statement.next_named().filter(|n| n.is(Kind::IfStatement))) else { return };
    // The leftmost operand of the condition decides.
    let mut c = next.condition();
    while let Some(b) = c.map(Node::unparen).filter(|b| b.is(Kind::BinaryExpression) && b.op() == "&&") {
        c = b.left();
    }
    let tested = c.and_then(|c| null_test(ctx, c)).is_some_and(|(e, is_null)| e.text() == name.text() && !is_null);
    let used_after = next.next_named().is_some() && {
        let local = ctx.model.declared(declarator);
        ctx.model.nodes().any(|(n, i)| local.is_some_and(|l| i.sym == Sym::Local(l)) && n.start() > next.end())
    };
    if tested && !used_after && prefers(ctx, "csharp_style_pattern_matching_over_as_with_null_check", true) {
        let parts = node.expr().or_else(|| node.left()).zip(node.ty().or_else(|| node.right()));
        let elsewhere = next.child(Field::Alternative).is_some_and(|e| e.walk().any(|n| n.is(Kind::Identifier) && n.text() == name.text()));
        let alone = statement.find(Kind::VariableDeclaration).is_some_and(|d| d.find_all(Kind::VariableDeclarator).count() == 1);
        let edits =
            parts.filter(|_| !elsewhere && alone).map_or(vec![], |(v, t)| super::patterns::with_pattern(ctx, statement, next, v, t, name.text(), false));
        ctx.report_fix("IDE0019", statement, "Test and convert with a pattern", Safety::Safe, edits);
    }
}

fn is_then_cast<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(ty)) = (node.expr(), node.ty()) else { return };
    let Some(declarator) = node.parent().filter(|p| p.is(Kind::VariableDeclarator)) else { return };
    let Some(statement) = declarator.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement) && s.prev_named().is_none()) else {
        return;
    };
    let Some(owner) = statement.parent().and_then(Node::parent).filter(|i| i.is(Kind::IfStatement)) else { return };
    let tested = owner.condition().map(Node::unparen).is_some_and(|c| {
        let target = c.ty().or_else(|| c.right()).or_else(|| c.child(Field::Pattern).and_then(Node::first_named));
        c.is_any(&[Kind::IsExpression, Kind::IsPatternExpression])
            && c.expr().or_else(|| c.left()).is_some_and(|x| x.same_code(e))
            && target.is_some_and(|t| t.text() == ty.text())
    });
    if tested && prefers(ctx, "csharp_style_pattern_matching_over_is_with_cast_check", true) {
        let local = ctx.model.declared(declarator);
        let unique =
            local.is_some_and(|l| ctx.model.locals().filter(|o| o.name == l.name && o.function() == l.function()).count() == 1 && l.ty.same(ctx.model.ty(ty)));
        let test = owner.condition().map(Node::unparen).filter(|c| unique && c.is(Kind::IsExpression));
        let single = declarator.parent().is_some_and(|d| d.find_all(Kind::VariableDeclarator).count() == 1);
        let edits = test
            .zip(declarator.name())
            .filter(|_| single)
            .map_or(vec![], |(c, n)| vec![insert(c.end(), format!(" {}", n.text())), delete(whole_lines(statement))]);
        ctx.report_fix("IDE0020", statement, "Declare the variable in the type test", Safety::Safe, edits);
    }
}

/// The expression a block with a single statement evaluates.
fn sole_expression<'a>(body: Node<'a>) -> Option<Node<'a>> {
    let mut inner = body.named();
    let first = inner.next().filter(|_| body.is(Kind::Block) && !body.has_comments())?;
    let kind = first.is_any(&[Kind::ReturnStatement, Kind::ExpressionStatement, Kind::ThrowStatement]);
    first.expr().filter(|_| kind && inner.next().is_none())
}

fn lambda_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    const KEY: &str = "csharp_style_expression_bodied_lambdas";
    let (Some(wanted), Some(body)) = (ctx.option(KEY), node.body().or_else(|| node.last_named())) else { return };
    if body.is(Kind::Block) {
        let mut inner = body.named();
        let (Some(only), None) = (inner.next(), inner.next()) else { return };
        let Some(e) = only.expr().filter(|_| only.is_any(&[Kind::ReturnStatement, Kind::ExpressionStatement, Kind::ThrowStatement])) else { return };
        if wanted == "false" || wanted == "when_on_single_line" && !e.is_single_line() {
            return;
        }
        // A call that returns something can fit another overload once its result counts.
        let same = !only.is(Kind::ExpressionStatement) || ctx.model.ty(e).is_void();
        let text = if only.is(Kind::ThrowStatement) { format!("throw {}", e.text()) } else { e.text().to_string() };
        let gap = body.prev_leaf().map_or(body.start(), Node::end);
        // The expression follows the arrow even if the brace had its own line.
        let edits = if body.has_comments() || !ctx.file.slice(gap..body.start()).trim().is_empty() {
            vec![]
        } else {
            vec![Edit { range: gap..body.end(), text: format!(" {text}") }]
        };
        ctx.report_fix("IDE0053", node, "An expression says this shorter", if same { Safety::Safe } else { Safety::Suggestion }, edits);
    } else if wanted == "false" {
        let result = ctx.model.converted(node).def().and_then(|d| d.invoke()).map(|m| m.ty);
        let edits = match result.filter(|_| !node.has_modifier("async") && !body.has_comments()) {
            _ if body.is(Kind::ThrowExpression) => vec![replace(body, format!("{{ {}; }}", body.text()))],
            Some(t) if t.is_void() => vec![replace(body, format!("{{ {}; }}", body.text()))],
            Some(_) => vec![replace(body, format!("{{ return {}; }}", body.text()))],
            None => vec![],
        };
        ctx.report_fix("IDE0053", node, "Use a block body", Safety::Safe, edits);
    }
}

/// Reports a body that differs from the preferred form. The preference may be `when_on_single_line`.
fn body_style<'a>(ctx: &mut Ctx<'a, '_>, id: &str, key: &str, default: bool, whole: Node<'a>, body: Node<'a>) {
    let value = ctx.option(key);
    let expression = value.map_or(default, |v| v != "false");
    let arrow = body.is(Kind::ArrowExpressionClause);
    if expression && !arrow {
        let fits = sole_expression(body).is_some_and(|e| value != Some("when_on_single_line") || e.is_single_line());
        if fits {
            ctx.report_fix(id, whole, "Use an expression body", Safety::Safe, to_arrow(whole, body));
        }
    } else if !expression && arrow {
        ctx.report_fix(id, whole, "Use a block body", Safety::Safe, to_block(ctx, whole, body));
    }
}

/// `=> x;` instead of `{ return x; }`
fn to_arrow<'a>(whole: Node<'a>, body: Node<'a>) -> Vec<Edit> {
    let Some(only) = body.first_named() else { return vec![] };
    let Some(e) = sole_expression(body) else { return vec![] };
    let word = if only.is(Kind::ThrowStatement) { "throw " } else { "" };
    // The accessors of a property go with the body.
    let from = if whole.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]) { whole.child(Field::Accessors).unwrap_or(body) } else { body };
    vec![Edit { range: from.prev_leaf().map_or(from.start(), Node::end)..whole.end(), text: format!(" => {word}{};", e.text()) }]
}

/// `{ return x; }` instead of `=> x;`
fn to_block<'a>(ctx: &Ctx<'a, '_>, whole: Node<'a>, arrow: Node<'a>) -> Vec<Edit> {
    let Some(e) = arrow.expr().or_else(|| arrow.first_named()) else { return vec![] };
    let newline = ctx.file.newline();
    let indent = ctx.file.indent_at(whole.start());
    let deeper = if indent.starts_with('\t') { format!("{indent}\t") } else { format!("{indent}    ") };
    let from = arrow.prev_leaf().map_or(arrow.start(), Node::end);
    let block = |line: String| vec![Edit { range: from..whole.end(), text: format!("{newline}{indent}{{{newline}{deeper}{line}{newline}{indent}}}") }];
    if whole.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]) {
        return block(format!("get => {};", e.text()));
    }
    let async_task = whole.has_modifier("async") && whole.ty().is_some_and(|t| !t.text().contains('<'));
    let silent = match whole.kind() {
        Kind::AccessorDeclaration => !whole.name().is_some_and(|n| n.is(Kind::KwGet)),
        Kind::ConstructorDeclaration | Kind::DestructorDeclaration => true,
        _ => async_task || whole.ty().is_some_and(|t| t.text() == "void"),
    };
    let word = if silent || e.is(Kind::ThrowExpression) { "" } else { "return " };
    block(format!("{word}{};", e.text()))
}

fn member_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
    let (id, key) = match node.kind() {
        Kind::ConstructorDeclaration => ("IDE0021", "csharp_style_expression_bodied_constructors"),
        Kind::MethodDeclaration => ("IDE0022", "csharp_style_expression_bodied_methods"),
        Kind::ConversionOperatorDeclaration => ("IDE0023", "csharp_style_expression_bodied_operators"),
        Kind::OperatorDeclaration => ("IDE0024", "csharp_style_expression_bodied_operators"),
        _ => ("IDE0061", "csharp_style_expression_bodied_local_functions"),
    };
    body_style(ctx, id, key, false, node, body);
}

fn property_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (id, key) = if node.is(Kind::PropertyDeclaration) {
        ("IDE0025", "csharp_style_expression_bodied_properties")
    } else {
        ("IDE0026", "csharp_style_expression_bodied_indexers")
    };
    if let Some(arrow) = node.find(Kind::ArrowExpressionClause) {
        body_style(ctx, id, key, true, node, arrow);
        return;
    }
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    if let [only] = accessors[..] {
        if let Some(b) = only.body().filter(|_| only.name().is_some_and(|n| n.is(Kind::KwGet)) && only.modifiers().next().is_none()) {
            let body = if b.is(Kind::Block) { b } else { return };
            body_style(ctx, id, key, true, node, body);
        }
    }
}

fn accessor_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let list = node.parent();
    let lone_getter = list.is_some_and(|l| l.find_all(Kind::AccessorDeclaration).count() == 1) && node.name().is_some_and(|n| n.is(Kind::KwGet));
    if let Some(b) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)).filter(|_| !lone_getter) {
        body_style(ctx, "IDE0027", "csharp_style_expression_bodied_accessors", true, node, b);
    }
}

fn null_ternary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(a), Some(b)) =
        (node.condition().map(Node::unparen), node.child(Field::Consequence).map(Node::unparen), node.child(Field::Alternative).map(Node::unparen))
    else {
        return;
    };
    if ctx.in_expression_tree(node) {
        return;
    }
    // `n.HasValue ? n.Value : other`
    let negated = c.is(Kind::PrefixUnaryExpression) && c.op() == "!";
    let has = if negated { c.expr().unwrap_or(c) } else { c };
    if has.is(Kind::MemberAccessExpression) && has.name().is_some_and(|n| n.text() == "HasValue") {
        let (value, other) = if negated { (b, a) } else { (a, b) };
        let unwraps = value.is(Kind::MemberAccessExpression)
            && value.name().is_some_and(|n| n.text() == "Value")
            && value.expr().zip(has.expr()).is_some_and(|(x, y)| x.same_code(y));
        if let Some(n) = has.expr().filter(|n| unwraps && ctx.model.ty(*n).nullable_underlying().is_some()) {
            ctx.report_fix("IDE0030", node, "`??` says this directly", Safety::Safe, vec![replace(node, format!("{} ?? {}", n.text(), operand(other)))]);
        }
        return;
    }
    let Some((tested, is_null)) = null_test(ctx, c).filter(|(t, _)| !ctx.model.ty(*t).is_any_pointer()) else { return };
    let (value, other) = if is_null { (b, a) } else { (a, b) };
    let stable = tested.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]);
    let test = c.operator().map_or(c.range(), |o| o.start()..c.end());
    if value.same_code(tested) && ctx.model.ty(tested).nullable_underlying().is_none() {
        let edits = if stable { vec![replace(node, format!("{} ?? {}", tested.text(), operand(other)))] } else { vec![] };
        ctx.report_fix("IDE0029", node, "`??` says this directly", Safety::Safe, edits.clone());
        ctx.report_fix("MergeConditionalExpression", test, "`??` says this directly", Safety::Safe, edits);
    } else {
        // The tested value must start the member chain, and `?.` must give the same type.
        let mut head = value;
        while let Some(e) = head.expr().filter(|_| head.is_any(&[Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ElementAccessExpression])) {
            if e.same_code(tested) {
                let t = ctx.model.ty(value);
                let null = other.is(Kind::NullLiteral);
                if null && (t.is_reference_type() || t.nullable_underlying().is_some()) && prefers(ctx, "dotnet_style_null_propagation", true) {
                    let edits = if head.is(Kind::InvocationExpression) {
                        vec![]
                    } else {
                        vec![replace(node, format!("{}?{}", tested.text(), ctx.file.slice(e.end()..value.end())))]
                    };
                    ctx.report_fix("IDE0031", node, "`?.` says this directly", Safety::Safe, edits.clone());
                    ctx.report_fix("MergeConditionalExpression", test, "`?.` says this directly", Safety::Safe, edits);
                } else if null || other.kind().is_literal() || ctx.model.constant(other).is_some() {
                    ctx.report("MergeConditionalExpression", test, "`?.` says this directly");
                }
                return;
            }
            head = e;
        }
    }
}

fn default_literal<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty), Some(parent)) = (node.ty(), node.parent()) else { return };
    let target = match parent.kind() {
        Kind::VariableDeclarator => parent.parent().and_then(Node::ty).filter(|t| t.text() != "var").map(|t| ctx.model.ty(t)),
        Kind::Parameter | Kind::PropertyDeclaration => parent.ty().map(|t| ctx.model.ty(t)),
        Kind::ReturnStatement | Kind::AssignmentExpression => Some(ctx.model.converted(node)),
        _ => None,
    };
    if target.is_some_and(|t| t.same(ctx.model.ty(ty))) && prefers(ctx, "csharp_prefer_simple_default_expression", true) {
        ctx.report_fix("IDE0034", node, "The type is clear here; `default` is enough", Safety::Safe, typeless(node, "default"));
    }
}

/// Replaces a value by one that takes its type from the declaration. Restating the declared type keeps
/// a fix that turns it into `var` from being applied together with this one.
fn typeless<'a>(value: Node<'a>, text: &str) -> Vec<Edit> {
    let declared = value.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty);
    std::iter::once(replace(value, text)).chain(declared.map(|t| replace(t, t.text()))).collect()
}

const ORDER: &str = "public,private,protected,internal,file,static,extern,new,virtual,abstract,sealed,override,readonly,unsafe,required,volatile,async";

fn modifier_order<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let configured = ctx.option("csharp_preferred_modifier_order").unwrap_or(ORDER).to_string();
    let order: Vec<&str> = configured.split(',').map(str::trim).collect();
    let modifiers: Vec<Node<'a>> = node.modifiers().collect();
    let rank = |n: &Node<'a>| order.iter().position(|o| *o == n.text());
    let ranks: Vec<usize> = modifiers.iter().filter_map(rank).collect();
    // `partial` always comes last and unknown modifiers stay put.
    let known_count = ranks.len() + modifiers.iter().filter(|m| m.text() == "partial").count();
    if !ranks.is_sorted() && known_count == modifiers.len() {
        let mut sorted: Vec<&'a str> = modifiers.iter().filter(|m| rank(m).is_some()).map(|m| m.text()).collect();
        sorted.sort_by_key(|t| order.iter().position(|o| o == t));
        let known = modifiers.iter().filter(|m| rank(m).is_some());
        let edits = known.zip(sorted).map(|(m, t)| replace(*m, t)).collect();
        ctx.report_fix("IDE0036", modifiers[0], "Put the modifiers in the usual order", Safety::Safe, edits);
    }

    const RORDER: &str = "public,private,protected,internal,file,static,extern,new,virtual,abstract,sealed,readonly,override,unsafe,required,volatile,async";
    let rorder: Vec<&str> = RORDER.split(',').collect();
    let rrank = |n: &Node<'a>| rorder.iter().position(|o| *o == n.text());
    let rranks: Vec<usize> = modifiers.iter().filter_map(rrank).collect();
    if !rranks.is_sorted() && rranks.len() + modifiers.iter().filter(|m| m.text() == "partial").count() == modifiers.len() {
        let mut sorted: Vec<&'a str> = modifiers.iter().filter(|m| rrank(m).is_some()).map(|m| m.text()).collect();
        sorted.sort_by_key(|t| rorder.iter().position(|o| o == t));
        // Two rules with different orders would undo each other's fix forever.
        let agreed = !ctx.enabled("IDE0036") || sorted.iter().filter_map(|t| order.iter().position(|o| o == t)).is_sorted();
        let edits = modifiers.iter().filter(|m| rrank(m).is_some() && agreed).zip(sorted).map(|(m, t)| replace(*m, t)).collect();
        ctx.report_fix("ArrangeModifiersOrder", modifiers[0], "Inconsistent modifiers declaration order", Safety::Safe, edits);
    }
}

fn accessibility<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, name: Node<'a>, implied: &str) {
    if ctx.option("dotnet_style_require_accessibility_modifiers").is_some_and(|v| v == "never" || v == "omit_if_default") {
        return;
    }
    if !node.modifiers().any(|m| matches!(m.text(), "public" | "private" | "protected" | "internal" | "file" | "partial")) {
        let at = node.modifiers().next().or_else(|| node.children().find(|c| !c.is(Kind::AttributeList))).unwrap_or(node).start();
        ctx.report_fix("IDE0040", name, format!("Say that `{}` is {implied}", name.text()), Safety::Safe, vec![insert(at, format!("{implied} "))]);
    }
}

fn type_modifiers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    modifier_order(ctx, node);
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.container.is_none_or(|c| !c.is_interface()) {
        let explicit = node.modifiers().any(|m| matches!(m.text(), "public" | "private" | "protected" | "internal" | "file"));
        let omit = ctx.option("dotnet_style_require_accessibility_modifiers").is_some_and(|v| v == "never" || v == "omit_if_default");
        accessibility(ctx, node, name, if t.container.is_some() { "private" } else { "internal" });
        if !explicit && !omit {
            let implied = if t.container.is_some() { "private" } else { "internal" };
            let id = if t.container.is_some() { "ArrangeTypeMemberModifiers" } else { "ArrangeTypeModifiers" };
            let first = node.modifiers().next().or_else(|| node.children().find(|c| !c.is(Kind::AttributeList))).unwrap_or(node);
            let message = format!("Inconsistent modifiers style: missing '{implied}' modifier");
            ctx.report_fix(id, name, message, Safety::Safe, vec![replace(first, format!("{implied} {}", first.text()))]);
        }
    }
}

fn member_modifiers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    modifier_order(ctx, node);
    let declarator = node.find(Kind::VariableDeclaration).and_then(|v| v.find(Kind::VariableDeclarator));
    let Some(m) = ctx.model.member_at(declarator.unwrap_or(node)) else { return };
    let static_constructor = m.kind == MemberKind::StaticConstructor;
    if m.container.is_interface() {
        if let (Some(p), Some(name)) = (node.modifiers().find(|x| x.text() == "public"), node.name()) {
            ctx.report_fix(
                "IDE0040",
                name,
                "Interface members are public already",
                Safety::Safe,
                vec![delete(p.start()..p.next_leaf().map_or(p.end(), Node::start))],
            );
        }
        return;
    }
    if m.explicit_interface.is_some() || static_constructor || node.ancestor(Kind::ExtensionDeclaration).is_some() {
        return;
    }
    if let Some(name) = declarator.unwrap_or(node).name().or_else(|| node.find(Kind::This)) {
        accessibility(ctx, node, name, "private");
    }
}

fn inferred_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::Argument) && node.parent_kind() != Kind::TupleExpression {
        return;
    }
    let key = if node.is(Kind::Argument) { "dotnet_style_prefer_inferred_tuple_names" } else { "dotnet_style_prefer_inferred_anonymous_type_member_names" };
    let (Some(name), Some(e)) = (node.name(), node.expr()) else { return };
    let inferred = match e.kind() {
        Kind::Identifier => Some(e),
        Kind::MemberAccessExpression => e.name(),
        _ => None,
    };
    if inferred.is_some_and(|i| i.text() == name.text()) && prefers(ctx, key, true) {
        let edits = vec![delete(name.start()..e.start())];
        ctx.report_fix("IDE0037", name, "The name is inferred from the value", Safety::Safe, edits.clone());
        if node.is(Kind::AnonymousObjectMember) {
            let end = node.find(Kind::Eq).map_or(name.end(), Node::end);
            ctx.report_fix("RedundantAnonymousTypePropertyName", name.start()..end, "The name is inferred from the value", Safety::Safe, edits);
        }
    }
}

fn local_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(name), Some(value), Some(local)) = (node.name(), node.child(Field::Value), ctx.model.declared(node)) else { return };
    let single = node.parent().is_some_and(|d| d.parent_kind() == Kind::LocalDeclarationStatement && d.find_all(Kind::VariableDeclarator).count() == 1);
    let expression = local.ty.is_named("System.Linq.Expressions", "Expression", 1);
    if !value.kind().is_lambda() || !single || expression || !local.ty.is_delegate() || !prefers(ctx, "csharp_style_prefer_local_over_anonymous_function", true)
    {
        return;
    }
    let reassigned = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && access_of(access_expression(n)) != Use::Read);
    if !reassigned {
        let inferred = node.parent().and_then(Node::ty).is_some_and(|t| t.text() == "var");
        for id in ["IDE0039", "ConvertToLocalFunction"].into_iter().take(if inferred { 1 } else { 2 }) {
            let uses: Vec<Node<'a>> =
                ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && *n != name).map(|(n, _)| n).collect();
            let parts = node.parent().and_then(|d| Some((d.parent()?, d.ty()?))).filter(|_| !inferred);
            let edits = parts.map_or(vec![], |(statement, ty)| cslint_rules_base::edits::local_function(ctx, statement, local.name, ty, value, &uses));
            ctx.report_fix(id, name, format!("`{}` can be a local function", local.name), Safety::Safe, edits);
        }
    }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr() else { return };
    let name = callee.name().unwrap_or(callee);
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    if name.text() == "ReferenceEquals" && args.len() == 2 && ctx.model.call(node).is_some_and(|m| m.container.special == Special::Object) {
        let other = if args[1].is(Kind::NullLiteral) { Some(args[0]) } else { args[0].is(Kind::NullLiteral).then_some(args[1]) };
        if let Some(o) =
            other.filter(|_| !ctx.in_expression_tree(node) && prefers(ctx, "dotnet_style_prefer_is_null_check_over_reference_equality_method", true))
        {
            let whole = node.outer_paren();
            let negated = whole.parent().filter(|p| p.is(Kind::PrefixUnaryExpression) && p.op() == "!");
            let edit = replace(negated.unwrap_or(node), format!("{} is {}null", o.text(), if negated.is_some() { "not " } else { "" }));
            let ty = ctx.model.ty(o);
            // `is null` does not compile for a type that cannot be null.
            let nullable = !ty.is_value_type() || ty.nullable_underlying().is_some();
            let simple = nullable && o.is_any(&[Kind::Identifier, Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::This]);
            ctx.report_fix("IDE0041", name, "`is null` says this directly", Safety::Safe, if simple { vec![edit] } else { vec![] });
        }
        return;
    }
    let hole = node.parent().filter(|p| p.is(Kind::Interpolation));
    if name.text() == "ToString" && hole.is_some() && prefers(ctx, "dotnet_style_prefer_simplified_interpolation", true) {
        let format = match args[..] {
            [] => Some(String::new()),
            [f] if f.is(Kind::StringLiteral) && !f.text().contains(['{', '}', '\\']) => Some(format!(":{}", f.text().trim_matches('"'))),
            _ => None,
        };
        if let (Some(f), Some(receiver)) = (format.filter(|_| hole.is_some_and(|h| !h.has(Kind::InterpolationFormat))), callee.expr()) {
            ctx.report_fix(
                "IDE0071",
                receiver.end()..node.end(),
                "Interpolation formats the value itself",
                Safety::Safe,
                vec![Edit { range: receiver.end()..node.end(), text: f }],
            );
        }
    }
    const REDUCIBLE: &[&str] = &["Any", "First", "FirstOrDefault", "Last", "LastOrDefault", "Single", "SingleOrDefault", "Count"];
    if args.is_empty() && REDUCIBLE.contains(&name.text()) {
        let inner = callee.expr().filter(|i| i.is(Kind::InvocationExpression));
        let linq = |n: Node<'a>| ctx.model.call(n).is_some_and(|m| m.container.name == "Enumerable" && m.container.namespace == "System.Linq");
        let filter = inner.filter(|i| linq(node) && linq(*i) && i.args().count() == 1 && i.expr().and_then(Node::name).is_some_and(|n| n.text() == "Where"));
        let indexed = filter.and_then(|f| f.args().next()).and_then(Node::expr).is_some_and(|l| l.params().count() > 1);
        if let Some(f) = filter.filter(|_| !indexed) {
            let edits = f
                .expr()
                .and_then(Node::name)
                .zip(f.child(Field::Arguments))
                .map(|(w, a)| vec![replace(w, name.text()), delete(a.end()..node.end())])
                .unwrap_or_default();
            ctx.report_fix("IDE0120", node, format!("`{}` takes the condition directly", name.text()), Safety::Safe, edits);
        }
    }
}

/// A lambda with one parameter and an expression for a body.
fn simple_lambda<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let node = node.unparen();
    let mut params = node.params();
    let (param, None) = (params.next()?, params.next()) else { return None };
    let body = node.body().filter(|b| node.is(Kind::LambdaExpression) && !b.is(Kind::Block))?;
    Some((param, body))
}

fn is_lambda_param<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, param: Node<'a>) -> bool {
    ctx.model.local(node).is_some_and(|l| Some(l) == ctx.model.declared(param))
}

/// `source.Where(x => x is T).Cast<T>()` and its `Select(x => (T)x)` form.
fn linq_type_check<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.in_expression_tree(node) {
        return;
    }
    let linq = |n: Node<'a>, name: &str| {
        ctx.model.call(n).is_some_and(|m| m.name == name && m.container.namespace == "System.Linq" && m.container.name == "Enumerable")
    };
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let Some(outer_name) = callee.name() else { return };
    let Some(inner_call) = callee.expr().filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let target = match outer_name.name().unwrap_or(outer_name).text() {
        "Cast" if linq(node, "Cast") && node.args().next().is_none() => outer_name.find(Kind::TypeArgumentList).and_then(Node::first_named).unwrap_or(node),
        "Select" if linq(node, "Select") => {
            let mut args = node.args().filter_map(Node::expr);
            let (Some(arg), None) = (args.next(), args.next()) else { return };
            let Some((param, body)) = simple_lambda(arg) else { return };
            let body = body.unparen();
            if !body.is(Kind::CastExpression) || !body.expr().is_some_and(|e| is_lambda_param(ctx, e.unparen(), param)) {
                return;
            }
            let Some(ty) = body.ty() else { return };
            ty
        }
        _ => return,
    };
    if target == node || !linq(inner_call, "Where") {
        return;
    }
    let Some(where_callee) = inner_call.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let Some(seq) = where_callee.expr() else { return };
    let mut preds = inner_call.args().filter_map(Node::expr);
    let (Some(predicate), None) = (preds.next(), preds.next()) else { return };
    let Some((param, body)) = simple_lambda(predicate) else { return };
    let body = body.unparen();
    let pattern_type = if body.is(Kind::IsExpression) {
        body.ty()
    } else if body.is(Kind::IsPatternExpression) {
        body.child(Field::Pattern).filter(|p| p.is(Kind::TypePattern)).and_then(|p| p.ty().or_else(|| p.first_named()))
    } else {
        None
    };
    let Some(pattern_type) = pattern_type else { return };
    let Some(tested) = body.expr() else { return };
    if !is_lambda_param(ctx, tested.unparen(), param) {
        return;
    }
    let (from, to) = (ctx.model.ty(pattern_type), ctx.model.ty(target));
    if !from.is_known() || from.has_error() || !to.is_known() || to.has_error() || from.is_type_param() || from != to {
        return;
    }
    let edits = if to.is_reference_type() { vec![replace(node, format!("{}.OfType<{}>()", seq.text(), target.text()))] } else { vec![] };
    let message = format!("`OfType<{}>` checks the type and keeps only matching elements", target.text());
    ctx.report_fix("IDE0121", node, message, Safety::Safe, edits);
}

fn lambda_mark<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        Kind::AnonymousMethodExpression => node.find(Kind::KwDelegate),
        Kind::LambdaExpression => node.body().and_then(Node::prev_leaf),
        _ => None,
    }
}

fn static_anonymous_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.has_modifier("static") || !ctx.project.info.lang_version.at_least(9) || ctx.in_expression_tree(node) {
        return;
    }
    // Only functions whose signature is already pinned by C# 10 syntax, so ordinary lambdas stay untouched.
    let attributed = node.children().any(|c| c.is(Kind::AttributeList));
    let typed = node.is(Kind::LambdaExpression) && node.ty().is_some();
    if !(attributed || typed) || captures(ctx, node) {
        return;
    }
    let Some(at) = lambda_mark(node) else { return };
    let start = node.modifiers().next().or_else(|| node.children().find(|c| !c.is(Kind::AttributeList))).unwrap_or(node).start();
    ctx.report_fix("IDE0320", at, "Nothing from outside is used in this anonymous function", Safety::Safe, vec![insert(start, "static ")]);
}

/// `(object)x == null` avoids overloaded operators, as `is null` does.
fn object_null_test<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.in_expression_tree(node) || !ctx.project.info.lang_version.at_least(7) {
        return;
    }
    let Some((tested, is_null)) = null_test(ctx, node) else { return };
    let to_object = tested.is(Kind::CastExpression) && tested.ty().is_some_and(|t| ctx.model.ty(t).is(Special::Object));
    if let Some(e) = tested.expr().filter(|_| to_object && prefers(ctx, "dotnet_style_prefer_is_null_check_over_reference_equality_method", true)) {
        let negatable = is_null || ctx.project.info.lang_version.at_least(9);
        let edits = if negatable { vec![replace(node, format!("{} is {}null", e.text(), if is_null { "" } else { "not " }))] } else { vec![] };
        ctx.report_fix("IDE0041", node, "`is null` says this directly", Safety::Safe, edits);
    }
}

/// The conditional expression with the values of two `return` statements or assignments.
fn conditional<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, then: Node<'a>, other: Node<'a>) -> Option<String> {
    let value = |s: Node<'a>| s.expr().and_then(|e| if s.is(Kind::ExpressionStatement) { e.right() } else { Some(e) });
    let (condition, a, b) = (node.condition()?, value(then)?, value(other)?);
    let throws = |s: Node<'a>| s.is(Kind::ThrowStatement);
    let typed: Vec<Node<'a>> = [(then, a), (other, b)].into_iter().filter(|(s, _)| !throws(*s)).map(|(_, v)| v).collect();
    if !one_type(ctx, &typed) || a.is(Kind::RefExpression) || b.is(Kind::RefExpression) || throws(then) && throws(other) {
        return None;
    }
    let text = |s: Node<'a>, v: Node<'a>| if throws(s) { format!("throw {}", v.text()) } else { operand(v) };
    Some(format!("{} ? {} : {}", operand(condition), text(then, a), text(other, b)))
}

fn if_to_conditional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let sole = |b: Node<'a>| {
        let mut s = b;
        while s.is(Kind::Block) {
            let mut inner = s.named();
            s = inner.next()?;
            if inner.next().is_some() {
                return None;
            }
        }
        Some(s)
    };
    let Some(then) = node.child(Field::Consequence).and_then(sole) else { return };
    let alternative = node.child(Field::Alternative);
    let other = match alternative {
        Some(e) => e.body().and_then(sole),
        None => node.next_named(),
    };
    let Some(other) = other else { return };
    let keyword = node.find(Kind::KwIf).unwrap_or(node);
    let value = |s: Node<'a>| s.expr().filter(|e| !e.is(Kind::RefExpression));
    let throws = then.is(Kind::ThrowStatement) || other.is(Kind::ThrowStatement);
    if then.is(Kind::ReturnStatement) && other.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement]) || throws && other.is(Kind::ReturnStatement) {
        let ok = value(then).is_some() && value(other).is_some();
        if ok && prefers(ctx, "dotnet_style_prefer_conditional_expression_over_return", true) {
            let edits =
                conditional(ctx, node, then, other).map(|v| vec![Edit { range: node.start()..other.end().max(node.end()), text: format!("return {v};") }]);
            ctx.report_fix("IDE0046", keyword, "One `return` with a conditional says the same", Safety::Safe, edits.unwrap_or_default());
        }
    } else if alternative.is_some() && then.is(Kind::ExpressionStatement) && other.is(Kind::ExpressionStatement) {
        let target = |s: Node<'a>| s.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=").and_then(Node::left);
        let same = target(then).zip(target(other)).is_some_and(|(a, b)| a.same_code(b));
        if same && prefers(ctx, "dotnet_style_prefer_conditional_expression_over_assignment", true) {
            let edits = conditional(ctx, node, then, other).map(|v| vec![replace(node, format!("{} = {v};", target(then).map_or("", Node::text)))]);
            ctx.report_fix("IDE0045", keyword, "One assignment with a conditional says the same", Safety::Safe, edits.unwrap_or_default());
        }
    }
}

/// Precedence and option group of a binary operator.
pub fn precedence<'a>(node: Node<'a>) -> Option<(u8, u8)> {
    Some(match node.kind() {
        Kind::IsExpression | Kind::IsPatternExpression => (10, 2),
        Kind::BinaryExpression => match node.op() {
            "??" => (3, 3),
            "||" => (4, 3),
            "&&" => (5, 3),
            "|" => (6, 1),
            "^" => (7, 1),
            "&" => (8, 1),
            "==" | "!=" => (9, 2),
            "<" | ">" | "<=" | ">=" => (10, 2),
            "<<" | ">>" | ">>>" => (11, 1),
            "+" | "-" => (12, 1),
            _ => (13, 1),
        },
        _ => return None,
    })
}

fn clarifying_parentheses<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(((own, group), (outer, parent_group))) = precedence(node).zip(node.parent().and_then(precedence)) else { return };
    let key = [
        "dotnet_style_parentheses_in_arithmetic_binary_operators",
        "dotnet_style_parentheses_in_relational_binary_operators",
        "dotnet_style_parentheses_in_other_binary_operators",
    ][usize::from(group) - 1];
    if own == outer || group != parent_group || ctx.option(key).is_some_and(|v| v == "never_if_unnecessary") {
        return;
    }
    let at = node.operator().or_else(|| node.find(Kind::KwIs)).unwrap_or(node);
    let edits = if ctx.option(key).is_some() { vec![insert(node.start(), "("), insert(node.end(), ")")] } else { vec![] };
    ctx.report_fix("IDE0048", at, "Parentheses make the order clear", Safety::Safe, edits);
}

fn private_members<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let reflective =
        !m.attributes().is_empty() || m.container.attribute("StructLayoutAttribute").is_some() || m.container.attribute("InlineArrayAttribute").is_some();
    if m.access != Access::Private
        || m.explicit_interface.is_some()
        || reflective
        || m.flags.any(Flags::EXTERN | Flags::PARTIAL)
        || m.name == "Main"
        || ctx.usage.may_mean(m.name)
    {
        return;
    }
    let u = ctx.usage.member(m);
    if u.reads + u.writes == 0 && node.child(Field::Value).is_none_or(|_| m.is_field()) {
        let edits = if m.kind == MemberKind::Method { vec![delete(whole_lines(node))] } else { vec![] };
        ctx.report_fix("IDE0051", name, format!("Nothing uses `{}`", m.name), Safety::Suggestion, edits);
        return;
    }
    if m.is_method() || u.by_ref || m.container.decls.get().is_some_and(|d| d.len() > 1) {
        return;
    }
    // `x++;` and `x += 1;` read the old value only to replace it.
    let read = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(m)).any(|(n, _)| {
        let whole = access_expression(n);
        match access_of(whole) {
            Use::Write => false,
            Use::ReadWrite => !whole.parent().is_some_and(|p| p.parent_kind() == Kind::ExpressionStatement),
            _ => true,
        }
    });
    if !read {
        ctx.report("IDE0052", name, format!("`{}` is assigned but nothing reads it", m.name));
    }
}

fn index_from_end<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut args = node.args().filter_map(Node::expr);
    let (Some(receiver), Some(index), None) = (node.expr(), args.next(), args.next()) else { return };
    if !index.is(Kind::BinaryExpression) || index.op() != "-" || !ctx.project.info.lang_version.at_least(8) {
        return;
    }
    let (Some(l), Some(r)) = (index.left(), index.right()) else { return };
    let receiver_ty = ctx.model.ty(receiver);
    let length = l.is(Kind::MemberAccessExpression)
        && l.name().is_some_and(|n| matches!(n.text(), "Length" | "Count"))
        && l.expr().is_some_and(|e| e.same_code(receiver));
    // Types without an `Index` indexer still work through `Length` and an `int` indexer.
    let indexable = receiver_ty.element().is_some() || receiver_ty.def().is_some_and(|d| !d.is_interface());
    if length && indexable && !ctx.in_expression_tree(node) && prefers(ctx, "csharp_style_prefer_index_operator", true) && ctx.project.has_type("System.Index")
    {
        let text = if r.is_any(&[Kind::IntegerLiteral, Kind::Identifier]) { format!("^{}", r.text()) } else { format!("^({})", r.text()) };
        for id in ["IDE0056", "UseIndexFromEndExpression"] {
            ctx.report_fix(id, index, "Index from the end with `^`", Safety::Safe, vec![replace(index, text.as_str())]);
        }
    }
}

fn substring<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [start] = args[..] else { return };
    let called = ctx.model.call(node).is_some_and(|m| m.is("System", "String", "Substring"));
    let (Some(callee), true) = (node.expr().filter(|c| c.is(Kind::MemberAccessExpression)), called && !ctx.in_expression_tree(node)) else { return };
    if let (Some(e), Some(name)) = (callee.expr(), callee.name()) {
        if ctx.project.info.lang_version.at_least(8) && ctx.project.has_type("System.Range") && prefers(ctx, "csharp_style_prefer_range_operator", true) {
            let text = cslint_rules_base::edits::receiver(start);
            let edits = if cslint_rules_base::netquality::is_discarded(ctx, node) {
                vec![]
            } else {
                vec![Edit { range: e.end()..node.end(), text: format!("[{text}..]") }]
            };
            ctx.report_fix("IDE0057", name.start()..node.end(), "Take the rest with a range", Safety::Safe, edits);
        }
    }
}

fn ignored_value<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr() else { return };
    if !e.is_any(&[Kind::InvocationExpression, Kind::AwaitExpression, Kind::ObjectCreationExpression, Kind::ConditionalAccessExpression])
        || ctx.option("csharp_style_unused_value_expression_statement_preference") == Some("none")
    {
        return;
    }
    let ty = ctx.model.ty(e);
    if ty.is_known() && !ty.is_void() && !ty.has_error() && !ty.is_dynamic() {
        ctx.report_fix(
            "IDE0058",
            node,
            "The result is ignored; assign it to `_` if that is intended",
            Safety::Safe,
            if ctx.option("csharp_style_unused_value_expression_statement_preference").is_some_and(|v| v.starts_with("unused")) {
                vec![]
            } else {
                vec![insert(node.start(), "_ = ")]
            },
        );
    }
}

/// Removes the value a variable starts with, or the variable when nothing else mentions it.
fn unread_start<'a>(ctx: &Ctx<'a, '_>, declarator: Node<'a>) -> Option<Edit> {
    let (local, value) = (ctx.model.declared(declarator)?, declarator.child(Field::Value)?);
    let list = declarator.parent()?;
    let statement = list.parent().filter(|s| s.is(Kind::LocalDeclarationStatement) && s.parent_kind() == Kind::Block && !s.has_modifier("const"))?;
    if list.find_all(Kind::VariableDeclarator).count() > 1 || ctx.model.constant(value).is_none() && ctx.model.local(value).is_none() {
        return None;
    }
    let mentioned = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(n) != declarator.name());
    if !mentioned {
        return Some(delete(whole_lines(statement)));
    }
    list.ty().filter(|t| t.text() != "var" && !local.ty.is_error()).and(declarator.name()).map(|n| delete(n.end()..value.end()))
}

fn unread_values<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let live = flow::liveness(ctx.model);
    for write in &live.dead {
        let at = if write.is(Kind::VariableDeclarator) { write.name() } else { write.left().or_else(|| write.expr()) };
        let using = write.parent().and_then(Node::parent).is_some_and(|s| s.has(Kind::KwUsing) || s.is(Kind::UsingStatement));
        if let Some(at) = at.filter(|a| !a.text().starts_with('_') && !using) {
            let value = write.right().filter(|_| write.is(Kind::AssignmentExpression) && write.op() == "=");
            let statement = write.parent().filter(|s| s.is(Kind::ExpressionStatement) && s.parent_kind() == Kind::Block);
            let plain = value.is_some_and(|v| ctx.model.constant(v).is_some() || ctx.model.local(v).is_some());
            let edits = statement.filter(|_| plain).map(|s| delete(whole_lines(s))).or_else(|| unread_start(ctx, *write)).into_iter().collect();
            ctx.report_fix("IDE0059", at, format!("Nothing reads this value of `{}`", at.text()), Safety::Suggestion, edits);
        }
    }
    for e in live.dead_out.iter().filter_map(|a| a.expr()) {
        ctx.report("IDE0059", e, format!("Nothing reads this value of `{}`", e.text()));
    }
}

/// The delegate fixes the signature, so a parameter only stands out when the lambda ignores all of them.
fn unused_lambda_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, body: Node<'a>) {
    let names: Vec<Node<'a>> = node.params().filter_map(|p| p.name().or(Some(p).filter(|p| p.is(Kind::Identifier)))).collect();
    let used = |n: &Node<'a>| body.walk().any(|x| x.is(Kind::Identifier) && x.text() == n.text());
    if names.iter().any(|n| n.text() == "_" || used(n)) {
        return;
    }
    for n in names {
        ctx.report("UnusedParameter.Local", n, format!("Nothing uses the parameter `{}`", n.text()));
    }
}

fn unused_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
    if node.is_any(&[Kind::LambdaExpression, Kind::AnonymousMethodExpression]) {
        unused_lambda_parameters(ctx, node, body);
        return;
    }
    let m: Option<MemberRef<'a>> = ctx.model.member_at(node);
    if let Some(m) = m {
        let contract = m.container.is_interface()
            || m.is_override()
            || m.flags.has(Flags::ABSTRACT)
            || m.flags.has(Flags::PARTIAL)
            || m.explicit_interface.is_some()
            || !ctx.project.implemented(m).is_empty()
            || m.attributes().iter().any(|a| !super::solution::is_harmless(a))
            // Source generators call it with whatever it asks for.
            || super::unity::is_generated_from(ctx, m.container)
            || m.name == "Main"
            || m.container.attributes().iter().any(|a| a.ty.def().is_some_and(|d| d.name == "InterpolatedStringHandlerAttribute"))
            || m.kind == MemberKind::Constructor
                && m.params.len() == 2
                && m.params[0].ty.is_named("System.Runtime.Serialization", "SerializationInfo", 0)
                && m.params[1].ty.is_named("System.Runtime.Serialization", "StreamingContext", 0);
        let handler =
            m.params.len() == 2 && m.params[0].ty.is(Special::Object) && ctx.project.base_chain(m.params[1].ty).any(|b| b.is_named("System", "EventArgs", 0));
        let limited = ctx.option("dotnet_code_quality_unused_parameters") == Some("non_public") && m.is_externally_visible();
        if contract || handler || limited {
            return;
        }
        // A signature required by a delegate is not a choice.
        let as_value = ctx.model.nodes().any(|(n, i)| {
            i.sym == Sym::Member(m) && n.is_any(&[Kind::Identifier, Kind::GenericName]) && {
                let whole = access_expression(n);
                !whole.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(whole)) && !m.decl.is_some_and(|d| d.name() == Some(n))
            }
        });
        if as_value && m.kind == MemberKind::Method {
            return;
        }
    }
    // Bodies that only throw are not written yet.
    if sole_expression(body).is_some_and(|e| e.parent_kind() == Kind::ThrowStatement) || body.expr().is_some_and(|e| e.is(Kind::ThrowExpression)) {
        return;
    }
    for p in node.params() {
        let (Some(name), Some(local)) = (p.name(), ctx.model.declared(p)) else { continue };
        let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n != name);
        // `[CallerArgumentExpression("p")]` on a later parameter needs this one.
        let quoted = format!("\"{}\"", name.text());
        let captured_by_name = node.params().any(|o| o.find_all(Kind::AttributeList).any(|l| l.text().contains(&quoted)));
        let named_by_underscores = node.is(Kind::LocalFunctionStatement) && name.text().chars().all(|c| c == '_');
        if !used && (!name.text().starts_with('_') || named_by_underscores) && !captured_by_name {
            // The SDK takes any attribute as a sign that something else looks at the signature.
            let marked = p.has(Kind::AttributeList);
            if !marked && m.is_none_or(|m| m.attributes().is_empty()) {
                ctx.report("IDE0060", name, format!("Nothing uses the parameter `{}`", name.text()));
            }
            let attributes = m.and_then(|m| m.params.iter().find(|x| x.decl == Some(p))).map_or(&[][..], |x| x.attributes);
            if marked && (attributes.is_empty() || attributes.iter().any(|a| !super::solution::is_harmless(a))) {
                continue;
            }
            let private = m.is_none_or(|m| m.access == Access::Private || m.kind == MemberKind::Constructor);
            let id = if private { "UnusedParameter.Local" } else { "UnusedParameter.Global" };
            ctx.report(id, name, format!("Nothing uses the parameter `{}`", name.text()));
        }
    }
}

fn static_local_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.has_modifier("static") || !ctx.project.info.lang_version.at_least(8) || !prefers(ctx, "csharp_prefer_static_local_function", true) {
        return;
    }
    if let Some(name) = node.name().filter(|_| !captures(ctx, node)) {
        let at = node.modifiers().next().or_else(|| node.ty()).unwrap_or(node).start();
        for id in ["IDE0062", "LocalFunctionCanBeMadeStatic"] {
            let message = format!("`{}` captures nothing and can be static", name.text());
            ctx.report_fix(id, name, message, Safety::Safe, vec![insert(at, "static ")]);
        }
    }
}

fn is_nameof<'a>(n: Node<'a>) -> bool {
    n.is(Kind::InvocationExpression) && n.expr().is_some_and(|e| e.text() == "nameof")
}

/// Whether a local function or lambda uses variables, `this` or non-static functions from outside.
pub fn captures<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let named_only = |n: Node<'a>| n.ancestors().take_while(|a| *a != node).any(is_nameof);
    node.descendants().any(|n| n.is_any(&[Kind::This, Kind::Base]))
        || ctx.model.nodes().filter(|(n, _)| node.contains(*n) && !named_only(*n)).any(|(n, i)| match i.sym {
            Sym::Local(l) => !node.contains(l.decl) && l.kind != LocalKind::Const,
            Sym::Member(m) => match m.decl.filter(|d| d.is(Kind::LocalFunctionStatement)) {
                Some(d) => d != node && !node.contains(d) && !d.has_modifier("static"),
                None => {
                    !m.is_static()
                        && m.kind != MemberKind::Constructor
                        && n.is_any(&[Kind::Identifier, Kind::GenericName])
                        && access_expression(n) == n
                        && !n.parent().is_some_and(|p| p.is(Kind::Subpattern) || p.parent_kind() == Kind::InitializerExpression)
                }
            },
            _ => n.is_any(&[Kind::This, Kind::Base]) || i.ty.is_error(),
        })
}

/// Whether the variable is used, but only as `nameof(x)`.
pub fn is_captured_name_only<'a>(ctx: &Ctx<'a, '_>, local: cslint_lint::semantic::bind::LocalRef<'a>) -> bool {
    let own = local.decl.name();
    let mut uses = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != own && *n != local.decl).peekable();
    uses.peek().is_some() && uses.all(|(n, _)| n.ancestors().any(is_nameof))
}

fn simple_using<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let declares = node.has(Kind::VariableDeclaration);
    let last = node.parent().is_some_and(|p| p.is(Kind::Block)) && node.next_named().is_none();
    if declares && last && ctx.project.info.lang_version.at_least(8) && prefers(ctx, "csharp_prefer_simple_using_statement", true) {
        let at = node.find(Kind::KwUsing).unwrap_or(node);
        // No fix: the variable would live until the end of the enclosing block, and its name could clash there.
        ctx.report("IDE0063", at, "A `using` declaration avoids the nesting");
    }
}

fn using_placement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let inside = node.ancestors().any(|a| a.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration]));
    let outside = ctx.option("csharp_using_directive_placement") != Some("inside_namespace");
    let nested = ctx.file.root().descendants().any(|n| n.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration]));
    if inside && outside || !inside && !outside && nested && !node.has(Kind::KwGlobal) {
        let ns: Vec<Node<'a>> = ctx.file.root().named().filter(|n| n.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration])).collect();
        let line = ctx.file.line_range(node.line());
        let line_text = ctx.file.slice(line.clone());
        // Names that only resolve inside of the namespace, and namespaces after the first, have to stay.
        let whole = node.ty().is_some_and(|t| matches!(ctx.model.sym(t), Sym::Namespace(n) if n == t.text())) && !node.has(Kind::Eq);
        let late = node.ancestors().any(|a| {
            a.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration]) && a.prev_named().is_some_and(|p| !p.is(Kind::UsingDirective))
        });
        let single = if !whole || late {
            None
        } else if inside {
            node.ancestor(Kind::NamespaceDeclaration).or_else(|| node.ancestor(Kind::FileScopedNamespaceDeclaration))
        } else {
            ns.first().copied().filter(|_| ns.len() == 1)
        };
        let edits: Vec<Edit> = if inside && outside && single.is_some() {
            let target = ctx.file.line_range(single.map_or(node.start(), |n| n.line())).start;
            vec![insert(target, format!("{}{}", ctx.file.indent_at(target), line_text.trim_start())), delete(whole_lines(node))]
        } else if let Some(ns) = single.filter(|_| !inside && !outside && nested) {
            let at = if ns.is(Kind::FileScopedNamespaceDeclaration) {
                ns.find(Kind::Semi).map_or(0, |s| ctx.file.line_range(s.line()).end)
            } else {
                ns.find(Kind::LBrace).map_or(0, |b| ctx.file.line_range(b.line()).end)
            };
            if at == 0 {
                vec![]
            } else {
                let ns_indent = single.map_or("", |n| ctx.file.indent_at(n.start()));
                let step = if ns_indent.starts_with('\t') { "\t" } else { "    " };
                vec![insert(at, format!("{ns_indent}{step}{}", line_text.trim_start())), delete(whole_lines(node))]
            }
        } else {
            vec![]
        };
        ctx.report_fix(
            "IDE0065",
            node,
            if outside { "Move this import out of the namespace" } else { "Move this import into the namespace" },
            Safety::Safe,
            edits,
        );
    }
}

fn compound_coalesce<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right().map(Node::unparen)) else { return };
    if node.op() == "="
        && r.is(Kind::BinaryExpression)
        && r.op() == "??"
        && r.left().is_some_and(|x| x.same_code(l))
        && l.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])
    {
        if let Some(d) = r.right().filter(|_| ctx.project.info.lang_version.at_least(8) && prefers(ctx, "dotnet_style_prefer_compound_assignment", true)) {
            ctx.report_fix("IDE0074", node, "Assign with `??=`", Safety::Safe, vec![replace(node, format!("{} ??= {}", l.text(), d.text()))]);
        }
    }
}

/// `x == 1 || x == 2` as `x is 1 or 2`.
fn joined_pattern<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Edit> {
    let op = node.op();
    if node.outer_paren().parent().is_some_and(|p| p.is(Kind::BinaryExpression) && p.op() == op) {
        return vec![];
    }
    let mut parts = Vec::new();
    let mut pending = vec![node];
    while let Some(n) = pending.pop() {
        let n = n.unparen();
        match (n.left(), n.right()) {
            (Some(l), Some(r)) if n.is(Kind::BinaryExpression) && n.op() == op => pending.extend([r, l]),
            (Some(l), Some(r)) if n.is(Kind::BinaryExpression) => parts.push((l, n.op(), r)),
            _ => return vec![],
        }
    }
    let Some((subject, ..)) = parts.first().copied() else { return vec![] };
    let mut tests = Vec::new();
    for (l, compare, r) in parts {
        if !l.same_code(subject) || ctx.model.constant(r).is_none() || ctx.model.ty(l).is_floating() {
            return vec![];
        }
        let value = r.text();
        tests.push(match compare {
            // Two different values at once never match, which patterns do not allow.
            "==" if op == "||" => value.to_string(),
            "!=" => format!("not {value}"),
            "<" | "<=" | ">" | ">=" => format!("{compare} {value}"),
            _ => return vec![],
        });
    }
    let word = if op == "||" { " or " } else { " and " };
    vec![replace_operation(node, &format!("{} is {}", subject.text(), tests.join(word)))]
}

fn patterns<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(9) || ctx.in_expression_tree(node) {
        return;
    }
    if node.is(Kind::PrefixUnaryExpression) {
        let Some(test) = node.expr().filter(|e| node.op() == "!" && e.is(Kind::ParenthesizedExpression)).map(Node::unparen) else { return };
        // `x is T name` declares a variable that `not` would not assign.
        let declares = test.descendants().any(|n| ctx.model.declared(n).is_some());
        if !test.is_any(&[Kind::IsExpression, Kind::IsPatternExpression]) || declares {
            return;
        }
        let Some(is) = test.find(Kind::KwIs) else { return };
        if prefers(ctx, "csharp_style_prefer_not_pattern", true) {
            let simple = test.is(Kind::IsExpression)
                || test.child(Field::Pattern).is_some_and(|p| p.is_any(&[Kind::ConstantPattern, Kind::TypePattern, Kind::RecursivePattern]));
            let edits = if simple { vec![delete(node.start()..test.start()), insert(is.end(), " not"), delete(test.end()..node.end())] } else { vec![] };
            ctx.report_fix("IDE0083", is, "Test with `is not`", Safety::Safe, edits);
        }
        if prefers(ctx, "csharp_style_prefer_pattern_matching", true) {
            ctx.report_fix("IDE0078", node, "A pattern says this directly", Safety::Safe, negated_test(node));
        }
        return;
    }
    if !matches!(node.op(), "||" | "&&") || !prefers(ctx, "csharp_style_prefer_pattern_matching", true) {
        return;
    }
    let part = |n: Node<'a>| {
        let n = n.unparen();
        let (l, r) = (n.left()?, n.right()?);
        let comparison = n.is(Kind::BinaryExpression) && matches!(n.op(), "==" | "!=" | "<" | ">" | "<=" | ">=") && ctx.model.member(n).is_none();
        (comparison && ctx.model.constant(r).is_some() && ctx.model.constant(l).is_none() && l.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]))
            .then_some((l, n.op()))
    };
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    // Only conditions that become one pattern as a whole are reported.
    let mut whole = node.outer_paren();
    while let Some(p) = whole.parent().filter(|p| p.is(Kind::BinaryExpression) && matches!(p.op(), "&&" | "||")) {
        if p.op() != node.op() {
            return;
        }
        whole = p.outer_paren();
    }
    // The nearest comparison to the left takes part in a longer chain.
    let nearest = if l.is(Kind::BinaryExpression) && l.op() == node.op() { l.right() } else { Some(l) };
    if let (Some((a, _)), Some((b, _))) = (nearest.and_then(part), part(r)) {
        if a.same_code(b) {
            ctx.report_fix("IDE0078", node, "A pattern says this directly", Safety::Safe, joined_pattern(ctx, node));
        }
    }
}

fn type_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(of) = node.expr().filter(|e| e.is(Kind::TypeofExpression) && node.name().is_some_and(|n| n.text() == "Name")) else { return };
    let Some(ty) = of.ty() else { return };
    let plain = ctx.model.ty(ty).def().is_some_and(|d| d.arity == 0 && d.special.keyword().is_none());
    if plain && ty.is_any(&[Kind::Identifier, Kind::QualifiedName]) {
        ctx.report_fix("IDE0082", node, "`nameof` gives the name at compile time", Safety::Safe, vec![replace(node, format!("nameof({})", ty.text()))]);
    }
}

fn namespace_style<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let scoped = ctx.option("csharp_style_namespace_declarations") == Some("file_scoped");
    let name = node.name().unwrap_or(node);
    if node.is(Kind::FileScopedNamespaceDeclaration) && !scoped {
        let start = node.first_leaf().start();
        let nl = ctx.file.newline();
        let trimmed = ctx.file.text.trim_end();
        let edits: Vec<Edit> = node
            .find(Kind::Semi)
            .filter(|_| node.last_leaf().end() <= trimmed.len() as u32)
            .map(|semi| vec![replace(semi, format!("{nl}{{")), insert(trimmed.len() as u32, format!("{nl}}}"))])
            .unwrap_or_default();
        // ReSharper prefers the other form, so only an explicit choice changes the file.
        let edits = if ctx.option("csharp_style_namespace_declarations") == Some("block_scoped") { edits } else { vec![] };
        ctx.report_fix("IDE0160", start..name.end(), "Use a block-scoped namespace", Safety::Safe, edits);
    } else if node.is(Kind::NamespaceDeclaration)
        && scoped
        && node.parent() == Some(ctx.file.root())
        && ctx.file.root().find_all(Kind::NamespaceDeclaration).count() == 1
    {
        ctx.report("IDE0161", name, "Use a file-scoped namespace");
    }
}

fn nested_property_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.child(Field::Pattern).filter(|p| p.is(Kind::RecursivePattern)) else { return };
    let clause = inner.find(Kind::PropertyPatternClause);
    let alone = clause.is_some_and(|c| c.find_all(Kind::Subpattern).count() == 1 && inner.named().count() == 1);
    if let Some(n) = node.name().filter(|_| alone && node.parent_kind() == Kind::PropertyPatternClause && ctx.project.info.lang_version.at_least(10)) {
        if prefers(ctx, "csharp_style_prefer_extended_property_pattern", true) {
            ctx.report_fix("IDE0170", n, "Name the nested property with a dot", Safety::Safe, cslint_rules_base::edits::dotted_pattern(node));
        }
    }
}

fn swap<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let declarators: Vec<Node<'a>> = node.descendants().filter(|n| n.is(Kind::VariableDeclarator)).collect();
    let [d] = declarators[..] else { return };
    let (Some(temp), Some(a)) = (d.name(), d.child(Field::Value)) else { return };
    let assignment = |s: Option<Node<'a>>| {
        s.filter(|s| s.is(Kind::ExpressionStatement))
            .and_then(Node::expr)
            .filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=")
            .and_then(|e| e.left().zip(e.right()))
    };
    let first = node.next_named();
    let second = first.and_then(Node::next_named);
    let (Some((x, b)), Some((y, t))) = (assignment(first), assignment(second)) else { return };
    let local = ctx.model.declared(d);
    // Tuples cannot hold spans or pointers.
    if local.is_none_or(|l| l.ty.is_pointer() || l.ty.has_error() || l.ty.def().is_some_and(|d| d.flags.has(Flags::REF_LIKE))) {
        return;
    }
    let uses = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && local.is_some_and(|l| i.sym == Sym::Local(l))).count();
    if x.same_code(a) && y.same_code(b) && t.text() == temp.text() && uses == 1 && prefers(ctx, "csharp_style_prefer_tuple_swap", true) {
        let end = second.map_or(node.end(), Node::end);
        let edit = Edit { range: node.start()..end, text: format!("({}, {}) = ({}, {});", a.text(), b.text(), b.text(), a.text()) };
        ctx.report_fix("IDE0180", node.first_leaf(), "Swap with a tuple", Safety::Safe, vec![edit.clone()]);
        ctx.report_fix("SwapViaDeconstruction", node.start()..end, "Swap with a tuple", Safety::Safe, vec![edit]);
    }
}

fn method_group<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let call = node.body().map(|b| if b.is(Kind::Block) { sole_expression(b).unwrap_or(b) } else { b }).filter(|b| b.is(Kind::InvocationExpression));
    let Some((call, callee)) = call.and_then(|c| c.expr().map(|e| (c, e))) else { return };
    let parameters: Vec<&str> = node.params().filter_map(Node::name).map(Node::text).collect();
    let arguments: Vec<&str> = call.args().filter(|a| a.named().count() == 1).filter_map(Node::expr).map(Node::text).collect();
    let Some(m) = ctx.model.call(call) else { return };
    // A delegate value only converts to its own delegate type, not to another delegate with the same shape.
    if ctx.model.local(callee).is_some() || ctx.model.ty(callee).is_delegate() {
        return;
    }
    // Evaluating the receiver once instead of on every call must not matter.
    let steady = callee.is(Kind::Identifier)
        || callee.is(Kind::MemberAccessExpression) && callee.expr().is_some_and(|r| r.is(Kind::This) || matches!(ctx.model.sym(r), Sym::Type(_)));
    let arg_types: Vec<Ty<'a>> = call.args().filter_map(Node::expr).map(|e| ctx.model.ty(e)).collect();
    let exact = m.params.len() == arguments.len()
        && arg_types.len() == arguments.len()
        && m.type_params.is_empty()
        && ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| {
            f.member.type_params.is_empty() && f.member.params.len() == arg_types.len() && f.member.params.iter().zip(&arg_types).all(|(p, t)| p.ty.same(*t))
        });
    let Some(invoke) = ctx.model.converted(node).def().and_then(|d| d.invoke()) else { return };
    let converts = m.ty.is_void() == invoke.ty.is_void();
    if steady
        && exact
        && converts
        && parameters == arguments
        && !node.has_modifier("async")
        && !ctx.in_expression_tree(call)
        && prefers(ctx, "csharp_style_prefer_method_group_conversion", true)
    {
        // `var f = Console.WriteLine;` could be any of the overloads.
        let inferred = node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.text() == "var");
        let edits = if inferred { vec![] } else { vec![replace(node, callee.text())] };
        ctx.report_fix("IDE0200", node.start()..call.start(), format!("Pass `{}` itself", m.name), Safety::Safe, edits);
    }
}

fn arrays<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(12) || ctx.option("dotnet_style_prefer_collection_expression").is_some_and(|v| v == "false" || v == "never") {
        return;
    }
    let bare = node.is(Kind::InitializerExpression);
    if bare && !matches!(node.parent_kind(), Kind::VariableDeclarator) {
        return;
    }
    let initializer = if bare { Some(node) } else { node.child(Field::Initializer).or_else(|| node.find(Kind::InitializerExpression)) };
    let ty = if bare {
        node.parent().and_then(Node::parent).and_then(Node::ty).map_or_else(|| Ty::error(ctx.project.world), |t| ctx.model.ty(t))
    } else {
        ctx.model.ty(node)
    };
    let (Some(element), Some(initializer)) = (ty.element(), initializer) else { return };
    let values: Vec<Node<'a>> = initializer.named().collect();
    let parent = node.parent();
    // A collection expression needs a target type.
    let targeted = match node.parent_kind() {
        Kind::VariableDeclarator => parent.and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.text() != "var" && ctx.model.ty(t).same(ty)),
        Kind::PropertyDeclaration | Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::AssignmentExpression => {
            ctx.model.converted(node).same(ty) || bare
        }
        _ => false,
    };
    if targeted && !values.iter().any(|v| v.is(Kind::InitializerExpression)) {
        let (open, close) = (initializer.first_leaf(), initializer.last_leaf());
        let mut edits = vec![Edit { range: node.start()..open.end(), text: "[".into() }, replace(close, "]")];
        if parent.and_then(Node::left).is_some_and(|l| l.text() == "_") {
            edits.clear();
        } else if initializer.is_single_line() {
            if let (Some(first), Some(last)) = (values.first(), values.last()) {
                edits = vec![Edit { range: node.start()..first.start(), text: "[".into() }, Edit { range: last.end()..close.end(), text: "]".into() }];
            }
        }
        ctx.report_fix("IDE0300", node.first_leaf(), "A collection expression says the same", Safety::Safe, edits);
    }
    let ascii = !values.is_empty() && values.iter().all(|v| ctx.model.constant(*v).and_then(Const::as_int).is_some_and(|c| (32..127).contains(&c)));
    if element.is(Special::Byte) && ascii && !bare && prefers(ctx, "csharp_style_prefer_utf8_string_literals", true) {
        let mut text = String::from("\"");
        for v in &values {
            let c = ctx.model.constant(*v).and_then(Const::as_int).and_then(|i| u8::try_from(i).ok()).unwrap_or(0);
            match c {
                b'"' => text.push_str("\\\""),
                b'\\' => text.push_str("\\\\"),
                _ => text.push(c as char),
            }
        }
        text.push_str("\"u8.ToArray()");
        ctx.report_fix("IDE0230", node.first_leaf(), "These bytes are text; use a UTF-8 literal", Safety::Safe, vec![replace(node, text)]);
    }
}

fn empty_collection<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let access = if node.is(Kind::InvocationExpression) {
        node.expr()
    } else {
        Some(node).filter(|n| !n.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(*n)))
    };
    let Some(name) = access.and_then(Node::name).filter(|n| cslint_lint::semantic::world::name_and_arity(*n).0 == "Empty") else { return };
    let known = ctx.model.call(node).or_else(|| ctx.model.member(node)).is_some_and(|m| {
        m.is_static()
            && (m.container.name == "Array" && m.container.namespace == "System"
                || m.container.name == "Enumerable"
                || m.container.namespace == "System.Collections.Immutable" && m.container.attribute("CollectionBuilderAttribute").is_some())
    });
    let targeted = match node.parent_kind() {
        Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::PropertyDeclaration => true,
        Kind::AssignmentExpression => node.parent().is_some_and(|p| !cslint_rules_base::netquality::is_discard_assignment(ctx, p)),
        Kind::VariableDeclarator => node.parent().and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.text() != "var"),
        _ => false,
    };
    if known
        && targeted
        && ctx.model.converted(node).same(ctx.model.ty(node))
        && ctx.project.info.lang_version.at_least(12)
        && ctx.option("dotnet_style_prefer_collection_expression").is_none_or(|v| v != "false" && v != "never")
    {
        // Older frameworks have these types without support for collection expressions.
        let immutable = ctx.model.ty(node).def().is_some_and(|d| d.namespace == "System.Collections.Immutable");
        let edits = if immutable && !cslint_rules_base::edits::one_target(ctx) { vec![] } else { typeless(node, "[]") };
        ctx.report_fix("IDE0301", name, "`[]` is the same empty collection", Safety::Safe, edits);
    }
}

/// A struct member that never changes the value it is called on.
fn readonly_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name().or_else(|| node.find(Kind::This))) else { return };
    let applies = m.container.is_struct()
        && !m.container.flags.any(Flags::READONLY)
        && !m.is_static()
        && !m.flags.any(Flags::READONLY | Flags::AUTO | Flags::ABSTRACT | Flags::PARTIAL | Flags::EXTERN)
        && !m.container.is_record();
    if !applies || !prefers(ctx, "csharp_style_prefer_readonly_struct_member", true) || !ctx.project.info.lang_version.at_least(8) {
        return;
    }
    let accessors: Vec<Node<'a>> = node
        .child(Field::Accessors)
        .into_iter()
        .flat_map(|l| l.find_all(Kind::AccessorDeclaration))
        .filter(|a| a.body().is_some() || a.has(Kind::ArrowExpressionClause))
        .collect();
    if accessors.len() < 2 {
        if !changes_value(ctx, node, m) {
            // Restating the type keeps this apart from a fix that gives the property a setter.
            let edits: Vec<Edit> = node
                .ty()
                .filter(|_| cslint_rules_base::edits::same_everywhere(ctx))
                .map(|t| replace(t, format!("readonly {}", t.text())))
                .into_iter()
                .collect();
            let arrow = node.find(Kind::ArrowExpressionClause).filter(|_| !node.is(Kind::MethodDeclaration));
            let at = accessors.first().copied().or(arrow).unwrap_or(name);
            let message = format!("`{}` changes nothing and can be `readonly`", m.name);
            ctx.report_fix("IDE0251", at, message.clone(), Safety::Safe, Vec::clone(&edits));
            if uses_state(ctx, node, m) {
                ctx.report_fix("StructMemberCanBeMadeReadOnly", name, message, Safety::Safe, edits);
            }
        }
        return;
    }
    let steady: Vec<bool> = accessors.iter().map(|a| !a.has_modifier("readonly") && !changes_value(ctx, *a, m)).collect();
    // With both accessors `readonly` the modifier belongs on the property.
    let marked: Vec<Node<'a>> = accessors.iter().filter_map(|a| a.modifiers().find(|x| x.text() == "readonly")).collect();
    // An `#if` can make the type a class elsewhere.
    let everywhere = cslint_rules_base::edits::same_everywhere(ctx);
    let whole: Option<Vec<Edit>> = node.ty().filter(|_| steady.iter().filter(|s| **s).count() + marked.len() == accessors.len()).map(|t| {
        let drop = marked.iter().map(|x| delete(x.start()..x.next_leaf().map_or(x.end(), Node::start)));
        std::iter::once(replace(t, format!("readonly {}", t.text()))).chain(drop).collect()
    });
    for (a, _) in accessors.iter().zip(steady).filter(|(_, s)| *s) {
        if let Some(n) = a.name() {
            let stateful = uses_state(ctx, *a, m);
            for id in ["IDE0251", "StructMemberCanBeMadeReadOnly"].into_iter().take(if stateful { 2 } else { 1 }) {
                ctx.report_fix(
                    id,
                    n,
                    format!("This accessor of `{}` changes nothing and can be `readonly`", m.name),
                    Safety::Safe,
                    if everywhere { whole.clone().unwrap_or_else(|| vec![insert(n.start(), "readonly ")]) } else { vec![] },
                );
            }
        }
    }
}

/// Whether code in `node` may change the struct value `m` is called on.
/// Whether the code reads anything of the struct it belongs to.
fn uses_state<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> bool {
    node.descendants().any(|n| {
        n.is(Kind::This)
            || n.is_any(&[Kind::Identifier, Kind::GenericName])
                && ctx
                    .model
                    .member(n)
                    .is_some_and(|x| x != m && x.container == m.container && !x.is_static() && !x.is_const() && x.decl.is_none_or(|d| d.name() != Some(n)))
    })
}

fn changes_value<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> bool {
    ctx.model.nodes().filter(|(n, _)| node.contains(*n)).any(|(n, i)| match i.sym {
        Sym::Member(x) if x.container == m.container && !x.is_static() && n.is_any(&[Kind::Identifier, Kind::GenericName]) => {
            let mut whole = access_expression(n);
            // Writing `field.X`, or calling a method on a struct field, changes the field in place.
            let mut nested = false;
            while let Some(p) = whole.parent().filter(|p| p.is_any(&[Kind::MemberAccessExpression, Kind::ElementAccessExpression]) && p.expr() == Some(whole)) {
                whole = p;
                nested = true;
            }
            let value = x.ty.def().is_some_and(|d| d.is_struct() && d.special == Special::None && !d.flags.has(Flags::READONLY)) || x.ty.is_type_param();
            // Members that are not `readonly` themselves may do anything.
            let calls = !x.is_field() && !x.flags.any(Flags::READONLY | Flags::AUTO);
            access_of(whole) != Use::Read || calls || nested && value
        }
        // The `field` keyword.
        Sym::Local(l) if l.kind == LocalKind::BackingField => access_of(access_expression(n)) != Use::Read,
        // A primary constructor parameter of a struct is part of its state.
        Sym::Local(l) if l.kind == LocalKind::Parameter && l.function().is_some_and(|f| f.kind().is_type_declaration()) => {
            access_of(access_expression(n)) != Use::Read
        }
        _ => n.is(Kind::Identifier) && i.sym == Sym::None && i.ty.is_error(),
    }) || node.descendants().any(|n| {
        let whole = n.outer_paren();
        n.is(Kind::This) && (whole.parent_kind() == Kind::ElementAccessExpression || access_of(whole) != Use::Read)
    })
}

fn lock_object<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_field()), node.name()) else { return };
    let created = node.child(Field::Value).is_some_and(|v| v.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]));
    if m.access != Access::Private
        || !m.ty.is(Special::Object)
        || !created
        || !ctx.project.has_type("System.Threading.Lock")
        || !ctx.project.info.lang_version.at_least(13)
        || !prefers(ctx, "csharp_prefer_system_threading_lock", true)
    {
        return;
    }
    let mut uses = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(m)).peekable();
    let locks = uses.peek().is_some() && uses.all(|(n, _)| access_expression(n).parent_kind() == Kind::LockStatement);
    if locks && m.container.decls.get().is_some_and(|d| d.len() == 1) {
        let edits = cslint_rules_base::edits::to_lock(ctx, node);
        ctx.report_fix("IDE0330", name, "`System.Threading.Lock` is made for this", Safety::Safe, edits);
    }
}

fn conditional_invoke<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(then) = node.child(Field::Consequence).filter(|_| node.child(Field::Alternative).is_none()) else { return };
    let statement = if then.is(Kind::Block) { then.first_named().filter(|_| then.named().count() == 1) } else { Some(then) };
    let call = statement.and_then(Node::expr).filter(|e| e.is(Kind::InvocationExpression));
    let (Some(call), Some((tested, false))) = (call, node.condition().and_then(|c| null_test(ctx, c)).filter(|(t, _)| !ctx.model.ty(*t).is_any_pointer()))
    else {
        return;
    };
    let Some(callee) = call.expr().filter(|c| c.same_code(tested) && ctx.model.ty(*c).is_delegate()) else { return };
    if prefers(ctx, "csharp_style_conditional_delegate_call", true) {
        let arguments = ctx.file.slice(callee.end()..call.end());
        ctx.report_fix(
            "IDE1005",
            statement.unwrap_or(node),
            "Call it with `?.Invoke`",
            Safety::Safe,
            vec![replace(node, format!("{}?.Invoke{arguments};", callee.text()))],
        );
    }
}

fn unnecessary_forgiving<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "!" {
        return;
    }
    let (Some(op), Some(expr)) = (node.operator(), node.expr()) else { return };
    let operand = expr.unparen();
    let non_null = match operand.kind() {
        Kind::StringLiteral | Kind::VerbatimStringLiteral | Kind::RawStringLiteral | Kind::InterpolatedStringExpression => true,
        Kind::ArrayCreationExpression | Kind::ImplicitArrayCreationExpression | Kind::AnonymousObjectCreationExpression | Kind::TypeofExpression => true,
        Kind::ObjectCreationExpression => operand.ty().map(|t| ctx.model.ty(t)).is_some_and(|t| t.is_known() && !t.has_error() && !t.is_value_type()),
        Kind::ImplicitObjectCreationExpression => {
            let t = ctx.model.ty(operand);
            t.is_known() && !t.has_error() && !t.is_value_type()
        }
        Kind::InvocationExpression => operand.expr().and_then(Node::name).is_some_and(|n| n.text() == "nameof"),
        _ => false,
    };
    if non_null {
        ctx.report_fix("IDE0370", op, "This value cannot be null", Safety::Safe, vec![delete(op.range())]);
    }
}

/// The names of the parts a deconstruction declaration with explicit types declares.
fn explicit_designation<'a>(ctx: &Ctx<'a, '_>, tuple: Node<'a>) -> Option<String> {
    let mut parts = Vec::new();
    for arg in tuple.children().filter(|c| c.is(Kind::Argument)) {
        if arg.name().is_some() {
            return None;
        }
        let element = arg.expr()?;
        parts.push(match element.kind() {
            Kind::TupleExpression => explicit_designation(ctx, element)?,
            Kind::DeclarationExpression => {
                let ty = element.ty().filter(|t| !t.is(Kind::ImplicitType))?;
                ctx.file.slice(ty.end()..element.end()).trim().to_string()
            }
            Kind::Identifier if element.text() == "_" && ctx.model.local(element).is_none() && ctx.model.sym(element).member().is_none() => "_".to_string(),
            _ => return None,
        });
    }
    Some(format!("({})", parts.join(", ")))
}

/// `(int a, string b)` for a `var (a, b)` whose right side is a tuple of known element types.
fn explicit_deconstruction<'a>(ctx: &Ctx<'a, '_>, designation: Node<'a>, elements: &[Ty<'a>]) -> Option<String> {
    if !designation.is(Kind::ParenthesizedDesignation) {
        return None;
    }
    let items: Vec<Node<'a>> = designation.named().collect();
    if items.len() != elements.len() {
        return None;
    }
    let mut parts = Vec::new();
    for (item, ty) in items.iter().zip(elements) {
        match item.kind() {
            Kind::Identifier => {
                if !ty.is_known() || ty.has_error() || !cslint_rules_base::refactor::is_nameable(ctx, *item, *ty) {
                    return None;
                }
                parts.push(format!("{} {}", cslint_rules_base::edits::spell_type(ctx, *item, *ty), item.text()));
            }
            Kind::Discard => parts.push("_".to_string()),
            Kind::ParenthesizedDesignation => {
                let inner = ty.tuple_elements()?;
                parts.push(explicit_deconstruction(ctx, *item, inner)?);
            }
            _ => return None,
        }
    }
    Some(format!("({})", parts.join(", ")))
}

fn deconstruction_style<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let Some(left) = node.left() else { return };
    match ctx.option("csharp_style_var_elsewhere") {
        Some("true") => {
            if !left.is(Kind::TupleExpression) {
                return;
            }
            let Some(joined) = explicit_designation(ctx, left) else { return };
            let Some(at) = left.walk().find(|n| n.is(Kind::DeclarationExpression) && n.ty().is_some_and(|t| !t.is(Kind::ImplicitType))).and_then(|n| n.ty())
            else {
                return;
            };
            ctx.report_fix(
                "SuggestVarOrType_DeconstructionDeclarations",
                at,
                "Use `var` in this deconstruction declaration",
                Safety::Safe,
                vec![replace(left, format!("var {joined}"))],
            );
        }
        Some("false") => {
            let Some(decl) = Some(left).filter(|l| l.is(Kind::DeclarationExpression) && l.ty().is_some_and(|t| t.is(Kind::ImplicitType))) else { return };
            let Some(desig) = decl.find(Kind::ParenthesizedDesignation) else { return };
            let Some(rhs) = node.right() else { return };
            let ty = ctx.model.ty(rhs);
            let Some(elements) = ty.tuple_elements() else { return };
            let Some(text) = explicit_deconstruction(ctx, desig, elements) else { return };
            let at = decl.ty().unwrap_or(decl);
            ctx.report_fix(
                "SuggestVarOrType_DeconstructionDeclarations",
                at,
                "Use explicit types in this deconstruction declaration",
                Safety::Suggestion,
                vec![replace(decl, text)],
            );
        }
        _ => {}
    }
}

fn unify_type_argument<'a>(expected: Ty<'a>, actual: Ty<'a>, params: &[TypeParamRef<'a>], out: &mut Vec<(TypeParamRef<'a>, Ty<'a>)>) -> bool {
    if let TyKind::Param(p) = expected.kind {
        if params.iter().any(|q| std::ptr::eq(*q, p)) {
            if let Some((_, bound)) = out.iter().find(|(q, _)| std::ptr::eq(*q, p)) {
                return bound.same(actual);
            }
            out.push((p, actual));
            return true;
        }
        return expected.same(actual);
    }
    match (expected.kind, actual.kind) {
        (TyKind::Named(a, xs), TyKind::Named(b, ys)) if a == b && xs.len() == ys.len() => {
            xs.iter().zip(ys).all(|(x, y)| unify_type_argument(*x, *y, params, out))
        }
        (TyKind::Tuple(xs, _), TyKind::Tuple(ys, _)) if xs.len() == ys.len() => xs.iter().zip(ys).all(|(x, y)| unify_type_argument(*x, *y, params, out)),
        _ => expected.same(actual),
    }
}

fn shorter_cast_type_arg<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty_node), Some(expr)) = (node.ty(), node.expr()) else { return };
    let target = ctx.model.ty(node);
    let source = ctx.model.ty(expr);
    if !source.is_known() || !target.is_known() || source.has_error() || target.has_error() || source.same(target) {
        return;
    }
    if !source.same(target) && !ctx.project.implicit_reference(source, target) {
        return;
    }
    let Some(lambda) = node.ancestors().find(|a| a.kind().is_lambda()) else { return };
    if lambda.body().is_none_or(|b| b.unparen().range() != node.range()) {
        return;
    }
    let Some(arg) = lambda.ancestors().find(|a| a.is(Kind::Argument)) else { return };
    let Some(call) = arg.ancestors().find(|a| a.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(call).filter(|m| !m.type_params.is_empty()) else { return };
    if let Some(callee) = call.expr() {
        let explicit =
            if callee.is(Kind::MemberAccessExpression) { callee.name().is_some_and(|n| n.is(Kind::GenericName)) } else { callee.is(Kind::GenericName) };
        if explicit {
            return;
        }
    }
    let args: Vec<Node<'a>> = call.args().collect();
    let Some(index) = args.iter().position(|a| *a == arg) else { return };
    let offset = ctx.model.receiver_parameters(call, m);
    let Some(param) = m.params.get(index + offset) else { return };
    let Some(invoke) = param.ty.def().filter(|d| d.is_delegate()).and_then(|d| d.invoke()) else { return };
    let expected = cslint_lint::semantic::relations::Found { member: invoke, owner: param.ty }.ty();
    let mut bindings: Vec<(TypeParamRef<'a>, Ty<'a>)> = Vec::new();
    if !unify_type_argument(expected, target, m.type_params, &mut bindings) || bindings.len() != m.type_params.len() {
        return;
    }
    let Some(callee) = call.expr() else { return };
    let name = if callee.is(Kind::MemberAccessExpression) { callee.name() } else { Some(callee) };
    let Some(name) = name.filter(|n| !n.is(Kind::GenericName)) else { return };
    let type_args: Vec<String> = m
        .type_params
        .iter()
        .map(|p| {
            bindings
                .iter()
                .find(|(q, _)| std::ptr::eq(*q, *p))
                .map_or_else(|| p.name.to_string(), |(_, ty)| cslint_rules_base::edits::spell_type(ctx, call, *ty))
        })
        .collect();
    let edits = vec![replace(node, operand(expr)), replace(name, format!("{}<{}>", name.text(), type_args.join(", ")))];
    ctx.report_fix(
        "CanReplaceCastWithShorterTypeArgument",
        ty_node,
        "Use an explicit type argument instead of casting inside the lambda",
        Safety::Suggestion,
        edits,
    );
}

/// Whether a `goto` can become a labeled `break` or `continue`.
fn labeled_jump<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(15) || !prefers(ctx, "csharp_style_prefer_labeled_jump_statements", true) {
        return;
    }
    let Some(name) = node.name() else { return };
    let label_name = name.text();
    let Some(owner) = node
        .ancestors()
        .find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::AccessorDeclaration) || a.is(Kind::CompilationUnit))
    else {
        return;
    };
    let same = |n: Node<'a>| n.name().is_some_and(|x| x.text() == label_name);
    let mut labels = owner.walk_same_function().filter(|n| n.is(Kind::LabeledStatement) && same(*n));
    let Some(label) = labels.next().filter(|_| labels.next().is_none()) else { return };
    let gotos: Vec<Node<'a>> = owner.walk_same_function().filter(|n| n.is(Kind::GotoStatement) && same(*n)).collect();
    if !gotos.contains(&node) {
        return;
    }
    let unwrap = |mut n: Node<'a>| {
        while n.is(Kind::LabeledStatement) {
            let Some(body) = n.body() else { break };
            n = body;
        }
        n
    };
    let previous = label.prev_named().map(unwrap);
    let break_target = previous.filter(|p| (p.kind().is_loop() || p.is(Kind::SwitchStatement)) && p.contains(node));
    if let Some(target) = break_target {
        if nested_jump_uses_label(target, &gotos, true) {
            ctx.report("IDE0410", node, "Use a labeled `break` for this nested loop jump");
            return;
        }
    }
    let continue_target = label
        .parent()
        .filter(|p| p.is(Kind::Block) && label.next_named().is_none() && label.body().is_some_and(|b| b.is(Kind::EmptyStatement)))
        .and_then(Node::parent)
        .filter(|p| p.kind().is_loop() && p.contains(node));
    if let Some(target) = continue_target {
        if nested_jump_uses_label(target, &gotos, false) {
            ctx.report("IDE0410", node, "Use a labeled `continue` for this nested loop jump");
        }
    }
}

/// All jumps to the label must be inside the target, avoid `finally`, and at least one must be
/// nested in another loop or switch.
fn nested_jump_uses_label<'a>(target: Node<'a>, gotos: &[Node<'a>], switches: bool) -> bool {
    let mut requires_label = false;
    for goto in gotos.iter().filter(|goto| target.contains(**goto)) {
        for ancestor in goto.ancestors() {
            if ancestor == target {
                break;
            }
            if ancestor.is(Kind::FinallyClause) {
                return false;
            }
            if ancestor.kind().is_loop() || switches && ancestor.is(Kind::SwitchStatement) {
                requires_label = true;
            }
        }
    }
    requires_label
}

struct PragmaSuppression {
    id: String,
    from_line: u32,
    at: std::ops::Range<u32>,
    line: u32,
    fixable: bool,
    restore: Option<(u32, u32, bool)>,
    shared: bool,
}

fn unnecessary_suppressions<'a>(ctx: &mut Ctx<'a, '_>, _root: Node<'a>) {
    let exclusions = ctx.option("dotnet_remove_unnecessary_suppression_exclusions").unwrap_or("none").to_string();
    let excluded = |id: &str| {
        let rule = cslint_lint::REGISTRY.get(id);
        exclusions.split(',').map(str::trim).filter(|s| !s.is_empty()).any(|part| {
            if part.eq_ignore_ascii_case("all") {
                true
            } else if let Some(category) = part.strip_prefix("category:") {
                rule.is_some_and(|r| r.category.eq_ignore_ascii_case(category.trim()))
            } else {
                part.eq_ignore_ascii_case(id)
            }
        })
    };
    let raw: Vec<(String, std::ops::Range<u32>, u32)> =
        ctx.raw_diagnostics().iter().map(|d| (d.rule.id.clone(), d.range.clone(), d.file.line_col(d.range.start).0)).collect();
    let used = |id: &str, from_line: u32, to_line: u32| raw.iter().any(|(rule, _, line)| rule == id && *line >= from_line && *line <= to_line);
    let message = "This suppression is not needed";
    let mut open: Vec<PragmaSuppression> = Vec::new();
    for d in ctx.file.directives.iter().filter(|d| d.active && d.kind == DirectiveKind::Pragma) {
        let mut words = d.argument.splitn(3, char::is_whitespace);
        if words.next() != Some("warning") {
            continue;
        }
        let disable = match words.next() {
            Some("disable") => true,
            Some("restore") => false,
            _ => continue,
        };
        let raw_codes: Vec<&str> = words.next().unwrap_or("").split([',', ' ', '\t']).filter(|s| !s.is_empty()).collect();
        if raw_codes.iter().any(|c| c.eq_ignore_ascii_case("all")) {
            continue;
        }
        let codes: Vec<String> =
            raw_codes.iter().map(|c| if c.bytes().all(|b| b.is_ascii_digit()) { format!("CS{c:0>4}") } else { (*c).to_string() }).collect();
        let line = ctx.file.line_col(d.start).0;
        let standalone = standalone_directive(ctx, d.start, d.end);
        if disable {
            if codes.is_empty() {
                continue;
            }
            for id in codes {
                open.push(PragmaSuppression {
                    id,
                    from_line: line,
                    at: d.start..d.end,
                    line,
                    fixable: standalone && raw_codes.len() == 1,
                    restore: None,
                    shared: false,
                });
            }
        } else if codes.is_empty() {
            let mut matched = Vec::new();
            for (i, entry) in open.iter_mut().enumerate().filter(|(_, e)| e.restore.is_none()) {
                entry.restore = Some((u32::MAX, line, false));
                matched.push(i);
            }
            if matched.len() > 1 {
                for i in matched {
                    open[i].shared = true;
                }
            }
        } else {
            for id in &codes {
                let mut matched = Vec::new();
                for (i, entry) in open.iter_mut().enumerate().filter(|(_, e)| e.id == *id && e.restore.is_none()) {
                    entry.restore = Some((line, line, standalone && raw_codes.len() == 1));
                    matched.push(i);
                }
                if matched.len() > 1 {
                    for i in matched {
                        open[i].shared = true;
                    }
                }
            }
        }
    }
    for entry in open {
        let Some(rule) = cslint_lint::REGISTRY.get(&entry.id) else { continue };
        if rule.source == "compiler" || !rule.implemented() || excluded(&entry.id) {
            continue;
        }
        let to_line = entry.restore.as_ref().map_or(u32::MAX, |r| r.0);
        if used(&entry.id, entry.from_line, to_line) {
            continue;
        }
        let mut edits = Vec::new();
        if entry.fixable && !entry.shared && entry.restore.is_none_or(|r| r.2 && r.1 != entry.line) {
            edits.push(delete(ctx.file.line_range(entry.line)));
            if let Some((_, restore_line, _)) = entry.restore {
                edits.push(delete(ctx.file.line_range(restore_line)));
            }
        }
        if edits.is_empty() {
            ctx.report("IDE0079", entry.at, message);
        } else {
            ctx.report_directive_fix("IDE0079", entry.at, message, edits);
        }
    }
    let root = ctx.file.root();
    for list in root.walk().filter(|n| n.is(Kind::AttributeList)) {
        let Some(owner) = list.parent() else { continue };
        if owner.is(Kind::CompilationUnit) {
            continue;
        }
        for attr in list.find_all(Kind::Attribute) {
            let name = attr.name().map_or("", Node::text);
            if !matches!(name.rsplit('.').next(), Some("SuppressMessage" | "SuppressMessageAttribute")) {
                continue;
            }
            let text = |n: Node<'a>| n.text().trim_start_matches('@').trim_matches('"').to_string();
            let args: Vec<Node<'a>> = attr.descendants().filter(|n| n.is(Kind::AttributeArgument)).collect();
            let Some(id_text) = args.iter().filter(|a| a.child(Field::Name).is_none()).nth(1).and_then(|a| a.expr()).map(text) else { continue };
            let id = id_text.split(':').next().unwrap_or(id_text.as_str()).trim();
            let Some(rule) = cslint_lint::REGISTRY.get(id) else { continue };
            if rule.source == "compiler" || !rule.implemented() || excluded(id) {
                continue;
            }
            let range = owner.range();
            if raw.iter().any(|(rule, at, _)| rule == id && at.start >= range.start && at.start < range.end) {
                continue;
            }
            let sole = list.find_all(Kind::Attribute).count() == 1;
            let edits = if sole && alone_on_lines(ctx, list) { vec![delete(whole_lines(list))] } else { vec![] };
            if edits.is_empty() {
                ctx.report("IDE0079", attr, message);
            } else {
                ctx.report_fix("IDE0079", attr, message, Safety::Safe, edits);
            }
        }
    }
}

fn standalone_directive<'a>(ctx: &Ctx<'a, '_>, start: u32, end: u32) -> bool {
    let line = ctx.file.line_range(ctx.file.line_col(start).0);
    let text = ctx.file.slice(line);
    !text.contains("//") && !text.contains("/*") && text.trim() == ctx.file.slice(start..end).trim()
}

fn alone_on_lines<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let first = ctx.file.line_range(node.line());
    let last = ctx.file.line_range(node.end_line());
    ctx.file.slice(first.start..node.start()).trim().is_empty() && ctx.file.slice(node.end()..last.end).trim().is_empty()
}
