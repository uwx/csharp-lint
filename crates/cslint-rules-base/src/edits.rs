//! Edits that many fixes have in common.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef, Special, TypeKind, TypeRef};
use cslint_lint::semantic::ty::{Ann, Ty, TyKind};
use cslint_lint::semantic::world::Named;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Ctx, Edit, delete, replace};

/// Removes a word such as a modifier together with the space after it.
pub fn without_word<'a>(node: Node<'a>) -> Edit {
    let end = node.next_leaf().map_or(node.end(), Node::start);
    let same_line = node.file().slice(node.end()..end).trim_matches([' ', '\t']).is_empty();
    delete(node.start()..if same_line { end } else { node.end() })
}

/// Removes an element of a comma separated list and one of the commas around it.
pub fn without_element<'a>(node: Node<'a>) -> Edit {
    let before = node.prev_sibling().filter(|s| s.is(Kind::Comma));
    let after = node.next_sibling().filter(|s| s.is(Kind::Comma));
    match (before, after) {
        (Some(comma), _) => delete(comma.start()..node.end()),
        (None, Some(comma)) => delete(node.start()..comma.next_leaf().map_or(comma.end(), Node::start)),
        _ => delete(node.range()),
    }
}

/// Removes an attribute, and its brackets when nothing else is in them.
pub fn without_attribute<'a>(attribute: Node<'a>) -> Edit {
    let Some(list) = attribute.parent().filter(|l| l.is(Kind::AttributeList)) else { return without_element(attribute) };
    if list.find_all(Kind::Attribute).count() > 1 {
        return without_element(attribute);
    }
    let lines = super::statements::whole_lines(list);
    if lines == list.range() { without_word(list) } else { delete(lines) }
}

/// Replaces a node, keeping its text apart from a word right in front of it.
pub fn replace_apart<'a>(node: Node<'a>, text: &str) -> Edit {
    let joins = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let before = node.file().slice(0..node.start()).chars().next_back();
    let after = node.file().slice(node.end()..node.file().text.len() as u32).chars().next();
    let left = if joins(before) && joins(text.chars().next()) { " " } else { "" };
    let right = if joins(after) && joins(text.chars().next_back()) { " " } else { "" };
    replace(node, format!("{left}{text}{right}"))
}

/// Replaces an expression by one with an operator, in parentheses where the surroundings could tear it apart.
pub fn replace_operation<'a>(node: Node<'a>, text: &str) -> Edit {
    let alone = node.parent().is_none_or(|p| {
        let list = [Kind::Argument, Kind::ParenthesizedExpression, Kind::VariableDeclarator, Kind::ArrowExpressionClause, Kind::LambdaExpression];
        p.kind().is_statement() || p.is_any(&list) || p.is(Kind::AssignmentExpression) || p.is(Kind::BinaryExpression) && matches!(p.op(), "&&" | "||")
    });
    replace_apart(node, &if alone { text.to_string() } else { format!("({text})") })
}

/// The text of an expression that a member access or call can follow.
pub fn receiver<'a>(node: Node<'a>) -> String {
    let simple = [
        Kind::Identifier,
        Kind::GenericName,
        Kind::MemberAccessExpression,
        Kind::InvocationExpression,
        Kind::ElementAccessExpression,
        Kind::ObjectCreationExpression,
        Kind::ParenthesizedExpression,
        Kind::This,
        Kind::Base,
        Kind::TypeofExpression,
        Kind::StringLiteral,
    ];
    if node.is_any(&simple) { node.text().to_string() } else { format!("({})", node.text()) }
}

/// Removes a declaration with its line, unless a comment or attribute list in front of it would be left behind.
pub fn without_declaration<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Edit> {
    let from = node.prev_leaf().map_or(0, Node::end);
    if ctx.file.has_trivia(from..node.start()) { vec![] } else { vec![delete(super::statements::whole_lines(node))] }
}

/// `_ = value;` for a statement whose result is not needed, or nothing where the value does nothing.
/// `None` when the value gets its type from what the statement assigns to.
pub fn discard<'a>(ctx: &Ctx<'a, '_>, statement: Node<'a>, value: Node<'a>) -> Option<Edit> {
    let mut inner = value.unparen();
    while inner.is(Kind::PostfixUnaryExpression) && inner.op() == "!" {
        inner = inner.expr()?.unparen();
    }
    let group =
        inner.is_any(&[Kind::Identifier, Kind::GenericName, Kind::MemberAccessExpression]) && matches!(ctx.model.sym(inner), Sym::Member(m) if m.is_method());
    let idle = inner.is(Kind::NullLiteral)
        || inner.is(Kind::DefaultExpression) && inner.ty().is_none()
        || inner.kind().is_lambda()
        || group && inner.expr().is_none_or(steady);
    if idle {
        return Some(delete(super::statements::whole_lines(statement)));
    }
    let untyped = [
        Kind::ImplicitObjectCreationExpression,
        Kind::CollectionExpression,
        Kind::InitializerExpression,
        Kind::ConditionalExpression,
        Kind::SwitchExpression,
        Kind::StackallocExpression,
        Kind::RefExpression,
        Kind::ThrowExpression,
    ];
    (!group && !inner.is_any(&untyped)).then(|| replace(statement, format!("_ = {};", value.text())))
}

/// How code at a node can name a type: by its name alone if that resolves, otherwise in full.
pub fn type_name<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, namespace: &str, name: &str) -> String {
    let env = ctx.project.env(node, ctx.model.enclosing_type(node));
    match env.simple(ctx.file, name, 0) {
        Some(Named::Type(t)) if t.is_named(namespace, name) => name.to_string(),
        _ if namespace.is_empty() => name.to_string(),
        _ => format!("{namespace}.{name}"),
    }
}

/// A name for a new variable or field that nothing in the file uses.
pub fn fresh_name<'a>(node: Node<'a>, wanted: &str) -> String {
    fresh_name_after(node, wanted, 0)
}

/// The same when other fixes of this pass already claim the first `claimed` names.
pub fn fresh_name_after<'a>(node: Node<'a>, wanted: &str, claimed: usize) -> String {
    let taken = |name: &str| node.file().root().walk().any(|n| n.is(Kind::Identifier) && n.text() == name);
    let numbered = (1..).map(|i| format!("{wanted}{i}"));
    std::iter::once(wanted.to_string()).chain(numbered).filter(|n| !taken(n)).nth(claimed).unwrap_or_default()
}

/// Reading it again gives the same value without doing anything else.
pub fn steady<'a>(node: Node<'a>) -> bool {
    let node = node.unparen();
    node.is_any(&[Kind::Identifier, Kind::This]) || node.kind().is_literal() || node.is(Kind::MemberAccessExpression) && node.expr().is_some_and(steady)
}

/// The only statement of a branch.
pub fn only_statement<'a>(branch: Node<'a>) -> Option<Node<'a>> {
    if !branch.is(Kind::Block) {
        return Some(branch);
    }
    let mut inner = branch.named();
    inner.next().filter(|_| inner.next().is_none())
}

/// `using var x = y;` for `using (var x = y) { … }` at the end of a block, whose statements move out one level.
pub fn using_declaration<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Edit> {
    let Some(word) = node.children().find(|c| c.is(Kind::KwUsing)) else { return vec![] };
    let (Some(declaration), Some(body)) = (node.find(Kind::VariableDeclaration), node.body().filter(|b| b.is(Kind::Block))) else { return vec![] };
    // The names move into the enclosing block, where another local of the same name would clash.
    let names: Vec<&str> = declaration.find_all(Kind::VariableDeclarator).filter_map(Node::name).map(Node::text).collect();
    if names.is_empty() {
        return vec![];
    }
    let Some(function) = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration()) else { return vec![] };
    if ctx.model.locals().any(|l| names.contains(&l.name) && !node.contains(l.decl) && function.contains(l.decl)) {
        return vec![];
    }
    let (open, close) = (body.first_leaf(), body.last_leaf());
    // Lines inside of strings must not move.
    let spans = |n: Node<'a>| n.text().contains('\n');
    if body.leaves().any(spans) || body.is_single_line() || close.prev_leaf().is_some_and(|p| p.end_line() == close.line()) {
        return vec![];
    }
    let own = ctx.file.indent_at(node.start()).len();
    let mut edits = vec![Edit { range: word.end()..declaration.start(), text: " ".into() }, Edit { range: declaration.end()..open.end(), text: ";".into() }];
    for line in open.line() + 1..close.line() {
        let range = ctx.file.line_range(line);
        let indent = ctx.file.indent_at(range.start).len();
        let step = if ctx.file.slice(range.clone()).starts_with('\t') { 1 } else { 4 };
        if indent >= own + step {
            edits.push(delete(range.start..range.start + step as u32));
        }
    }
    edits.push(delete(ctx.file.line_range(close.line()).start..ctx.file.line_range(close.line()).end));
    edits
}

/// `!(x is T)` as `x is not T`, for tests that declare nothing.
pub fn negated_test<'a>(negation: Node<'a>) -> Vec<Edit> {
    let Some(test) = negation.expr().map(Node::unparen) else { return vec![] };
    let simple = test.is(Kind::IsExpression)
        || test.child(cslint_lint::syntax::Field::Pattern).is_some_and(|p| p.is_any(&[Kind::ConstantPattern, Kind::TypePattern, Kind::RecursivePattern]));
    match test.find(Kind::KwIs).filter(|_| simple && !test.descendants().any(|n| n.is(Kind::DeclarationPattern))) {
        Some(is) => vec![delete(negation.start()..test.start()), cslint_lint::insert(is.end(), " not"), delete(test.end()..negation.end())],
        None => vec![],
    }
}

/// Whether a conditional or switch expression of these values has the type each value had on its own.
pub fn one_type<'a>(ctx: &Ctx<'a, '_>, values: &[Node<'a>]) -> bool {
    let empty = |v: &Node<'a>| v.is_any(&[Kind::NullLiteral, Kind::ThrowExpression]) || v.is(Kind::DefaultExpression) && v.ty().is_none();
    let mut typed = values.iter().filter(|v| !empty(v)).map(|v| ctx.model.ty(*v));
    let Some(first) = typed.next().filter(|t| t.is_known() && !t.has_error()) else { return false };
    let all = values.iter().filter(|v| !empty(v)).count() == values.len();
    typed.all(|t| t.same(first)) && (all || !first.is_value_type() || first.nullable_underlying().is_some())
}

/// An operand of `?:`, in parentheses where it would otherwise extend too far.
pub fn operand<'a>(node: Node<'a>) -> String {
    if node.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression]) {
        format!("({})", node.text())
    } else {
        node.text().to_string()
    }
}

/// `int f(int x) => x;` for `Func<int, int> f = x => x;`.
pub fn local_function<'a>(ctx: &Ctx<'a, '_>, statement: Node<'a>, name: &str, ty: Node<'a>, lambda: Node<'a>, uses: &[Node<'a>]) -> Vec<Edit> {
    let delegate = ctx.model.ty(ty);
    let action = delegate.def().is_some_and(|d| d.is_named("System", "Action"));
    if !action && !delegate.def().is_some_and(|d| d.is_named("System", "Func")) || !lambda.is(Kind::LambdaExpression) {
        return vec![];
    }
    // Anywhere else the variable is a value of the delegate type, which a method group only becomes by conversion.
    if !uses.iter().all(|u| u.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(*u) && !p.args().any(|a| a.name().is_some()))) {
        return vec![];
    }
    let types: Vec<&str> = ty.find(Kind::TypeArgumentList).map(|l| l.named().map(Node::text).collect()).unwrap_or_default();
    let (inputs, result) = if action { (&types[..], "void") } else { (&types[..types.len().saturating_sub(1)], types.last().copied().unwrap_or("void")) };
    let names: Vec<&str> = lambda.params().map(|p| p.name().map_or(p.text(), Node::text)).collect();
    let repeated = names.iter().enumerate().any(|(i, n)| names[..i].contains(n));
    if names.len() != inputs.len() || repeated || lambda.params().any(|p| p.child(cslint_lint::syntax::Field::Value).is_some()) {
        return vec![];
    }
    let Some(body) = lambda.body() else { return vec![] };
    let word = |k: Kind, text: &'static str| if lambda.has(k) || lambda.has_modifier(text.trim()) { text } else { "" };
    let params: Vec<String> = inputs.iter().zip(&names).map(|(t, n)| format!("{t} {n}")).collect();
    let head = format!("{}{}{result} {name}({})", word(Kind::KwStatic, "static "), word(Kind::KwAsync, "async "), params.join(", "));
    if body.is(Kind::Block) {
        let gap = if body.line() > lambda.line() { ctx.file.slice(body.first_leaf().prev_leaf().map_or(body.start(), Node::end)..body.start()) } else { " " };
        vec![Edit { range: statement.start()..body.start(), text: format!("{head}{gap}") }, delete(body.end()..statement.end())]
    } else {
        vec![Edit { range: statement.start()..body.start(), text: format!("{head} => ") }]
    }
}

/// Gives a field that only `lock` uses the type made for that.
pub fn to_lock<'a>(ctx: &Ctx<'a, '_>, declarator: Node<'a>) -> Vec<Edit> {
    let Some(ty) = declarator.parent().filter(|d| one_target(ctx) && d.find_all(Kind::VariableDeclarator).count() == 1).and_then(Node::ty) else {
        return vec![];
    };
    let name = type_name(ctx, declarator, "System.Threading", "Lock");
    let created = declarator.child(cslint_lint::syntax::Field::Value).filter(|v| v.is(Kind::ObjectCreationExpression)).and_then(Node::ty);
    std::iter::once(ty).chain(created).map(|t| replace(t, name.clone())).collect()
}

/// Removes a field, unless computing its value may matter.
pub fn without_field<'a>(ctx: &Ctx<'a, '_>, declarator: Node<'a>) -> Vec<Edit> {
    let value = declarator.child(cslint_lint::syntax::Field::Value);
    let Some(list) = declarator.parent().filter(|_| value.is_none_or(|v| ctx.model.constant(v).is_some() || v.is(Kind::NullLiteral))) else { return vec![] };
    if list.find_all(Kind::VariableDeclarator).count() > 1 {
        return vec![without_element(declarator)];
    }
    list.parent().map_or(vec![], |field| without_declaration(ctx, field))
}

/// Removes an operator, leaving a space where words would run together.
pub fn without_operator<'a>(op: Node<'a>) -> Edit {
    let words = op.next_leaf().is_some_and(|n| n.start() == op.end() && n.text().starts_with(char::is_alphabetic));
    Edit { range: op.range(), text: if words { " ".into() } else { String::new() } }
}

/// Whether the code compiles for only one framework, and that one was analyzed. Others may lack what a fix wants to call.
pub fn one_target<'a>(ctx: &Ctx<'a, '_>) -> bool {
    !ctx.project.shared.get().is_some_and(|s| s.contains(&ctx.file.path))
        && !ctx.project.has_older_framework()
        && !ctx.project.info.properties.get("targetframeworks").is_some_and(|t| t.split(';').filter(|t| !t.trim().is_empty()).count() > 1)
}

/// Whether imports and names mean the same in every build: other frameworks may use the other side of an `#if`.
pub fn same_everywhere<'a>(ctx: &Ctx<'a, '_>) -> bool {
    !ctx.project.shared.get().is_some_and(|s| s.contains(&ctx.file.path)) && (one_target(ctx) || !ctx.file.text.contains("#if "))
}

/// Cases for the enum members a `switch` without `default` leaves out. They do what happened before: nothing.
pub fn enum_cases<'a>(ctx: &Ctx<'a, '_>, switch: Node<'a>, def: TypeRef<'a>, constants: &[Node<'a>]) -> Vec<Edit> {
    if !def.is_enum() || def.container.is_some() {
        return vec![];
    }
    let mut handled: Vec<i128> = constants.iter().filter_map(|c| ctx.model.constant(*c).and_then(Const::as_int)).collect();
    let name = type_name(ctx, switch, def.namespace, def.name);
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(switch.start()));
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let mut text = String::new();
    for m in def.members().all.iter().filter(|m| m.kind == MemberKind::EnumMember) {
        // Two names of one value cannot both have a case.
        if let Some(v) = m.constant().and_then(Const::as_int).filter(|v| !handled.contains(v)) {
            handled.push(v);
            text += &format!("{indent}{step}case {name}.{}:{nl}", m.name);
        }
    }
    if text.is_empty() {
        return vec![];
    }
    text += &format!("{indent}{step}{step}break;{nl}");
    let close = switch.last_leaf();
    let line = ctx.file.line_range(close.line());
    if ctx.file.slice(line.start..close.start()).trim().is_empty() {
        vec![cslint_lint::insert(line.start, text)]
    } else {
        vec![cslint_lint::insert(close.start(), format!("{nl}{text}{indent}"))]
    }
}

/// An edit without effect that all fixes adding a name to one member share, so that only one of them applies at a time.
pub fn claim<'a>(node: Node<'a>) -> Edit {
    let member = node.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::GlobalStatement));
    let first = member.unwrap_or(node.file().root()).first_leaf();
    replace(first, first.text())
}

/// A variable name for a value of the type.
pub fn value_name<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> String {
    let ty = ctx.model.ty(node);
    let name = match ty.def() {
        _ if ty.is_string() => "text".to_string(),
        _ if ty.is_bool() => "flag".to_string(),
        _ if ty.is_numeric() => "number".to_string(),
        Some(d) if ty.special().keyword().is_none() => {
            let bare = d.name.strip_prefix('I').filter(|r| d.is_interface() && r.starts_with(char::is_uppercase)).unwrap_or(d.name);
            let mut chars = bare.chars();
            chars.next().map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
        }
        _ => "typed".to_string(),
    };
    let word = !name.starts_with(char::is_alphabetic)
        || [
            "delegate",
            "event",
            "object",
            "string",
            "enum",
            "lock",
            "namespace",
            "operator",
            "params",
            "switch",
            "class",
            "decimal",
            "field",
            "value",
            "record",
        ]
        .contains(&name.as_str());
    fresh_name(node, if word { "typed" } else { &name })
}

/// Leaves only one line break between two tokens.
pub fn close_gap<'a>(ctx: &Ctx<'a, '_>, token: Node<'a>, next: Node<'a>) -> Vec<Edit> {
    vec![Edit { range: token.end()..ctx.file.line_range(next.line()).start, text: ctx.file.newline().into() }]
}

/// Joins two branches that do the same: `if (a || b)`, dropping what stands between them.
pub fn either<'a>(first: Node<'a>, first_body: Node<'a>, second: Node<'a>, second_body: Node<'a>) -> Vec<Edit> {
    // Variables that only one of the conditions sets cannot be used in the branch.
    if [first, second]
        .iter()
        .any(|c| c.walk().any(|n| n.is_any(&[Kind::DeclarationPattern, Kind::VarPattern, Kind::DeclarationExpression, Kind::RecursivePattern])))
    {
        return vec![];
    }
    let part = |n: Node<'a>| {
        let loose =
            n.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression]) || n.is(Kind::BinaryExpression) && n.op() == "??";
        if loose { format!("({})", n.text()) } else { n.text().to_string() }
    };
    vec![replace(first, format!("{} || {}", part(first), part(second))), delete(first_body.end()..second_body.end())]
}

/// `{ A.B: 1 }` for `{ A: { B: 1 } }`.
pub fn dotted_pattern<'a>(outer: Node<'a>) -> Vec<Edit> {
    let inner = outer.child(cslint_lint::syntax::Field::Pattern).filter(|p| p.is(Kind::RecursivePattern) && p.named().count() == 1);
    let Some((inner, clause)) = inner.and_then(|p| Some((p, p.find(Kind::PropertyPatternClause)?))) else { return vec![] };
    let mut parts = clause.find_all(Kind::Subpattern);
    let (Some(only), None, Some(name)) = (parts.next(), parts.next(), outer.name()) else { return vec![] };
    if only.name().is_none() {
        return vec![];
    }
    vec![Edit { range: name.end()..only.start(), text: ".".into() }, delete(only.end()..inner.end())]
}

/// Whether something in `scope` is only allowed in unsafe code. Also true where a type did not resolve.
pub fn needs_unsafe<'a>(ctx: &Ctx<'a, '_>, scope: Node<'a>) -> bool {
    scope.walk().any(|n| {
        n.is_any(&[Kind::PointerType, Kind::FunctionPointerType, Kind::FixedStatement])
            || n.is(Kind::PrefixUnaryExpression) && matches!(n.op(), "*" | "&")
            || n.is(Kind::SizeofExpression) && ctx.model.constant(n).is_none()
            || n.kind().is_expression() && (ctx.model.ty(n).is_pointer() || matches!(ctx.model.ty(n).kind, TyKind::FnPointer(_)))
            || n.is(Kind::InvocationExpression)
                && ctx.model.call(n).map_or(ctx.model.ty(n).is_error(), |m| m.params.iter().any(|p| p.ty.is_pointer()) || m.ty.is_pointer())
            || n.is(Kind::FieldDeclaration) && n.has_modifier("fixed")
            || n.has_error()
    })
}

/// Moves what the only constructor does into the type's parameter list and the members' initializers.
pub fn primary_constructor<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, constructor: Node<'a>, assignments: &[(MemberRef<'a>, Node<'a>)]) -> Vec<Edit> {
    let Some(params) = constructor.child(cslint_lint::syntax::Field::Parameters) else { return vec![] };
    // Initializers are only in unsafe code when the type is.
    if constructor.has_modifier("unsafe") && !node.ancestors().chain([node]).any(|a| a.has_modifier("unsafe")) {
        return vec![];
    }
    // A comment above the constructor would describe the next member instead.
    let above = constructor.first_leaf().prev_leaf().map_or(0, |p| ctx.file.line_range(p.end_line()).end);
    if above < constructor.start() && ctx.file.has_trivia(above..constructor.start()) {
        return vec![];
    }
    let names: Vec<&str> = constructor.params().filter_map(Node::name).map(Node::text).collect();
    // Elsewhere in the type these names mean something else, which a parameter could hide or capture.
    let elsewhere = node.walk().any(|n| {
        let own = n.is(Kind::Identifier) && names.contains(&n.text()) && !constructor.contains(n);
        own && !n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n)) && ctx.model.local(n).is_none()
    });
    let chained = constructor.find(Kind::ConstructorInitializer);
    // Default values stand outside of the type then and cannot use its constants.
    let owned = |n: Node<'a>| {
        ctx.model.member(n).is_some_and(|m| Some(m.container) == ctx.model.type_at(node)) && !n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression))
    };
    if params.walk().any(owned) {
        return vec![];
    }
    if elsewhere || constructor.has(Kind::AttributeList) || constructor.params().any(|p| p.has(Kind::AttributeList)) || !params.is_single_line() {
        return vec![];
    }
    let after = node.child(cslint_lint::syntax::Field::TypeParameters).or(node.name()).map_or(node.end(), Node::end);
    let mut edits = vec![cslint_lint::insert(after, params.text())];
    if let Some(args) = chained.and_then(|c| c.child(cslint_lint::syntax::Field::Arguments)).filter(|a| a.named().next().is_some()) {
        let base = node.find(Kind::BaseList).and_then(|l| l.named().next()).filter(|b| ctx.model.ty(*b).def().is_some_and(|d| d.is_class()));
        let Some(base) = base else { return vec![] };
        edits.push(cslint_lint::insert(base.end(), args.text()));
    }
    for (i, (m, value)) in assignments.iter().enumerate() {
        let Some(d) = m.decl.filter(|d| assignments[..i].iter().all(|(o, _)| o != m) && d.child(cslint_lint::syntax::Field::Value).is_none()) else {
            return vec![];
        };
        if m.is_field() {
            edits.push(cslint_lint::insert(d.end(), format!(" = {}", value.text())));
        } else {
            edits.push(cslint_lint::insert(d.end(), format!(" = {};", value.text())));
        }
    }
    // The blank line below goes with the constructor.
    let lines = super::statements::whole_lines(constructor);
    let rest = &ctx.file.text[lines.end as usize..];
    let blank = rest.split_inclusive('\n').next().filter(|l| l.trim().is_empty()).map_or(0, str::len) as u32;
    edits.push(delete(lines.start..lines.end + blank));
    edits
}

/// Whether `value` is a struct that this use may change in place: `value.A.B = 1`, `value.Advance()`.
pub fn changed_in_place<'a>(ctx: &Ctx<'a, '_>, value: Node<'a>) -> bool {
    let ty = ctx.model.ty(value);
    if !ty.is_type_param() && !ty.def().is_some_and(|d| d.is_struct() && d.special == Special::None && !d.flags.has(Flags::READONLY)) {
        return false;
    }
    let mut whole = value.outer_paren();
    while let Some(p) = whole.parent().filter(|p| p.is_any(&[Kind::MemberAccessExpression, Kind::ElementAccessExpression]) && p.expr() == Some(whole)) {
        // Members that are not `readonly` themselves may do anything.
        let harmless = ctx.model.member(p).is_some_and(|m| m.is_field() || m.flags.any(Flags::READONLY | Flags::AUTO));
        whole = p.outer_paren();
        if !harmless || access_of(whole) != Use::Read {
            return true;
        }
    }
    false
}

/// The lines between the braces of a block, one level further in or out.
pub fn inner_lines<'a>(ctx: &Ctx<'a, '_>, block: Node<'a>, inwards: bool) -> Option<String> {
    let (open, close) = (block.first_leaf(), block.last_leaf());
    let (first, last) = (ctx.file.line_range(open.line()).end, ctx.file.line_range(close.line()).start);
    // Strings keep their line breaks and the spaces after them.
    let text = block.walk().any(|n| (n.kind().is_string_literal() || n.is(Kind::InterpolatedStringExpression)) && !n.is_single_line());
    if first > last || text || !ctx.file.slice(open.end()..first).trim().is_empty() || !ctx.file.slice(last..close.start()).trim().is_empty() {
        return None;
    }
    let step = if ctx.file.indent_at(open.start()).starts_with('\t') { "\t" } else { "    " };
    let moved = |line: &str| match (line.trim().is_empty(), inwards) {
        (true, _) => line.to_string(),
        (_, true) => format!("{step}{line}"),
        _ => line.strip_prefix(step).unwrap_or(line).to_string(),
    };
    Some(ctx.file.slice(first..last).split_inclusive('\n').map(moved).collect())
}

/// A block whose names could clash with others outside of it.
pub fn declares<'a>(block: Node<'a>) -> bool {
    block.named().any(|s| s.is_any(&[Kind::LocalDeclarationStatement, Kind::LocalFunctionStatement, Kind::LabeledStatement]))
        || block.walk().any(|n| n.is_any(&[Kind::DeclarationPattern, Kind::DeclarationExpression]) || n.child(Field::Designation).is_some())
}

/// Removes a condition that is always the same, and what depends on it.
pub fn settled<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>, mut value: bool) -> Vec<Edit> {
    // Nothing is lost when this is not evaluated.
    let idle = |n: Node<'a>| {
        !n.walk().any(|x| {
            x.is_any(&[
                Kind::InvocationExpression,
                Kind::AssignmentExpression,
                Kind::AwaitExpression,
                Kind::ObjectCreationExpression,
                Kind::ImplicitObjectCreationExpression,
                Kind::ElementAccessExpression,
                Kind::DeclarationPattern,
                Kind::DeclarationExpression,
                Kind::ParenthesizedDesignation,
            ]) || x.child(Field::Designation).is_some()
                || x.is_any(&[Kind::PrefixUnaryExpression, Kind::PostfixUnaryExpression]) && matches!(x.op(), "++" | "--")
        })
    };
    let mut whole = condition.outer_paren();
    while let Some(p) = whole.parent() {
        if p.is(Kind::PrefixUnaryExpression) && p.op() == "!" {
            value = !value;
        } else if p.is(Kind::BinaryExpression) && matches!(p.op(), "&&" | "||") {
            let (Some(l), Some(r)) = (p.left(), p.right()) else { return vec![] };
            let other = if l == whole { r } else { l };
            if value == (p.op() == "&&") {
                return if idle(whole) && ctx.model.ty(other).is_bool() { vec![replace_operation(p, other.text())] } else { vec![] };
            }
            if l != whole && !idle(l) {
                return vec![];
            }
        } else {
            break;
        }
        whole = p.outer_paren();
    }
    let Some(p) = whole.parent().filter(|_| idle(whole)) else { return vec![] };
    let in_block = p.parent().is_some_and(|b| b.is_any(&[Kind::Block, Kind::SwitchSection]));
    if p.is(Kind::ConditionalExpression) && p.condition() == Some(whole) {
        let branch = if value { p.child(Field::Consequence) } else { p.child(Field::Alternative) };
        return branch.filter(|b| ctx.model.ty(*b).same(ctx.model.ty(p))).map(|b| replace_operation(p, b.text())).into_iter().collect();
    }
    if p.is(Kind::IfStatement) && p.condition() == Some(whole) {
        let branch = if value { p.child(Field::Consequence) } else { p.child(Field::Alternative).and_then(Node::body) };
        let Some(branch) = branch else {
            let clause = p.parent().filter(|c| c.is(Kind::ElseClause));
            return match clause.and_then(Node::prev_leaf).zip(clause) {
                Some((before, clause)) => vec![delete(before.end()..clause.end())],
                None if in_block => vec![delete(super::statements::whole_lines(p))],
                None => vec![],
            };
        };
        let lines = Some(branch).filter(|b| in_block && b.is(Kind::Block) && !declares(*b)).and_then(|b| inner_lines(ctx, b, false));
        let range = super::statements::whole_lines(p);
        return match lines {
            Some(text) if range != p.range() => vec![Edit { range, text }],
            _ => vec![replace(p, branch.text())],
        };
    }
    if whole.unparen().is(Kind::BooleanLiteral) { vec![] } else { vec![replace(whole, if value { "true" } else { "false" })] }
}

/// Adds members in front of the closing brace of a type.
pub fn new_members<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, members: &[String]) -> Vec<Edit> {
    let close = node.last_leaf();
    let line = ctx.file.line_range(close.line());
    if members.is_empty() || close.text() != "}" || !ctx.file.slice(line.start..close.start()).trim().is_empty() {
        return vec![];
    }
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let first = close.prev_leaf().is_some_and(|p| p.text() == "{");
    let text: String = members.iter().enumerate().map(|(i, m)| format!("{}{indent}{step}{m}{nl}", if first && i == 0 { "" } else { nl })).collect();
    vec![cslint_lint::insert(line.start, text)]
}

/// Puts an attribute on its own line in front of a declaration.
pub fn with_attribute<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, namespace: &str, name: &str) -> Vec<Edit> {
    let full = type_name(ctx, node, namespace, &format!("{name}Attribute"));
    let first = node.children().next().unwrap_or(node);
    let short = full.strip_suffix("Attribute").unwrap_or(&full);
    vec![cslint_lint::insert(first.start(), format!("[{short}]{}{}", ctx.file.newline(), ctx.file.indent_at(node.start())))]
}

/// Gives a local variable or parameter another name, unless that is taken.
pub fn renamed<'a>(ctx: &Ctx<'a, '_>, function: Node<'a>, name: Node<'a>, local: LocalRef<'a>, wanted: &str) -> Vec<Edit> {
    if function.walk().any(|n| n.is(Kind::Identifier) && n.text() == wanted) {
        return vec![];
    }
    let uses = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && *n != name && i.sym == Sym::Local(local));
    uses.map(|(n, _)| replace(n, wanted)).chain([replace(name, wanted)]).collect()
}

/// `==` and `!=` for a type that overrides `Equals`.
pub fn equality_operators<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: Node<'a>) -> Vec<Edit> {
    let close = node.last_leaf();
    let simple = node.child(Field::TypeParameters).is_none() && close.text() == "}";
    if !simple {
        return vec![];
    }
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let n = name.text();
    let text = format!(
        "{nl}{indent}{step}public static bool operator ==({n} left, {n} right) => left.Equals(right);{nl}{indent}{step}public static bool operator !=({n} left, {n} right) => !left.Equals(right);{nl}"
    );
    let line = ctx.file.line_range(close.line());
    let at = if ctx.file.slice(line.clone()).trim_start().starts_with('}') { line.start } else { close.start() };
    vec![cslint_lint::insert(at, text)]
}

/// A name close to `name` that nothing in the file uses: `name2`, `name3`...
pub fn fresh_variant<'a>(node: Node<'a>, name: &str) -> String {
    let taken = |candidate: &str| node.file().root().walk().any(|n| n.is(Kind::Identifier) && n.text() == candidate);
    (2..).map(|i| format!("{name}{i}")).find(|c| !taken(c)).unwrap_or_else(|| format!("{name}2"))
}

/// How code at `at` can name a type: short if that resolves, otherwise qualified.
pub fn spell_type<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, ty: Ty<'a>) -> String {
    let suffix = if ty.ann == Ann::Nullable && ty.is_reference_type() { "?" } else { "" };
    match ty.kind {
        TyKind::Named(d, args) if d.container.is_none() && d.special.keyword().is_none() => {
            let own = args.len().saturating_sub(d.arity);
            let mut text = d.name.to_string();
            if d.arity > 0 {
                let list: Vec<String> = args[own..].iter().map(|a| spell_type(ctx, at, *a)).collect();
                text.push_str(&format!("<{}>", list.join(", ")));
            }
            let env = ctx.project.env(at, ctx.model.enclosing_type(at));
            let known = matches!(env.simple(ctx.file, d.name, d.arity), Some(Named::Type(t)) if t == d);
            if !known && !d.namespace.is_empty() { format!("{}.{text}{suffix}", d.namespace) } else { format!("{text}{suffix}") }
        }
        TyKind::Array(element, rank) => format!("{}[{}]", spell_type(ctx, at, element), ",".repeat(usize::from(rank).saturating_sub(1))),
        _ => ty.display(),
    }
}

/// Whether a member initializer is allowed where the member is declared.
pub fn can_initialize<'a>(m: MemberRef<'a>) -> bool {
    m.container.kind != TypeKind::Struct || m.container.members().named(".ctor").iter().any(|c| c.decl.is_some())
}
