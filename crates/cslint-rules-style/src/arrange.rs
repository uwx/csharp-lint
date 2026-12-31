//! ReSharper rules that bring code into the arrangement the `.editorconfig` asks for.
use super::codestyle::captures;
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, Flags, MemberRef, Special, TypeKind};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::edits::type_name;

const BODIES: &[Kind] = &[
    Kind::MethodDeclaration,
    Kind::OperatorDeclaration,
    Kind::ConversionOperatorDeclaration,
    Kind::LocalFunctionStatement,
    Kind::ConstructorDeclaration,
    Kind::DestructorDeclaration,
];
const BRACED: &[Kind] = &[
    Kind::IfStatement,
    Kind::ElseClause,
    Kind::ForStatement,
    Kind::ForeachStatement,
    Kind::WhileStatement,
    Kind::DoStatement,
    Kind::UsingStatement,
    Kind::LockStatement,
    Kind::FixedStatement,
];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "EnforceIfStatementBraces",
            "EnforceForStatementBraces",
            "EnforceForeachStatementBraces",
            "EnforceWhileStatementBraces",
            "EnforceDoWhileStatementBraces",
            "EnforceUsingStatementBraces",
            "EnforceLockStatementBraces",
            "EnforceFixedStatementBraces",
            "RemoveRedundantBraces",
        ],
        kinds: BRACED,
        run: braces,
    },
    Check { ids: &["ArrangeMethodOrOperatorBody", "ArrangeLocalFunctionBody", "ArrangeConstructorOrDestructorBody"], kinds: BODIES, run: body_style },
    Check {
        ids: &["PlaceAssignmentExpressionIntoBlock"],
        kinds: &[Kind::AssignmentExpression, Kind::PrefixUnaryExpression, Kind::PostfixUnaryExpression],
        run: lone_assignment,
    },
    Check {
        ids: &[
            "ArgumentsStyleLiteral",
            "ArgumentsStyleStringLiteral",
            "ArgumentsStyleNamedExpression",
            "ArgumentsStyleAnonymousFunction",
            "ArgumentsStyleOther",
        ],
        kinds: &[Kind::ArgumentList, Kind::AttributeArgumentList],
        run: arguments,
    },
    Check { ids: &["ArrangeAccessorsOrder"], kinds: &[Kind::AccessorList], run: accessor_order },
    Check { ids: &["ArrangeAttributes"], kinds: &[Kind::AttributeList], run: attributes },
    Check { ids: &["ArrangeDefaultValueWhenTypeEvident"], kinds: &[Kind::DefaultExpression], run: default_value },
    Check { ids: &["ArrangeEmptyString"], kinds: &[Kind::MemberAccessExpression], run: empty_string },
    Check { ids: &["ArrangeMissingParentheses"], kinds: &[Kind::BinaryExpression], run: precedence },
    Check {
        ids: &["ArrangeTrailingCommaInSinglelineLists"],
        kinds: &[
            Kind::InitializerExpression,
            Kind::CollectionExpression,
            Kind::EnumDeclaration,
            Kind::SwitchExpression,
            Kind::PropertyPatternClause,
            Kind::AnonymousObjectCreationExpression,
        ],
        run: trailing_comma,
    },
    Check { ids: &["SeparateControlTransferStatement"], kinds: &[Kind::Block, Kind::SwitchSection], run: control_transfer },
    Check { ids: &["TabsAreDisallowed", "UnnecessaryWhitespace"], kinds: &[Kind::CompilationUnit], run: whitespace },
    Check { ids: &["SuggestDiscardDeclarationVarStyle"], kinds: &[Kind::DeclarationExpression], run: discard },
    Check { ids: &["CompareNonConstrainedGenericWithNull"], kinds: &[Kind::BinaryExpression], run: generic_null },
    Check { ids: &["LambdaExpressionCanBeMadeStatic"], kinds: &[Kind::LambdaExpression, Kind::AnonymousMethodExpression], run: static_lambda },
    Check { ids: &["PrimaryConstructorParameterCaptureDisallowed"], kinds: &[Kind::CompilationUnit], run: captured_parameters },
    Check {
        ids: &["ReplaceAsyncWithTaskReturn"],
        kinds: &[Kind::MethodDeclaration, Kind::LocalFunctionStatement, Kind::LambdaExpression],
        run: forwarded_task,
    },
    Check { ids: &["UseArgumentExceptionThrowIfMethod"], kinds: &[Kind::IfStatement], run: throw_helper },
    Check { ids: &["UsePositionalDeconstructionPattern", "RedundantTypeCheckInPattern"], kinds: &[Kind::RecursivePattern], run: property_pattern },
    Check { ids: &["AppendToCollectionExpression"], kinds: &[Kind::LocalDeclarationStatement, Kind::ExpressionStatement], run: append },
    Check {
        ids: &[
            "StringCompareIsCultureSpecific.1",
            "StringCompareToIsCultureSpecific",
            "StringIndexOfIsCultureSpecific.1",
            "StringIndexOfIsCultureSpecific.2",
            "StringIndexOfIsCultureSpecific.3",
            "StringLastIndexOfIsCultureSpecific.2",
            "StringLastIndexOfIsCultureSpecific.3",
            "StringStartsWithIsCultureSpecific",
            "StringEndsWithIsCultureSpecific",
            "StringCompareIsCultureSpecific.2",
            "StringCompareIsCultureSpecific.3",
            "StringLastIndexOfIsCultureSpecific.1",
            "StringCompareIsCultureSpecific.4",
            "StringCompareIsCultureSpecific.5",
            "StringCompareIsCultureSpecific.6",
        ],
        kinds: &[Kind::InvocationExpression],
        run: culture,
    },
];

fn braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let body = if node.is(Kind::IfStatement) { node.child(Field::Consequence) } else { node.body() };
    let Some(body) = body else { return };
    let (id, key) = match node.kind() {
        Kind::IfStatement | Kind::ElseClause => ("EnforceIfStatementBraces", "braces_for_ifelse"),
        Kind::ForStatement => ("EnforceForStatementBraces", "braces_for_for"),
        Kind::ForeachStatement => ("EnforceForeachStatementBraces", "braces_for_foreach"),
        Kind::WhileStatement => ("EnforceWhileStatementBraces", "braces_for_while"),
        Kind::DoStatement => ("EnforceDoWhileStatementBraces", "braces_for_dowhile"),
        Kind::UsingStatement => ("EnforceUsingStatementBraces", "braces_for_using"),
        Kind::LockStatement => ("EnforceLockStatementBraces", "braces_for_lock"),
        _ => ("EnforceFixedStatementBraces", "braces_for_fixed"),
    };
    let style = ctx.option(key).unwrap_or("required_for_multiline").to_string();
    if body.is(Kind::Block) {
        redundant_braces(ctx, node, body, &style);
        return;
    }
    if node.is(Kind::ElseClause) && body.is(Kind::IfStatement) {
        return;
    }
    let wanted = match style.as_str() {
        "required" => true,
        "required_for_multiline" | "required_for_multiline_statement" => !body.is_single_line(),
        _ => false,
    };
    if wanted {
        let nl = ctx.file.newline();
        let previous = body.prev_leaf().map_or(node.start(), Node::end);
        let mut edits = Vec::new();
        if body.is_single_line() && !ctx.file.has_trivia(previous..body.start()) {
            let indent = ctx.file.indent_at(node.start());
            edits.push(Edit { range: previous..body.start(), text: format!("{nl}{indent}{{{nl}{indent}    ") });
            edits.push(insert(body.end(), format!("{nl}{indent}}}")));
        }
        ctx.report_fix(id, node.first_leaf(), "Put the body in braces", Safety::Safe, edits);
    }
}

fn redundant_braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, body: Node<'a>, style: &str) {
    let mut statements = body.named();
    let (Some(only), None) = (statements.next(), statements.next()) else { return };
    // A declaration needs a block, and an `else` would move to an inner `if`.
    if only.is_any(&[Kind::LocalDeclarationStatement, Kind::LocalFunctionStatement, Kind::LabeledStatement, Kind::Block]) {
        return;
    }
    let steals = node.is(Kind::IfStatement) && node.child(Field::Alternative).is_some() && only.walk().any(|n| n.is(Kind::IfStatement));
    let required = match style {
        "required" => true,
        "required_for_multiline" | "required_for_multiline_statement" => !only.is_single_line(),
        _ => false,
    };
    let Some((open, close)) = body.find(Kind::LBrace).zip(body.find(Kind::RBrace)) else { return };
    if steals || required {
        return;
    }
    // The statement takes the place of the block and leaves its own lines alone.
    let edits = if ctx.file.has_trivia(open.end()..only.start()) || ctx.file.has_trivia(only.end()..close.start()) || !only.is_single_line() {
        vec![]
    } else {
        vec![delete(open.start()..only.start()), delete(only.end()..close.end())]
    };
    ctx.report_fix("RemoveRedundantBraces", open, "A single statement needs no braces", Safety::Safe, edits);
}

fn is_void_like<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    if node.is_any(&[Kind::ConstructorDeclaration, Kind::DestructorDeclaration]) {
        return true;
    }
    let Some(m) = ctx.model.member_at(node) else { return false };
    m.ty.is_void() || node.has_modifier("async") && (m.ty.is(Special::Task) || m.ty.is(Special::ValueTask))
}

/// `=> e;` as a block.
fn block_edit<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, arrow: Node<'a>) -> Option<Vec<Edit>> {
    let e = arrow.expr().or_else(|| arrow.first_named())?;
    let start = arrow.prev_leaf()?.end();
    if ctx.file.has_trivia(start..e.start()) || ctx.file.has_trivia(e.end()..node.end()) {
        return None;
    }
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
    let statement = if e.is(Kind::ThrowExpression) || is_void_like(ctx, node) { format!("{};", e.text()) } else { format!("return {};", e.text()) };
    Some(vec![Edit { range: start..node.end(), text: format!("{nl}{indent}{{{nl}{indent}    {statement}{nl}{indent}}}") }])
}

fn body_style<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (id, key) = match node.kind() {
        Kind::LocalFunctionStatement => ("ArrangeLocalFunctionBody", "local_function_body"),
        Kind::ConstructorDeclaration | Kind::DestructorDeclaration => ("ArrangeConstructorOrDestructorBody", "constructor_or_destructor_body"),
        _ => ("ArrangeMethodOrOperatorBody", "method_or_operator_body"),
    };
    let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
    if ctx.option(key) != Some("expression_body") {
        if body.is(Kind::ArrowExpressionClause) {
            let edits = block_edit(ctx, node, body).unwrap_or_default();
            ctx.report_fix(id, body.first_leaf(), "Use a statement body", Safety::Safe, edits);
        }
        return;
    }
    let mut statements = body.named().filter(|_| body.is(Kind::Block));
    let (Some(only), None) = (statements.next(), statements.next()) else { return };
    // Calls made for their effect stay statements; a constructor may consist of one assignment.
    let fits = match only.kind() {
        Kind::ReturnStatement => only.expr().is_some(),
        Kind::ExpressionStatement => node.is(Kind::ConstructorDeclaration) && only.expr().is_some_and(|e| e.is(Kind::AssignmentExpression)),
        _ => false,
    };
    let Some(e) = only.expr().filter(|_| fits) else { return };
    let start = body.prev_leaf().map_or(body.start(), Node::end);
    let edits = if ctx.file.has_trivia(start..body.end()) { vec![] } else { vec![Edit { range: start..body.end(), text: format!(" => {};", e.text()) }] };
    ctx.report_fix(id, only.first_leaf(), "Use an expression body", Safety::Safe, edits);
}

/// `if (b) a = 1;`, `x => a = x` and `C() => a = 1;`
fn lone_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.is(Kind::AssignmentExpression) && !matches!(node.op(), "++" | "--") {
        return;
    }
    let Some(parent) = node.parent() else { return };
    let edits = match parent.kind() {
        Kind::ExpressionStatement => {
            let owner = parent.parent().filter(|o| o.is_any(BRACED));
            if owner.is_none() || !node.is(Kind::AssignmentExpression) {
                return;
            }
            // `RemoveRedundantBraces` would take the braces away again.
            vec![]
        }
        Kind::ArrowExpressionClause => {
            let Some(owner) = parent.parent().filter(|o| o.is_any(BODIES) && is_void_like(ctx, *o)) else { return };
            block_edit(ctx, owner, parent).unwrap_or_default()
        }
        Kind::LambdaExpression => {
            let target = ctx.model.converted(parent).def().and_then(|d| d.invoke());
            if !target.is_some_and(|i| i.ty.is_void()) {
                return;
            }
            vec![insert(node.start(), "{ "), insert(node.end(), "; }")]
        }
        _ => return,
    };
    ctx.report_fix("PlaceAssignmentExpressionIntoBlock", node, "An assignment is a statement; give it a block", Safety::Safe, edits);
}

/// The rule, its option and what ReSharper asks for without one.
fn argument_style<'a>(e: Node<'a>) -> (&'static str, &'static str) {
    let e = e.unparen();
    if e.kind().is_string_literal() {
        ("ArgumentsStyleStringLiteral", "arguments_string_literal")
    } else if e.kind().is_literal() {
        ("ArgumentsStyleLiteral", "arguments_literal")
    } else if e.kind().is_lambda() {
        ("ArgumentsStyleAnonymousFunction", "arguments_anonymous_function")
    } else if e.is_any(&[Kind::Identifier, Kind::MemberAccessExpression, Kind::Discard]) {
        ("ArgumentsStyleNamedExpression", "arguments_named")
    } else {
        ("ArgumentsStyleOther", "arguments_other")
    }
}

fn arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(call) = node.parent() else { return };
    let Some(m) = called(ctx, call) else { return };
    let args: Vec<Node<'a>> = node.named().filter(|a| a.is_any(&[Kind::Argument, Kind::AttributeArgument])).collect();
    let skipped = ctx.model.receiver_parameters(call, m);
    let expanded = m.params.last().is_some_and(|p| p.is_params()) && {
        let last = args.get(m.params.len() - 1 - skipped).and_then(|a| a.expr());
        args.len() + skipped != m.params.len() || last.is_some_and(|e| ctx.model.ty(e).element().is_none())
    };
    // Names are redundant as long as every argument stands at its own place.
    let mut in_place = true;
    for (i, a) in args.iter().enumerate() {
        let Some(e) = a.expr() else { continue };
        let Some(param) = m.params.get(i + skipped) else { return };
        if param.is_params() && expanded || a.has(Kind::Eq) || param.name.is_empty() {
            return;
        }
        let name = a.name().filter(|n| *n != e);
        in_place &= name.is_none_or(|n| n.text().trim_start_matches('@') == param.name);
        let (id, key) = argument_style(e);
        let by_name = ctx.option(key) == Some("named");
        match name {
            None if by_name => {
                let edits = vec![insert(a.start(), format!("{}: ", param.name))];
                ctx.report_fix(
                    id,
                    lambda_mark(e).or_else(|| a.modifiers().next()).unwrap_or(e).start()..e.end(),
                    format!("Name the argument: `{}: …`", param.name),
                    Safety::Safe,
                    edits,
                );
            }
            Some(n) if !by_name && in_place => {
                let colon = n.next_leaf().filter(|l| l.text() == ":").unwrap_or(n);
                let edits = vec![delete(n.start()..colon.next_leaf().map_or(colon.end(), Node::start))];
                ctx.report_fix(id, n.start()..colon.end(), "The position already says which parameter this is", Safety::Safe, edits);
            }
            _ => {}
        }
    }
}

fn called<'a>(ctx: &Ctx<'a, '_>, call: Node<'a>) -> Option<MemberRef<'a>> {
    ctx.model.call(call).or_else(|| {
        // An attribute applies one of its constructors.
        let ty = call.is(Kind::Attribute).then(|| ctx.model.ty(call.name()?).def()).flatten()?;
        let count = call.args().filter(|a| !a.has(Kind::Eq)).count();
        let mut fitting =
            ty.members().all.iter().copied().filter(|m| m.kind == cslint_lint::semantic::symbol::MemberKind::Constructor && m.params.len() == count);
        fitting.next().filter(|_| fitting.next().is_none())
    })
}

fn accessor_order<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let accessors: Vec<Node<'a>> = node.find_all(Kind::AccessorDeclaration).collect();
    let [first, second] = accessors[..] else { return };
    let (Some(a), Some(b)) = (first.name(), second.name()) else { return };
    if matches!((a.text(), b.text()), ("set" | "init", "get") | ("remove", "add")) {
        let edits = if node.has_comments() { vec![] } else { vec![replace(first, second.text()), replace(second, first.text())] };
        ctx.report_fix("ArrangeAccessorsOrder", a, format!("Write `{}` first", b.text()), Safety::Safe, edits);
    }
}

fn attributes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let list: Vec<Node<'a>> = node.find_all(Kind::Attribute).collect();
    if list.len() < 2 || ctx.option("force_attribute_style").unwrap_or("separate") != "separate" {
        return;
    }
    let target = node.find(Kind::AttributeTarget).map_or(String::new(), |t| format!("{}: ", t.text().trim_end_matches([':', ' '])));
    let own_line = node.next_leaf().is_some_and(|n| n.line() > node.end_line());
    let between = if own_line { format!("{}{}", ctx.file.newline(), ctx.file.indent_at(node.start())) } else { " ".to_string() };
    let parts: Vec<String> = list.iter().map(|a| format!("[{target}{}]", a.text())).collect();
    let edits = if node.has_comments() { vec![] } else { vec![replace(node, parts.join(&between))] };
    ctx.report_fix("ArrangeAttributes", node, "Give every attribute its own brackets", Safety::Safe, edits);
}

fn default_value<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty), Some(parent)) = (node.ty(), node.parent()) else { return };
    let declared = match parent.kind() {
        Kind::Parameter => parent.ty(),
        Kind::ArrowExpressionClause => parent.parent().filter(|o| !o.kind().is_lambda()).and_then(Node::ty),
        Kind::VariableDeclarator => parent.parent().filter(|d| d.parent_kind() == Kind::FieldDeclaration).and_then(Node::ty),
        _ => None,
    };
    let evident = declared.is_some_and(|d| ctx.model.ty(d).same(ctx.model.ty(ty))) && ctx.project.info.lang_version.at_least(8);
    if let Some(open) = ty.prev_leaf().filter(|_| evident) {
        let range = open.start()..node.end();
        ctx.report_fix("ArrangeDefaultValueWhenTypeEvident", range.clone(), "The type is evident here", Safety::Safe, vec![delete(range)]);
    }
}

fn empty_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let empty = node.name().is_some_and(|n| n.text() == "Empty") && ctx.model.member(node).is_some_and(|m| m.is("System", "String", "Empty"));
    if empty {
        ctx.report_fix("ArrangeEmptyString", node, "Use `\"\"`", Safety::Safe, vec![replace(node, "\"\"")]);
    }
}

/// Mixed operators whose order readers tend to look up.
fn precedence<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let unclear = |outer: &str, inner: &str| match outer {
        "||" => inner == "&&",
        "|" => matches!(inner, "&" | "^"),
        "^" => inner == "&",
        "<<" | ">>" | ">>>" => matches!(inner, "+" | "-"),
        _ => false,
    };
    for side in [node.left(), node.right()].into_iter().flatten().filter(|s| s.is(Kind::BinaryExpression)) {
        if let Some(op) = side.operator().filter(|_| unclear(node.op(), side.op())) {
            let edits = vec![insert(side.start(), "("), insert(side.end(), ")")];
            ctx.report_fix("ArrangeMissingParentheses", op, "Parentheses make the order clear", Safety::Safe, edits);
        }
    }
}

fn trailing_comma<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let holder = if node.is(Kind::EnumDeclaration) { node.body().unwrap_or(node) } else { node };
    let close = holder.last_leaf();
    let comma = close.prev_leaf().filter(|c| c.is(Kind::Comma) && node.contains(*c) && close.line() == c.line());
    // `[,]` separates nothing.
    if let Some(comma) = comma.filter(|c| c.prev_leaf().is_some_and(|p| !p.is_any(&[Kind::Comma, Kind::LBracket, Kind::LBrace]))) {
        ctx.report_fix("ArrangeTrailingCommaInSinglelineLists", comma, "No trailing comma on a single line", Safety::Safe, vec![delete(comma.range())]);
    }
}

fn is_transfer<'a>(s: Node<'a>) -> bool {
    s.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement, Kind::BreakStatement, Kind::ContinueStatement, Kind::GotoStatement, Kind::YieldStatement])
}

/// `if (x) return;` on its own.
fn is_guard<'a>(s: Node<'a>) -> bool {
    s.is(Kind::IfStatement) && s.child(Field::Alternative).is_none() && s.child(Field::Consequence).is_some_and(is_transfer)
}

fn control_transfer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let statements: Vec<Node<'a>> = node.named().filter(|n| n.kind().is_statement()).collect();
    for pair in statements.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if !(is_transfer(a) || is_guard(a)) || is_transfer(a) && is_transfer(b) || is_guard(a) && is_guard(b) {
            continue;
        }
        let gap = ctx.file.slice(a.end()..b.start());
        if gap.split('\n').skip(1).filter(|l| l.trim().is_empty()).count() < 2 {
            let edits = if ctx.file.has_trivia(a.end()..b.start()) || !gap.contains('\n') { vec![] } else { vec![insert(a.end(), ctx.file.newline())] };
            ctx.report_fix("SeparateControlTransferStatement", b, "Leave a blank line after the statement that leaves", Safety::Safe, edits);
        }
    }
}

fn whitespace<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let file = ctx.file;
    let literals: Vec<_> = root.leaves().filter(|l| l.text().contains(['\t', '\n']) && !l.text().trim().is_empty()).map(Node::range).collect();
    let in_literal = |at: u32| literals.iter().any(|l| l.start <= at && at < l.end);
    let tabs = ctx.option("indent_style") != Some("tab");
    let width = ctx.option("indent_size").and_then(|w| w.parse().ok()).unwrap_or(4);
    let mut found = Vec::new();
    let mut at = 0;
    for line in file.text.split_inclusive('\n') {
        let start = at;
        at += line.len() as u32;
        let text = line.trim_end_matches(['\r', '\n']);
        let used = text.trim_end_matches([' ', '\t']).len();
        let end = start + text.len() as u32;
        let (from, inner) = (start + used as u32, |c: &&cslint_lint::syntax::Comment| c.block && c.start < start + used as u32 && end < c.end);
        if used < text.len() && !in_literal(end.saturating_sub(1)) && !file.comments.iter().any(|c| inner(&c)) {
            found.push(("UnnecessaryWhitespace", from..end, String::new()));
        }
        if !tabs {
            continue;
        }
        let mut i = 0;
        while let Some(offset) = text[i..used].find('\t') {
            let first = i + offset;
            let length = text[first..].bytes().take_while(|b| *b == b'\t').count();
            i = first + length;
            if !in_literal(start + first as u32) {
                found.push(("TabsAreDisallowed", start + first as u32..start + i as u32, " ".repeat(length * width)));
            }
            if i >= used {
                break;
            }
        }
    }
    for (id, range, text) in found {
        let message = if text.is_empty() { "Nothing follows this whitespace" } else { "Indent with spaces" };
        ctx.report_fix(id, range.clone(), message, Safety::Safe, vec![Edit { range, text }]);
    }
}

fn discard<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty().filter(|t| t.text() == "var") else { return };
    let Some(name) = ty.next_leaf().filter(|n| n.text() == "_" && node.contains(*n) && n.end() == node.end()) else { return };
    // `_` alone may be a variable.
    if ctx.model.locals().any(|l| l.name == "_") {
        return;
    }
    ctx.report_fix("SuggestDiscardDeclarationVarStyle", ty, "`_` needs no `var`", Safety::Safe, vec![delete(ty.start()..name.start())]);
}

fn generic_null<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let null = |e: Node<'a>| ctx.model.constant(e) == Some(&Const::Null);
    let other = if null(r) { l } else { r };
    let free = matches!(ctx.model.ty(other).kind, TyKind::Param(p) if !p.is_reference_type() && !p.is_value_type() && ctx.model.ty(other).nullable_underlying().is_none());
    if let Some(op) = node.operator().filter(|_| free && (null(l) || null(r))) {
        let message = "For value types this is never equal; constrain the type or use `default`";
        let pattern = if op.text() == "==" { "is null" } else { "is not null" };
        let edits = vec![replace(node, format!("{} {pattern}", other.text()))];
        ctx.report_fix("CompareNonConstrainedGenericWithNull", op, message, Safety::Safe, edits);
    }
}

/// The `=>` or `delegate` that stands for the whole function.
fn lambda_mark<'a>(node: Node<'a>) -> Option<Node<'a>> {
    match node.kind() {
        Kind::AnonymousMethodExpression => node.find(Kind::KwDelegate),
        Kind::LambdaExpression => node.body().and_then(Node::prev_leaf),
        _ => None,
    }
}

fn static_lambda<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.has_modifier("static") || !ctx.project.info.lang_version.at_least(9) || captures(ctx, node) {
        return;
    }
    if let Some(at) = lambda_mark(node) {
        let start = node.modifiers().next().or_else(|| node.children().find(|c| !c.is(Kind::AttributeList))).unwrap_or(node).start();
        ctx.report_fix("LambdaExpressionCanBeMadeStatic", at, "Nothing from outside is used in here", Safety::Safe, vec![insert(start, "static ")]);
    }
}

/// An explicit field for a primary constructor parameter used by members.
fn capture_field<'a>(ctx: &Ctx<'a, '_>, l: LocalRef<'a>, at: Node<'a>) -> Vec<Edit> {
    let Some(owner) = l.function().filter(|f| f.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration])) else { return vec![] };
    let Some(t) = ctx.model.type_at(owner) else { return vec![] };
    if t.decls.get().is_none_or(|d| d.len() != 1) || l.decl.modifiers().next().is_some() {
        return vec![];
    }
    let Some(ty) = l.decl.ty() else { return vec![] };
    if !std::ptr::eq(ty.file(), ctx.file) {
        return vec![];
    }
    let field = cslint_rules_base::edits::fresh_name(owner, &format!("_{}", l.name));
    let mut edits = Vec::new();
    for (n, _) in ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(l)) {
        if n == at || n == l.decl {
            continue;
        }
        let in_member = n.ancestors().take_while(|a| *a != owner).any(|a| {
            a.is_any(&[Kind::MethodDeclaration, Kind::AccessorDeclaration, Kind::ConstructorDeclaration, Kind::OperatorDeclaration])
                || a.is(Kind::ArrowExpressionClause) && a.parent().is_some_and(|p| p.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]))
        });
        let whole = cslint_lint::usage::access_expression(n);
        let named = n.ancestors().take_while(|a| *a != owner).any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"));
        if !in_member || cslint_lint::usage::access_of(whole) != cslint_lint::usage::Access::Read || named {
            return vec![];
        }
        edits.push(replace(whole, field.clone()));
    }
    if edits.is_empty() {
        return vec![];
    }
    let field_decl = format!("private readonly {} {field} = {};", ty.text(), l.name);
    edits.extend(cslint_rules_base::edits::new_members(ctx, owner, &[field_decl]));
    edits
}

fn captured_parameters<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut found: Vec<LocalRef<'a>> = Vec::new();
    for (n, i) in ctx.model.nodes() {
        let Sym::Local(l) = i.sym else { continue };
        let owner = l.function().filter(|f| f.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration]) && l.is_parameter());
        // Field initializers and base arguments run in the constructor itself.
        let later = n.ancestors().take_while(|a| Some(*a) != owner).any(|a| {
            a.is_any(&[Kind::MethodDeclaration, Kind::AccessorDeclaration, Kind::ConstructorDeclaration, Kind::OperatorDeclaration])
                || a.is(Kind::ArrowExpressionClause) && a.parent().is_some_and(|p| p.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]))
        });
        if owner.is_some() && later && !found.contains(&l) && n != l.decl && l.decl.name() != Some(n) {
            found.push(l);
        }
    }
    for l in found {
        let at = l.decl.name().unwrap_or(l.decl);
        let edits = capture_field(ctx, l, at);
        let message = format!("`{}` becomes a hidden mutable field; store it in one of your own", l.name);
        ctx.report_fix("PrimaryConstructorParameterCaptureDisallowed", at, message, Safety::Suggestion, edits);
    }
}

/// `await x.ConfigureAwait(…)` waits for `x`.
fn awaited<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<Node<'a>> {
    let inner = e.unparen().expr().filter(|_| e.unparen().is(Kind::AwaitExpression))?.unparen();
    let configured = ctx.model.call(inner).is_some_and(|m| m.name == "ConfigureAwait" && m.container.namespace == "System.Threading.Tasks");
    if configured { inner.expr().and_then(Node::expr) } else { Some(inner) }
}

fn forwarded_task<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(modifier) = node.modifiers().find(|m| m.text() == "async") else { return };
    let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
    let declared = if node.is(Kind::LambdaExpression) {
        ctx.model.converted(node).def().and_then(|d| d.invoke()).map(|i| {
            let args = ctx.model.converted(node);
            let own = args.def().and_then(|d| d.type_params.get().copied()).unwrap_or_default();
            i.ty.substitute(ctx.project.world, &|p| own.iter().position(|q| std::ptr::eq(*q, p)).and_then(|at| args.args().get(at).copied()))
        })
    } else {
        ctx.model.member_at(node).map(|m| m.ty)
    };
    let Some(declared) = declared.filter(|t| t.is_known() && !t.has_error()) else { return };
    // Every `await` has to be the last thing its path does.
    let mut last: Vec<Node<'a>> = body.walk().filter(|n| n.is(Kind::ReturnStatement)).filter_map(Node::expr).collect();
    if body.is(Kind::Block) {
        last.extend(body.last_named().filter(|s| s.is(Kind::ExpressionStatement)).and_then(Node::expr));
    } else {
        last.push(if body.is(Kind::ArrowExpressionClause) { body.expr().or_else(|| body.first_named()).unwrap_or(body) } else { body });
    }
    let waits = body.walk().filter(|n| n.is(Kind::AwaitExpression)).count();
    let tasks: Vec<(Node<'a>, Node<'a>)> = last.iter().filter_map(|e| Some((*e, awaited(ctx, *e)?))).collect();
    let holds = body
        .walk()
        .any(|n| n.is_any(&[Kind::UsingStatement, Kind::TryStatement, Kind::YieldStatement]) || n.is(Kind::LocalDeclarationStatement) && n.has(Kind::KwUsing));
    if tasks.is_empty() || holds || tasks.len() != last.len() || tasks.len() != waits || !tasks.iter().all(|(_, t)| ctx.model.ty(*t).same(declared)) {
        return;
    }
    let mut edits = vec![delete(modifier.start()..modifier.next_leaf().map_or(modifier.end(), Node::start))];
    edits.extend(tasks.iter().map(|(whole, task)| {
        let statement = whole.parent().is_some_and(|p| p.is(Kind::ExpressionStatement));
        replace(*whole, if statement { format!("return {}", task.text()) } else { task.text().to_string() })
    }));
    ctx.report_fix("ReplaceAsyncWithTaskReturn", modifier, "Return the task itself; nothing happens after waiting for it", Safety::Suggestion, edits);
}

fn throw_helper<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(condition) = node.condition().map(Node::unparen).filter(|c| c.is(Kind::InvocationExpression)) else { return };
    let Some(helper) = ctx.model.call(condition).filter(|m| m.container.is_named("System", "String")).and_then(|m| match m.name {
        "IsNullOrEmpty" => Some("ThrowIfNullOrEmpty"),
        "IsNullOrWhiteSpace" => Some("ThrowIfNullOrWhiteSpace"),
        _ => None,
    }) else {
        return;
    };
    let Some(value) = condition.args().next().and_then(Node::expr).filter(|v| ctx.model.local(*v).is_some_and(|l| l.is_parameter())) else { return };
    let branch = node.child(Field::Consequence).filter(|_| node.child(Field::Alternative).is_none());
    let thrown = branch.and_then(|b| if b.is(Kind::Block) { b.first_named().filter(|_| b.named().count() == 1) } else { Some(b) });
    let created = thrown.filter(|t| t.is(Kind::ThrowStatement)).and_then(Node::expr).map(Node::unparen);
    let Some(ty) = created.filter(|c| c.is(Kind::ObjectCreationExpression)).map(|c| ctx.model.ty(c)).filter(|t| t.is_named("System", "ArgumentException", 0))
    else {
        return;
    };
    if ty.def().is_some_and(|d| !d.members().named(helper).is_empty()) {
        let written = created.and_then(Node::ty).map_or("ArgumentException", Node::text);
        let edits = if node.has_comments() || !cslint_rules_base::edits::one_target(ctx) {
            vec![]
        } else {
            vec![replace(node, format!("{written}.{helper}({});", value.text()))]
        };
        ctx.report_fix("UseArgumentExceptionThrowIfMethod", node, format!("Use `ArgumentException.{helper}`"), Safety::Suggestion, edits);
    }
}

/// The names of the parts the type comes apart into.
fn parts<'a>(ty: Ty<'a>) -> Vec<&'a str> {
    if let TyKind::Tuple(elements, names) = ty.kind {
        let named: Vec<&'a str> = names.iter().copied().flatten().collect();
        return if named.len() == elements.len() { named } else { Vec::new() };
    }
    let Some(d) = ty.def() else { return Vec::new() };
    let mut found = d.members().named("Deconstruct").iter().filter(|m| !m.is_static() && m.params.iter().all(|p| p.flags.has(Flags::OUT)));
    match (found.next(), found.next()) {
        (Some(m), None) => m.params.iter().map(|p| p.name).collect(),
        _ => Vec::new(),
    }
}

fn property_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(clause) = node.find(Kind::PropertyPatternClause) else { return };
    let tested = ctx.model.ty(node);
    let holder = node.parent().filter(|p| p.is(Kind::IsPatternExpression)).and_then(Node::expr);
    if let Some(ty) = node.ty() {
        let source = holder.map(|e| ctx.model.ty(e));
        if source.is_some_and(|s| s.is_known() && s.same(ctx.model.ty(ty)) && s.nullable_underlying().is_none()) {
            let end = ty.next_leaf().map_or(ty.end(), Node::start);
            ctx.report_fix("RedundantTypeCheckInPattern", ty, "The value already has this type", Safety::Safe, vec![delete(ty.start()..end)]);
        }
    }
    if node.has(Kind::PositionalPatternClause) {
        return;
    }
    let matched = if let Some(ty) = node.ty() {
        ctx.model.ty(ty)
    } else {
        let governing = node.ancestor_any(&[Kind::SwitchExpression, Kind::IsPatternExpression, Kind::SwitchStatement]).and_then(Node::expr);
        let direct = node.parent().is_some_and(|p| p.is_any(&[Kind::IsPatternExpression, Kind::SwitchExpressionArm, Kind::CaseLabel]));
        governing.filter(|_| direct).map_or(tested, |g| ctx.model.ty(g))
    };
    let names = parts(matched);
    let written: Vec<(Node<'a>, Node<'a>)> = clause.find_all(Kind::Subpattern).filter_map(|s| Some((s.name()?, s.child(Field::Pattern)?))).collect();
    if names.len() < 2 || written.len() != names.len() {
        return;
    }
    let ordered: Option<Vec<(Node<'a>, Node<'a>)>> = names.iter().map(|n| written.iter().find(|(w, _)| w.text().eq_ignore_ascii_case(n)).copied()).collect();
    if let Some(ordered) = ordered {
        let text: Vec<&str> = ordered.iter().map(|(_, p)| p.text()).collect();
        let edits = if clause.has_comments() { vec![] } else { vec![replace(clause, format!("({})", text.join(", ")))] };
        ctx.report_fix("UsePositionalDeconstructionPattern", ordered[0].0, "The parts can be matched by position", Safety::Suggestion, edits);
    }
}

fn append<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (local, value) = if node.is(Kind::LocalDeclarationStatement) {
        let declarators: Vec<Node<'a>> = node.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect();
        let [d] = declarators[..] else { return };
        (ctx.model.declared(d), d.child(Field::Value))
    } else {
        let assignment = node.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=");
        (assignment.and_then(Node::left).and_then(|l| ctx.model.local(l)), assignment.and_then(Node::right))
    };
    let (Some(local), Some(list)) = (local, value.filter(|v| v.is(Kind::CollectionExpression))) else { return };
    let appended = |statement: Node<'a>| {
        let next = statement.next_named().filter(|n| n.is(Kind::ExpressionStatement))?;
        let call = next.expr().filter(|c| c.is(Kind::InvocationExpression))?;
        let access = call.expr().filter(|a| a.is(Kind::MemberAccessExpression) && a.expr().is_some_and(|r| ctx.model.local(r) == Some(local)))?;
        let (name, argument) = (access.name()?, call.args().next().and_then(Node::expr)?);
        let spread = match name.text() {
            "Add" => "",
            "AddRange" => "..",
            _ => return None,
        };
        if call.args().count() != 1 || argument.walk().any(|n| ctx.model.local(n) == Some(local)) {
            return None;
        }
        // A list written on the spot has no type to spread; its elements go in directly.
        let inline = !spread.is_empty() && argument.is(Kind::CollectionExpression);
        if inline && argument.first_named().is_none() {
            return None;
        }
        let text = argument.text();
        let added = if inline { text[1..text.len() - 1].trim().trim_end_matches(',').to_string() } else { format!("{spread}{text}") };
        Some((next, name, added))
    };
    let Some((mut last, name, mut added)) = appended(node) else { return };
    let close = list.last_leaf();
    let filled = list.first_named().is_some();
    let trailing = close.prev_leaf().filter(|p| p.is(Kind::Comma));
    let edits = if ctx.file.has_trivia(node.end()..last.end()) {
        vec![]
    } else {
        while let Some((next, _, more)) = appended(last).filter(|(n, ..)| !ctx.file.has_trivia(last.end()..n.end())) {
            added = format!("{added}, {more}");
            last = next;
        }
        // Replacing the last comma keeps this apart from a fix that removes it.
        let place = trailing.map_or(close.start()..close.start(), |c| c.range());
        let separator = if filled { ", " } else { "" };
        vec![Edit { range: place, text: format!("{separator}{added}") }, delete(node.end()..last.end())]
    };
    ctx.report_fix("AppendToCollectionExpression", name, "Put the element into the collection expression", Safety::Safe, edits);
}

fn culture<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named("System", "String")) else { return };
    let texts = m.params.iter().all(|p| p.ty.is_string());
    let first = m.params.first().is_some_and(|p| p.ty.is_string());
    let number = |i: usize| m.params[i].ty.is(Special::Int32);
    let receiver = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr);
    let folded = receiver.and_then(|r| ctx.model.call(r)).is_some_and(|c| c.name.starts_with("ToLower") || c.name.starts_with("ToUpper"));
    let id = match (m.name, m.params.len()) {
        ("Compare", 2) if texts => "StringCompareIsCultureSpecific.1",
        ("CompareTo", 1) if texts => "StringCompareToIsCultureSpecific",
        ("IndexOf", 1) if texts => "StringIndexOfIsCultureSpecific.1",
        ("LastIndexOf", 1) if texts => "StringLastIndexOfIsCultureSpecific.1",
        ("IndexOf", 2) if first && number(1) => "StringIndexOfIsCultureSpecific.2",
        ("IndexOf", 3) if first && number(1) && number(2) => "StringIndexOfIsCultureSpecific.3",
        ("LastIndexOf", 2) if first && number(1) => "StringLastIndexOfIsCultureSpecific.2",
        ("LastIndexOf", 3) if first && number(1) && number(2) => "StringLastIndexOfIsCultureSpecific.3",
        // `s.ToLower().StartsWith("a")` is another problem.
        ("StartsWith" | "EndsWith", 1) if folded => return,
        ("StartsWith", 1) if texts => "StringStartsWithIsCultureSpecific",
        ("EndsWith", 1) if texts => "StringEndsWithIsCultureSpecific",
        ("Compare", 5) if first && number(1) && number(3) && number(4) => "StringCompareIsCultureSpecific.4",
        ("Compare", 6) if first && number(1) && number(3) && number(4) && m.params[5].ty.is_bool() => {
            match node.args().nth(5).and_then(Node::expr).filter(|e| e.kind().is_literal()).and_then(|e| ctx.model.constant(e)) {
                Some(Const::Bool(false)) => "StringCompareIsCultureSpecific.5",
                Some(Const::Bool(true)) => "StringCompareIsCultureSpecific.6",
                _ => return,
            }
        }
        ("Compare", 3) if first && m.params[2].ty.is_bool() => {
            match node.args().nth(2).and_then(Node::expr).filter(|e| e.kind().is_literal()).and_then(|e| ctx.model.constant(e)) {
                Some(Const::Bool(false)) => "StringCompareIsCultureSpecific.2",
                Some(Const::Bool(true)) => "StringCompareIsCultureSpecific.3",
                _ => return,
            }
        }
        _ => return,
    };
    let comparison = type_name(ctx, node, "System", "StringComparison");
    let named = node.args().any(|a| a.name().is_some());
    let edits = match (id, node.args().last().and_then(Node::expr)) {
        _ if named => vec![],
        ("StringCompareIsCultureSpecific.2", Some(flag)) => vec![replace(flag, format!("{comparison}.Ordinal"))],
        ("StringCompareIsCultureSpecific.3", Some(flag)) => vec![replace(flag, format!("{comparison}.OrdinalIgnoreCase"))],
        ("StringCompareIsCultureSpecific.5", Some(flag)) => vec![replace(flag, format!("{comparison}.Ordinal"))],
        ("StringCompareIsCultureSpecific.6", Some(flag)) => vec![replace(flag, format!("{comparison}.OrdinalIgnoreCase"))],
        ("StringCompareToIsCultureSpecific", Some(other)) => {
            receiver.map(|r| replace(node, format!("string.CompareOrdinal({}, {})", r.text(), other.text()))).into_iter().collect()
        }
        (_, Some(last)) => vec![insert(last.end(), format!(", {comparison}.Ordinal"))],
        _ => vec![],
    };
    ctx.report_fix(id, node, "The result depends on the user's culture; pass a `StringComparison`", Safety::Suggestion, edits);
}

/// For [`super::solution`]: whether the class could be sealed without touching anything else.
pub fn can_be_sealed<'a>(t: cslint_lint::semantic::symbol::TypeRef<'a>) -> bool {
    t.kind == TypeKind::Class
        && !t.is_static()
        && !t.is_abstract()
        && !t.is_sealed()
        && !t.members().all.iter().any(|m| m.is_overridable() && !m.is_override() && !m.flags.has(Flags::SYNTHESIZED))
}
