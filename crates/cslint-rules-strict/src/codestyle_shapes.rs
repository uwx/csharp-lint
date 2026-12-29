//! `IDExxxx` rules about code that has a shorter or clearer form.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, Special};
use cslint_lint::semantic::ty::TyKind;
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::usage::access_expression;
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::compiler_signatures::attribute_is;
use cslint_rules_base::statements::whole_lines;

const TESTS: &[Kind] = &[Kind::IsExpression, Kind::IsPatternExpression];

pub const CHECKS: &[Check] = &[
    Check { ids: &["IDE0009"], kinds: &[Kind::Identifier, Kind::GenericName], run: missing_this },
    Check { ids: &["IDE0016"], kinds: &[Kind::IfStatement], run: throw_expression },
    Check { ids: &["IDE0035"], kinds: &[Kind::Block], run: unreachable_code },
    Check { ids: &["IDE0033"], kinds: &[Kind::MemberAccessExpression], run: tuple_item },
    Check { ids: &["IDE0042"], kinds: &[Kind::VariableDeclarator, Kind::ForeachStatement], run: deconstruct },
    Check { ids: &["IDE0043"], kinds: &[Kind::InvocationExpression], run: placeholders },
    Check { ids: &["IDE0064", "IDE0250"], kinds: &[Kind::StructDeclaration, Kind::RecordDeclaration], run: read_only_struct },
    Check { ids: &["IDE0073", "IDE0211", "IDE0241", "UnusedNullableDirective"], kinds: &[Kind::CompilationUnit], run: whole_file },
    Check { ids: &["IDE0076", "IDE0077"], kinds: &[Kind::Attribute], run: global_suppression },
    Check { ids: &["IDE0080", "IDE0150"], kinds: TESTS, run: type_test },
    Check { ids: &["IDE0110"], kinds: &[Kind::DeclarationPattern], run: idle_discard },
    Check { ids: &["IDE0121"], kinds: &[Kind::InvocationExpression], run: linq_type_cast },
    Check { ids: &["IDE0221"], kinds: &[Kind::CastExpression], run: hidden_cast },
    Check { ids: &["IDE0210"], kinds: &[Kind::MethodDeclaration], run: top_level },
    Check { ids: &["IDE0260"], kinds: &[Kind::BinaryExpression, Kind::IsPatternExpression], run: cast_and_compare },
    Check { ids: &["IDE0270"], kinds: &[Kind::IfStatement], run: coalesce },
    Check { ids: &["IDE0280"], kinds: &[Kind::Attribute], run: named_parameter },
    Check { ids: &["IDE0302"], kinds: &[Kind::StackallocExpression], run: stack_collection },
    Check { ids: &["IDE0304"], kinds: &[Kind::LocalDeclarationStatement], run: builder },
    Check { ids: &["IDE0340"], kinds: &[Kind::InvocationExpression], run: unbound_name },
    Check { ids: &["IDE0350"], kinds: &[Kind::LambdaExpression], run: implicit_parameters },
    Check { ids: &["IDE0360"], kinds: &[Kind::AccessorDeclaration], run: automatic_accessor },
    Check { ids: &["IDE0380"], kinds: &[Kind::Modifier], run: idle_unsafe },
    Check { ids: &["IDE0390", "IDE0391"], kinds: &[Kind::Modifier], run: idle_async },
    Check { ids: &["UnusedLocalFunction"], kinds: &[Kind::LocalFunctionStatement], run: unused_local_function },
];

fn prefers(ctx: &Ctx, key: &str) -> bool {
    ctx.option(key).is_none_or(|v| v.eq_ignore_ascii_case("true"))
}

fn uses(ctx: &Ctx, local: LocalRef) -> Vec<Node> {
    let own = local.decl.name();
    ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != own).map(|(n, _)| n).collect()
}

fn missing_this(ctx: &mut Ctx, node: Node) {
    let options = ["field", "property", "method", "event"].map(|k| {
        let key = match k {
            "field" => "dotnet_style_qualification_for_field",
            "property" => "dotnet_style_qualification_for_property",
            "method" => "dotnet_style_qualification_for_method",
            _ => "dotnet_style_qualification_for_event",
        };
        ctx.option(key).is_some_and(|v| v.eq_ignore_ascii_case("true"))
    });
    if options == [false; 4] {
        return;
    }
    let Some(m) = ctx.model.member(node).filter(|m| !m.is_static() && !m.is_const()) else { return };
    let wanted = match m.kind {
        MemberKind::Field => options[0],
        MemberKind::Property => options[1],
        MemberKind::Method => options[2],
        // Only subscriptions name the event; everything else reads the delegate behind it.
        MemberKind::Event => options[3] && node.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && matches!(p.op(), "+=" | "-=")),
        _ => false,
    };
    let alone = access_expression(node) == node && m.decl.is_none_or(|d| d.name() != Some(node) && !d.is(Kind::LocalFunctionStatement));
    // Initializers and patterns name members of another object, and nothing exists yet before the constructor runs.
    let elsewhere = node.parent().is_some_and(|p| {
        p.is_any(&[Kind::Subpattern, Kind::QualifiedName, Kind::Attribute, Kind::ConstructorInitializer, Kind::MemberBindingExpression])
            || p.is(Kind::AssignmentExpression) && p.parent_kind() == Kind::InitializerExpression && p.left() == Some(node)
    });
    let early = node.ancestors().any(|a| a.is_any(&[Kind::ConstructorInitializer, Kind::AttributeList]))
        || node.ancestors().take_while(|a| !a.kind().is_function_boundary()).any(|a| a.is(Kind::FieldDeclaration));
    let named = node.ancestors().any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"));
    if wanted && alone && !elsewhere && !early && !named && node.ancestor_any(&[Kind::LocalFunctionStatement]).is_none_or(|f| !f.has_modifier("static")) {
        ctx.report_fix("IDE0009", node, format!("Write `this.{}`", node.text()), Safety::Safe, vec![insert(node.start(), "this.")]);
    }
}

/// The only statement of a branch.
fn only(body: Option<Node>) -> Option<Node> {
    let body = body?;
    if !body.is(Kind::Block) {
        return Some(body);
    }
    let mut statements = body.named();
    statements.next().filter(|_| statements.next().is_none())
}

/// The operand compared with `null`, and whether a pattern does it.
fn null_test(ctx: &Ctx, condition: Node) -> Option<(Node, bool)> {
    let c = condition.unparen();
    if c.is(Kind::IsPatternExpression) {
        return c.expr().filter(|_| c.child(Field::Pattern).is_some_and(|p| p.text() == "null")).map(|e| (e, true));
    }
    let (l, r) = (c.left()?, c.right()?);
    let null = |e: Node| ctx.model.constant(e) == Some(&Const::Null);
    let operand = if null(r) {
        l
    } else if null(l) {
        r
    } else {
        return None;
    };
    (c.is(Kind::BinaryExpression) && c.op() == "==").then_some((operand, false))
}

fn throw_expression(ctx: &mut Ctx, node: Node) {
    if !prefers(ctx, "csharp_style_throw_expression") || node.child(Field::Alternative).is_some() {
        return;
    }
    let Some(throw) = only(node.child(Field::Consequence)).filter(|t| t.is(Kind::ThrowStatement) && t.expr().is_some()) else { return };
    let Some((tested, false)) = node.condition().and_then(|c| null_test(ctx, c)) else { return };
    let Some(local) = ctx.model.local(tested.unparen()) else { return };
    let mut next = node.next_named();
    while let Some(s) = next {
        let mentions = s.walk().any(|n| ctx.model.local(n) == Some(local));
        if !mentions {
            next = s.next_named();
            continue;
        }
        let assigned = s.expr().filter(|a| s.is(Kind::ExpressionStatement) && a.is(Kind::AssignmentExpression) && a.op() == "=");
        let direct = assigned.and_then(Node::right).is_some_and(|r| ctx.model.local(r) == Some(local));
        if direct && !assigned.and_then(Node::left).is_some_and(|l| l.walk().any(|n| ctx.model.local(n) == Some(local))) {
            let value = assigned.and_then(Node::right).zip(throw.expr());
            let edits = value.map_or(vec![], |(v, e)| {
                vec![insert(v.end(), format!(" ?? throw {}", e.text())), delete(node.start()..node.next_named().map_or(node.end(), Node::start))]
            });
            // Statements in between would run before the test.
            let safety = if node.next_named() == Some(s) { Safety::Safe } else { Safety::Suggestion };
            let nullable = ctx.model.ty(tested).nullable_underlying().is_some();
            ctx.report_fix("IDE0016", throw, "The assignment can throw by itself: `x ?? throw …`", safety, if nullable { vec![] } else { edits });
        }
        return;
    }
}

fn tuple_item(ctx: &mut Ctx, node: Node) {
    if !prefers(ctx, "dotnet_style_explicit_tuple_names") {
        return;
    }
    let (Some(e), Some(name)) = (node.expr(), node.name()) else { return };
    let Some(index) = name.text().strip_prefix("Item").and_then(|n| n.parse::<usize>().ok()) else { return };
    let TyKind::Tuple(_, names) = ctx.model.ty(e).kind else { return };
    if let Some(given) = index.checked_sub(1).and_then(|i| names.get(i).copied().flatten()).filter(|n| *n != name.text()) {
        ctx.report_fix("IDE0033", name, format!("This element is called `{given}`"), Safety::Safe, vec![replace(name, given)]);
    }
}

fn deconstruct(ctx: &mut Ctx, node: Node) {
    if !prefers(ctx, "csharp_style_deconstructed_variable_declaration") {
        return;
    }
    let (Some(local), Some(name)) = (ctx.model.declared(node), node.name()) else { return };
    let single = node.is(Kind::ForeachStatement)
        || node.parent().is_some_and(|d| d.parent_kind() == Kind::LocalDeclarationStatement && d.find_all(Kind::VariableDeclarator).count() == 1)
            && node.child(Field::Value).is_some();
    let TyKind::Tuple(elements, names) = local.ty.kind else { return };
    let names: Vec<&str> = names.iter().copied().flatten().collect();
    // Anonymous types look like tuples here but cannot be taken apart.
    let anonymous = node.child(Field::Value).or_else(|| node.expr()).is_some_and(|v| v.walk().any(|n| n.is(Kind::AnonymousObjectCreationExpression)));
    if !single || anonymous || names.len() != elements.len() {
        return;
    }
    let found = uses(ctx, local);
    let parts = found.iter().all(|n| {
        let access = n.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(*n));
        access.and_then(Node::name).is_some_and(|m| names.contains(&m.text()))
    });
    let taken = ctx.model.locals().any(|l| l != local && l.function() == local.function() && names.contains(&l.name));
    if parts && !found.is_empty() && !taken {
        let ty = if node.is(Kind::ForeachStatement) { node.ty() } else { node.parent().and_then(Node::ty) };
        let edits = ty.map_or(vec![], |ty| {
            let mut edits = vec![Edit { range: ty.start()..name.end(), text: format!("var ({})", names.join(", ")) }];
            edits.extend(found.iter().filter_map(|n| n.parent()).filter_map(|a| Some(replace(a, a.name()?.text()))));
            edits
        });
        ctx.report_fix("IDE0042", name, format!("Take it apart right away: `var ({}) = …`", names.join(", ")), Safety::Safe, edits);
    }
}

fn placeholders(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.call(node).filter(|m| m.name == "Format" && m.container.is_named("System", "String")) else { return };
    let args: Vec<Node> = node.args().filter_map(Node::expr).collect();
    let Some(position) = m.params.iter().position(|p| p.name == "format") else { return };
    let Some(format) = args.get(position).copied().filter(|f| f.is(Kind::StringLiteral)) else { return };
    let values = &args[position + 1..];
    // An array holds any number of values.
    if values.len() == 1 && ctx.model.ty(values[0]).element().is_some() {
        return;
    }
    let text = format.text();
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut wrong = Vec::new();
    while i < bytes.len() {
        if bytes[i] != b'{' {
            i += 1;
            continue;
        }
        if bytes.get(i + 1) == Some(&b'{') {
            i += 2;
            continue;
        }
        let Some(close) = text[i..].find('}') else { break };
        let inner = text[i + 1..i + close].split([',', ':']).next().unwrap_or("").trim();
        if inner.parse::<usize>().map_or(true, |n| n >= values.len()) {
            wrong.push(format.start() + i as u32..format.start() + (i + close) as u32 + 1);
        }
        i += close + 1;
    }
    for at in wrong {
        ctx.report("IDE0043", at, "There is no argument for this placeholder");
    }
}

fn read_only_struct(ctx: &mut Ctx, node: Node) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node).filter(|t| t.is_struct()), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || t.flags.has(Flags::READONLY) {
        return;
    }
    let decls = t.decls.get().into_iter().flatten().copied().collect::<Vec<_>>();
    // `this = …`, outside and inside of constructors.
    let writes: Vec<bool> = decls
        .iter()
        .flat_map(|d| d.walk())
        .filter(|n| n.is(Kind::AssignmentExpression) && n.left().is_some_and(|l| l.is(Kind::This)) && ctx.model.enclosing_type(*n).is_none_or(|e| e == t))
        .map(|n| n.ancestor(Kind::ConstructorDeclaration).is_some())
        .collect();
    let fields: Vec<_> = t.members().all.iter().filter(|m| m.is_field() && !m.is_const() && !m.flags.has(Flags::SYNTHESIZED)).collect();
    if writes.contains(&false) {
        let readonly: Vec<Node> = fields
            .iter()
            .filter(|m| !m.is_static() && m.flags.has(Flags::READONLY))
            .filter_map(|m| m.decl.and_then(|d| d.parent()?.parent()))
            .filter(|d| d.is(Kind::FieldDeclaration) && std::ptr::eq(d.file(), ctx.file))
            .filter_map(|d| d.modifiers().find(|x| x.text() == "readonly"))
            .collect();
        if !readonly.is_empty() {
            let edits = readonly.into_iter().map(cslint_rules_base::edits::without_word).collect();
            ctx.report_fix("IDE0064", name, "Assigning `this` changes the read-only fields; make them writable", Safety::Suggestion, edits);
        }
        return;
    }
    let settable = |m: &&cslint_lint::semantic::symbol::MemberRef| {
        m.is_property() && !m.is_static() && m.flags.has(Flags::AUTO) && m.setter.as_ref().is_some_and(|s| !s.init)
    };
    let members = &t.members().all;
    let stored = fields.iter().any(|m| !m.is_static()) || members.iter().any(|m| m.is_property() && !m.is_static() && m.flags.has(Flags::AUTO));
    let changes = !writes.is_empty()
        || fields.iter().any(|m| !m.flags.has(Flags::READONLY))
        || members.iter().any(|m| settable(&m) || m.kind == MemberKind::Event && !m.is_static())
        || node.is(Kind::RecordDeclaration)
        || node.params().next().is_some();
    if stored && !changes && prefers(ctx, "csharp_style_prefer_readonly_struct") {
        let at = node.children().find(|c| matches!(c.text(), "partial" | "ref" | "struct")).map_or(name.start(), Node::start);
        ctx.report_fix("IDE0250", name, format!("Nothing changes a `{}`, so it can be `readonly`", t.name), Safety::Safe, vec![insert(at, "readonly ")]);
    }
}

fn whole_file(ctx: &mut Ctx, root: Node) {
    let file = ctx.file;
    if let Some(template) = ctx.option("file_header_template").filter(|t| !t.is_empty() && *t != "unset").map(str::to_string) {
        let first = file.comments.first().filter(|c| file.text[..c.start as usize].trim_matches(['\u{feff}', '\r', '\n', ' ']).is_empty());
        let wanted = template.replace("\\n", "\n").replace("{fileName}", &file.path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()));
        let mut found = String::new();
        let mut end = first.map_or(0, |c| c.start);
        for c in file.comments.iter().skip_while(|_| first.is_none()) {
            if !file.slice(end..c.start).trim().is_empty() || file.slice(end..c.start).matches('\n').count() > 1 {
                break;
            }
            let text = file.slice(c.start..c.end).trim_start_matches(['/', '*']).trim_end_matches(['*', '/']);
            found.push_str(text.trim());
            found.push('\n');
            end = c.end;
        }
        let same = found.lines().map(str::trim).eq(wanted.lines().map(str::trim));
        if !same {
            let nl = file.newline();
            let header: String = wanted.lines().map(|l| format!("// {l}").trim_end().to_string() + nl).collect();
            let at = first.map_or(0..0, |c| c.start..c.end);
            let edits = if first.is_none() { vec![Edit { range: 0..0, text: header + nl }] } else { vec![] };
            let message = if first.is_none() { "The file has no header" } else { "The header is not the expected one" };
            ctx.report_directive_fix("IDE0073", at, message, edits);
        }
    }
    let statements = root.has(Kind::GlobalStatement);
    if statements && ctx.option("csharp_style_prefer_top_level_statements").is_some_and(|v| v.eq_ignore_ascii_case("false")) {
        ctx.report("IDE0211", 0..0, "Put the program into a `Main` method");
    }
    let directives: Vec<_> = file.directives.iter().filter(|d| d.kind == DirectiveKind::Nullable && d.active).collect();
    let mut idle = Vec::new();
    for (i, d) in directives.iter().enumerate() {
        let end = directives.get(i + 1).map_or(file.text.len() as u32, |n| n.start);
        let before = if d.start == 0 { ctx.project.info.nullable } else { ctx.project.nullable_at(file, d.start - 1) };
        if before == ctx.project.nullable_at(file, d.end) {
            continue;
        }
        let holders = [
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::RecordDeclaration,
            Kind::DelegateDeclaration,
            Kind::GlobalStatement,
        ];
        // Only these can mention a type that could be null.
        if !root.walk().any(|n| n.is_any(&holders) && n.end() > d.end && n.start() < end) {
            idle.push(d.start..d.end);
        }
    }
    for at in idle {
        for id in ["IDE0241", "UnusedNullableDirective"] {
            ctx.report_directive_fix(id, at.clone(), "Nothing behind this directive can be null", vec![Edit { range: at.clone(), text: String::new() }]);
        }
    }
}

fn global_suppression(ctx: &mut Ctx, node: Node) {
    let list = node.parent().filter(|l| l.parent_kind() == Kind::CompilationUnit);
    if list.is_none() || !attribute_is(node, "SuppressMessage") {
        return;
    }
    let argument = |key: &str| {
        let args = node.find(Kind::AttributeArgumentList)?;
        let holder = args.named().find(|a| a.name().is_some_and(|n| n.text() == key) || a.text().split('=').next().is_some_and(|k| k.trim() == key))?;
        holder.walk().find(|n| n.kind().is_string_literal())
    };
    let value = |n: Node| ctx.model.constant(n).and_then(Const::as_str).map_or_else(|| n.text().trim_matches('"').to_string(), str::to_string);
    let scope = argument("Scope").map(value).unwrap_or_default().to_ascii_lowercase();
    if scope.is_empty() || scope == "module" {
        return;
    }
    if !matches!(scope.as_str(), "member" | "type" | "namespace" | "namespaceanddescendants" | "resource") {
        ctx.report_fix("IDE0076", node, format!("There is no scope `{scope}`"), Safety::Safe, vec![cslint_rules_base::edits::without_attribute(node)]);
        return;
    }
    let Some(at) = argument("Target") else { return };
    let target = value(at);
    let Some(id) = target.strip_prefix('~') else {
        if matches!(scope.as_str(), "member" | "type") {
            let message = "Write the target as a documentation id: `~T:Name`";
            let edits = if scope == "type" { vec![replace(at, format!("\"~T:{target}\""))] } else { vec![] };
            ctx.report_fix("IDE0077", at, message, Safety::Suggestion, edits);
        }
        return;
    };
    let Some((kind, name)) = id.split_once(':') else { return };
    let name = name.split('(').next().unwrap_or(name);
    let mut types = ctx.project.types.get().into_iter().flatten();
    let plain = |t: &str| t.split('`').next().unwrap_or(t).to_string();
    let known = match kind {
        "T" => types.any(|t| t.full_name() == plain(name)),
        "M" | "P" | "F" | "E" => name.rsplit_once('.').is_some_and(|(owner, member)| {
            let member = plain(member).replace('#', ".");
            types.any(|t| t.full_name() == plain(owner) && !t.members().named(&member).is_empty())
        }),
        _ => true,
    };
    if !known {
        ctx.report_fix("IDE0076", node, format!("Nothing here is called `{name}`"), Safety::Safe, vec![cslint_rules_base::edits::without_attribute(node)]);
    }
}

fn type_test(ctx: &mut Ctx, node: Node) {
    let Some(e) = node.expr().or_else(|| node.left()) else { return };
    if e.is(Kind::PostfixUnaryExpression) && e.op() == "!" {
        if let Some(op) = e.operator() {
            ctx.report_fix(
                "IDE0080",
                op,
                "This `!` has no effect, and `! is` reads like a negation",
                Safety::Safe,
                vec![cslint_rules_base::edits::without_operator(op)],
            );
        }
    }
    if !prefers(ctx, "csharp_style_prefer_null_check_over_type_check") {
        return;
    }
    let pattern = node.child(Field::Pattern).map(|p| if p.is(Kind::ParenthesizedPattern) { p.first_named().unwrap_or(p) } else { p });
    let negated = pattern.filter(|p| p.is(Kind::NegatedPattern));
    let tested = match (node.ty(), negated.and_then(Node::first_named).or(pattern)) {
        (Some(t), _) => Some(t),
        (None, Some(p)) if p.is(Kind::TypePattern) => p.ty().or_else(|| p.first_named()),
        (None, Some(p)) if p.is(Kind::ConstantPattern) => p.expr().or_else(|| p.first_named()).filter(|x| ctx.model.is_type_name(*x)),
        _ => None,
    };
    let Some(target) = tested.map(|t| ctx.model.ty(t)).filter(|t| t.is_known() && !t.has_error()) else { return };
    let own = ctx.model.ty(e);
    if !own.is_known() || own.has_error() || !(target.is_object() || own.same(target)) {
        return;
    }
    // The fix would need parentheses inside larger patterns, but a test is always a whole expression.
    let (at, text) = match negated {
        Some(n) => (n, "null"),
        None => (node, "not null"),
    };
    let edits = match (negated, node.ty().or(pattern)) {
        (Some(n), _) => vec![replace(n, text)],
        (None, Some(t)) if !own.is_value_type() || own.nullable_underlying().is_some() => vec![replace(t, text)],
        _ => vec![],
    };
    ctx.report_fix("IDE0150", at, "This only tests for `null`; say so", Safety::Safe, edits);
}

fn idle_discard(ctx: &mut Ctx, node: Node) {
    let designation = node.last_leaf();
    if designation.text() == "_" && node.ty().is_some() {
        let start = designation.prev_leaf().map_or(designation.start(), Node::end);
        ctx.report_fix("IDE0110", designation, "The type alone is enough", Safety::Safe, vec![delete(start..designation.end())]);
    }
}

fn top_level(ctx: &mut Ctx, node: Node) {
    let main = node.name().is_some_and(|n| n.text() == "Main") && node.has_modifier("static") && ctx.project.info.is_executable;
    if !main || !prefers(ctx, "csharp_style_prefer_top_level_statements") {
        return;
    }
    let Some(t) = ctx.model.enclosing_type(node).filter(|t| t.is_class() && t.container.is_none() && t.arity == 0) else { return };
    let simple = t.attributes().is_empty()
        && t.decls.get().is_some_and(|d| d.len() == 1)
        && t.interfaces().is_empty()
        && t.members().all.iter().all(|m| m.is_static() || m.flags.has(Flags::SYNTHESIZED))
        && t.nested().is_empty()
        && !node.has(Kind::AttributeList)
        && node.body().is_some_and(|b| b.is(Kind::Block));
    let others = ctx.project.types.get().into_iter().flatten().flat_map(|x| x.members().named("Main")).filter(|m| m.is_static()).count();
    if simple && others == 1 {
        let start = node.modifiers().next().unwrap_or(node).start();
        let end = node.child(Field::Parameters).map_or(node.end(), Node::end);
        ctx.report("IDE0210", start..end, "The statements can stand on their own, without a class around them");
    }
}

/// `(o as T)?.X == 1` is `o is T { X: 1 }`.
fn cast_and_compare(ctx: &mut Ctx, node: Node) {
    if !prefers(ctx, "csharp_style_pattern_matching_over_as_with_null_check") {
        return;
    }
    let (left, matches) = if node.is(Kind::IsPatternExpression) {
        let pattern = node.child(Field::Pattern);
        (node.expr(), pattern.is_some_and(|p| p.is_any(&[Kind::ConstantPattern, Kind::RelationalPattern]) && p.text() != "null"))
    } else {
        let null = node.right().is_some_and(|r| ctx.model.constant(r) == Some(&Const::Null));
        let constant = node.right().is_some_and(|r| ctx.model.constant(r).is_some());
        let fits = match node.op() {
            "==" | "<" | "<=" | ">" | ">=" => constant && !null,
            "!=" => null,
            _ => false,
        };
        (node.left(), fits)
    };
    let Some(access) = left.map(Node::unparen).filter(|l| matches && l.is(Kind::ConditionalAccessExpression)) else { return };
    let Some(cast) = access.expr().map(Node::unparen).filter(|e| e.is(Kind::AsExpression)) else { return };
    // Only a plain chain of members fits into a pattern.
    let plain = access.named().filter(|n| Some(*n) != access.expr()).all(|n| {
        n.walk().all(|x| x.is_any(&[Kind::MemberBindingExpression, Kind::MemberAccessExpression, Kind::Identifier]) || x.is_leaf() && !x.is(Kind::Question))
    });
    if let Some(operand) = cast.expr().or_else(|| cast.left()).filter(|_| plain) {
        let message = "A pattern can cast and compare at once: `x is T { Member: … }`";
        let pattern = node.child(Field::Pattern).map(Node::text).map(str::to_string).or_else(|| {
            let right = node.right()?;
            let op = node.op();
            Some(if op == "!=" && ctx.model.constant(right) == Some(&Const::Null) {
                "not null".to_string()
            } else if op == "==" {
                right.text().to_string()
            } else {
                format!("{op} {}", right.text())
            })
        });
        let edits = pattern
            .zip(cast.ty())
            .and_then(|(pattern, ty)| {
                let tail = access.text().get((cast.end() - access.start()) as usize..)?.trim_start_matches(')');
                let path: Vec<&str> = tail.split("?.").filter(|s| !s.is_empty()).collect();
                if path.is_empty() {
                    return None;
                }
                let inner = format!("{} is {} {{ {}: {} }}", operand.unparen().text(), ty.text(), path.join("."), pattern);
                let wrap = node.parent().is_some_and(|p| {
                    p.is_any(&[
                        Kind::PrefixUnaryExpression,
                        Kind::BinaryExpression,
                        Kind::ConditionalExpression,
                        Kind::IsPatternExpression,
                        Kind::IsExpression,
                        Kind::AsExpression,
                        Kind::MemberAccessExpression,
                        Kind::ElementAccessExpression,
                        Kind::InvocationExpression,
                    ])
                });
                Some(vec![replace(node, if wrap { format!("({inner})") } else { inner })])
            })
            .unwrap_or_default();
        ctx.report_fix("IDE0260", operand, message, Safety::Safe, edits);
    }
}

/// `var v = …; if (v == null) …` can use `??`.
fn coalesce(ctx: &mut Ctx, node: Node) {
    if !prefers(ctx, "dotnet_style_coalesce_expression") || node.child(Field::Alternative).is_some() {
        return;
    }
    let Some((tested, _)) = node.condition().and_then(|c| null_test(ctx, c)) else { return };
    let Some(local) = ctx.model.local(tested.unparen()) else { return };
    let Some(previous) = node.prev_named().filter(|p| p.is_any(&[Kind::LocalDeclarationStatement, Kind::ExpressionStatement])) else { return };
    let filled = if previous.is(Kind::LocalDeclarationStatement) {
        let declarators: Vec<Node> = previous.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect();
        matches!(declarators[..], [d] if ctx.model.declared(d) == Some(local) && d.child(Field::Value).is_some())
    } else {
        previous.expr().is_some_and(|a| a.is(Kind::AssignmentExpression) && a.op() == "=" && a.left().is_some_and(|l| ctx.model.local(l) == Some(local)))
    };
    let Some(statement) = only(node.child(Field::Consequence)).filter(|_| filled) else { return };
    let replaces = statement.is(Kind::ThrowStatement) && statement.expr().is_some()
        || statement.expr().is_some_and(|a| {
            statement.is(Kind::ExpressionStatement)
                && a.is(Kind::AssignmentExpression)
                && a.op() == "="
                && a.left().is_some_and(|l| ctx.model.local(l) == Some(local))
        });
    if replaces {
        let target = if previous.is(Kind::LocalDeclarationStatement) {
            previous.walk().find(|n| n.is(Kind::VariableDeclarator)).and_then(|d| d.child(Field::Value))
        } else {
            previous.expr().and_then(Node::right)
        };
        let other = statement
            .expr()
            .and_then(|e| if statement.is(Kind::ThrowStatement) { Some(format!("throw {}", e.text())) } else { e.right().map(|r| r.text().to_string()) });
        let loose = |v: Node| {
            v.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression, Kind::BinaryExpression, Kind::ThrowExpression])
        };
        let edits = target.zip(other).filter(|(v, _)| !loose(*v)).map_or(vec![], |(v, o)| vec![insert(v.end(), format!(" ?? {o}")), delete(whole_lines(node))]);
        ctx.report_fix("IDE0270", node, "`??` can supply the other value where the variable is set", Safety::Safe, edits);
    }
}

fn named_parameter(ctx: &mut Ctx, node: Node) {
    if !(attribute_is(node, "CallerArgumentExpression") || attribute_is(node, "NotNullIfNotNull")) || !ctx.project.info.lang_version.at_least(11) {
        return;
    }
    let Some(literal) = node.walk().find(|n| n.kind().is_string_literal()) else { return };
    let Some(text) = ctx.model.constant(literal).and_then(Const::as_str).or_else(|| Some(literal.text().trim_matches('"'))) else { return };
    let owner = node.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::LocalFunctionStatement));
    if owner.is_some_and(|o| o.params().filter_map(Node::name).any(|n| n.text() == text)) {
        let edits = vec![replace(literal, format!("nameof({text})"))];
        ctx.report_fix("IDE0280", literal, format!("`nameof({text})` follows a rename"), Safety::Safe, edits);
    }
}

fn collections(ctx: &Ctx) -> bool {
    ctx.project.info.lang_version.at_least(12) && !ctx.option("dotnet_style_prefer_collection_expression").is_some_and(|v| matches!(v, "false" | "never"))
}

fn stack_collection(ctx: &mut Ctx, node: Node) {
    let Some(initializer) = node.child(Field::Initializer).filter(|_| collections(ctx)) else { return };
    let target = ctx.model.converted(node);
    let spans = target.is(Special::Span) || target.is(Special::ReadOnlySpan);
    let inferred = node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
    if spans && !inferred {
        let text = initializer.text();
        let inner = text.trim_start_matches('{').trim_end_matches('}').trim().trim_end_matches(',');
        ctx.report_fix("IDE0302", node, "A collection expression says the same", Safety::Suggestion, vec![replace(node, format!("[{inner}]"))]);
    }
}

fn builder(ctx: &mut Ctx, node: Node) {
    let declarators: Vec<Node> = node.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect();
    let [declarator] = declarators[..] else { return };
    let (Some(local), Some(value)) = (ctx.model.declared(declarator), declarator.child(Field::Value)) else { return };
    let creates = ctx.model.call(value).is_some_and(|m| m.name == "CreateBuilder" && m.container.is_named("System.Collections.Immutable", "ImmutableArray"));
    let Some(called) = value.expr().and_then(Node::name).filter(|_| creates && collections(ctx)) else { return };
    let on_builder = |call: Node, method: &str| {
        let access = call.expr().filter(|e| e.is(Kind::MemberAccessExpression));
        call.is(Kind::InvocationExpression)
            && access.is_some_and(|a| a.name().is_some_and(|n| n.text() == method) && a.expr().is_some_and(|e| ctx.model.local(e) == Some(local)))
    };
    let mut added = Vec::new();
    let mut next = node.next_named();
    while let Some(s) = next.filter(|s| s.is(Kind::ExpressionStatement) && s.expr().is_some_and(|c| on_builder(c, "Add") || on_builder(c, "AddRange"))) {
        added.push(s);
        next = s.next_named();
    }
    let finished = next.is_some_and(|s| s.walk().any(|n| on_builder(n, "ToImmutable")));
    if finished && uses(ctx, local).len() == added.len() + 1 {
        let name = if called.is(Kind::GenericName) { called.first_leaf() } else { called };
        let edits = (|| {
            let items: Option<Vec<String>> = added
                .iter()
                .map(|s| {
                    let call = s.expr()?;
                    let access = call.expr()?;
                    let method = access.name()?.text();
                    let arg = call.args().filter_map(Node::expr).next()?;
                    match method {
                        "Add" => Some(arg.text().to_string()),
                        "AddRange" => Some(format!(".. {}", arg.text())),
                        _ => None,
                    }
                })
                .collect();
            let items = items?;
            let to_imm = next?.walk().find(|n| on_builder(*n, "ToImmutable"))?;
            let target_typed = to_imm
                .ancestors()
                .find(|a| a.is(Kind::VariableDeclarator))
                .and_then(Node::parent)
                .and_then(Node::ty)
                .is_some_and(|t| !t.is(Kind::ImplicitType))
                || to_imm.ancestors().any(|a| a.is(Kind::ReturnStatement));
            if !target_typed {
                return None;
            }
            let mut edits = vec![delete(node.range()), replace(to_imm, format!("[{}]", items.join(", ")))];
            edits.extend(added.iter().map(|s| delete(s.range())));
            Some(edits)
        })()
        .unwrap_or_default();
        ctx.report_fix("IDE0304", node, "A collection expression needs no builder", Safety::Suggestion, edits);
        for at in [name].into_iter().chain(added) {
            ctx.report("IDE0304", at, "A collection expression needs no builder");
        }
    }
}

fn unbound_name(ctx: &mut Ctx, node: Node) {
    if !node.expr().is_some_and(|e| e.text() == "nameof")
        || !ctx.project.info.lang_version.at_least(14)
        || !prefers(ctx, "csharp_style_prefer_unbound_generic_type_in_nameof")
    {
        return;
    }
    let Some(named) = node.args().next().and_then(Node::expr) else { return };
    let lists: Vec<Node> = named.walk().filter(|n| n.is(Kind::TypeArgumentList) && n.named().next().is_some()).collect();
    let outer: Vec<Node> = lists.iter().copied().filter(|l| !lists.iter().any(|o| o != l && o.contains(*l))).collect();
    if outer.is_empty() {
        return;
    }
    let edits = outer.iter().map(|l| replace(*l, format!("<{}>", ",".repeat(l.named().count() - 1)))).collect();
    ctx.report_fix("IDE0340", node, "The type arguments do not change the name", Safety::Safe, edits);
}

fn implicit_parameters(ctx: &mut Ctx, node: Node) {
    let Some(list) = node.child(Field::Parameters).filter(|l| l.is(Kind::ParameterList)) else { return };
    let parameters: Vec<Node> = node.params().collect();
    let typed =
        !parameters.is_empty() && parameters.iter().all(|p| p.ty().is_some() && !p.has(Kind::AttributeList) && !p.has(Kind::Eq) && !p.has_modifier("params"));
    if !typed || node.ty().is_some() || !prefers(ctx, "csharp_style_prefer_implicitly_typed_lambda_expression") {
        return;
    }
    if parameters.iter().any(|p| p.modifiers().next().is_some()) && !ctx.project.info.lang_version.at_least(14) {
        return;
    }
    let whole = node.outer_paren();
    let inferred =
        whole.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
    let target = ctx.model.converted(node);
    if inferred || target.def().and_then(|d| d.invoke()).is_none_or(|i| i.params.len() != parameters.len()) {
        return;
    }
    if let Some(argument) = whole.parent().filter(|p| p.is(Kind::Argument)) {
        // The parameter types may be what decides the type arguments or the overload.
        let call = argument.parent().and_then(Node::parent);
        let Some(m) = call.and_then(|c| ctx.model.call(c)) else { return };
        let position = call.into_iter().flat_map(Node::args).position(|a| a == argument).unwrap_or(0);
        let depends = m.param_for(position).is_none_or(|p| {
            let inputs = p.ty.args().split_last().map_or(&[][..], |(_, rest)| rest);
            let result = p.ty.def().and_then(|d| d.invoke()).is_some_and(|i| !i.ty.is_void());
            let checked = if result { inputs } else { p.ty.args() };
            checked.iter().any(|t| t.contains_param(&|q| m.type_params.iter().any(|x| std::ptr::eq(*x, q))))
        });
        let overloaded = m.container.members().named(m.name).len() > 1;
        if depends || overloaded {
            return;
        }
    }
    let names: Vec<String> =
        parameters.iter().filter_map(|p| Some(p.modifiers().map(|m| format!("{} ", m.text())).collect::<String>() + p.name()?.text())).collect();
    let mut edits = vec![replace(list, format!("({})", names.join(", ")))];
    // Restating the declared type keeps this apart from a fix that writes `var`, which needs the parameter types.
    edits.extend(whole.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).map(|t| replace(t, t.text())));
    ctx.report_fix("IDE0350", list, "The delegate already says the parameter types", Safety::Safe, edits);
}

fn automatic_accessor(ctx: &mut Ctx, node: Node) {
    let Some(name) = node.name() else { return };
    let Some(property) = node.ancestor(Kind::PropertyDeclaration).filter(|_| prefers(ctx, "csharp_style_prefer_simple_property_accessors")) else { return };
    let setter = !name.is(Kind::KwGet);
    if super::strict::accessor_simple_field(ctx, node, property, setter) {
        // `set;` is only allowed next to a getter.
        let paired = !setter || property.walk().any(|n| n.is(Kind::AccessorDeclaration) && n.name().is_some_and(|k| k.is(Kind::KwGet)));
        let edits = if paired { vec![Edit { range: name.end()..node.end(), text: ";".into() }] } else { vec![] };
        ctx.report_fix("IDE0360", node, format!("`{};` does the same", name.text()), Safety::Safe, edits);
    }
}

fn needs_unsafe(ctx: &Ctx, scope: Node) -> bool {
    scope.walk().any(|n| {
        n.is_any(&[Kind::PointerType, Kind::FunctionPointerType, Kind::FixedStatement])
            || n.is(Kind::PrefixUnaryExpression) && matches!(n.op(), "*" | "&")
            || n.is(Kind::SizeofExpression) && ctx.model.constant(n).is_none()
            || n.kind().is_expression() && (ctx.model.ty(n).is_pointer() || matches!(ctx.model.ty(n).kind, TyKind::FnPointer(_)))
            || n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(|m| m.params.iter().any(|p| p.ty.is_pointer()) || m.ty.is_pointer())
            || n.is(Kind::FieldDeclaration) && n.has_modifier("fixed")
            || n.has_error()
    })
}

fn idle_unsafe(ctx: &mut Ctx, node: Node) {
    let Some(owner) = node.parent().filter(|_| node.text() == "unsafe") else { return };
    // Other parts of a partial type are looked at on their own.
    if !needs_unsafe(ctx, owner) {
        let end = node.next_leaf().map_or(node.end(), Node::start);
        ctx.report_fix("IDE0380", node, "Nothing in here needs `unsafe`", Safety::Safe, vec![delete(node.start()..end)]);
    }
}

fn idle_async(ctx: &mut Ctx, node: Node) {
    let Some(owner) = node.parent().filter(|_| node.text() == "async" && node.is(Kind::Modifier)) else { return };
    let Some(body) = owner.body().or_else(|| owner.find(Kind::ArrowExpressionClause)) else { return };
    let waits = |n: Node| n.is(Kind::AwaitExpression) || n.children().any(|c| c.is(Kind::KwAwait));
    if waits(body) || body.walk_same_function().any(waits) {
        return;
    }
    let message = "Nothing in here is awaited, so it can run synchronously";
    let contract = owner.is(Kind::MethodDeclaration) && ctx.model.member_at(owner).is_some_and(|m| ctx.project.is_contract(m));
    let id = if contract { "IDE0391" } else { "IDE0390" };
    let ty = owner.ty().map(|t| ctx.model.ty(t));
    let task = ty.is_some_and(|t| t.is_named("System.Threading.Tasks", "Task", 0));
    let value_task = ty.is_some_and(|t| t.is_named("System.Threading.Tasks", "ValueTask", 0));
    let remove = delete(node.start()..node.next_leaf().map_or(node.end(), Node::start));
    let mut edits = vec![];
    if !owner.is(Kind::MethodDeclaration) {
    } else if ty.is_some_and(|t| t.is_void()) {
        edits.push(remove);
    } else if task || value_task {
        if let Some(block) = body.is(Kind::Block).then_some(body) {
            let returns: Vec<Node> = block.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).collect();
            if returns.iter().all(|r| r.expr().is_none()) {
                let value = if task { format!("{}.CompletedTask", owner.ty().map_or("Task", Node::text)) } else { "default".to_string() };
                edits.push(remove);
                for r in &returns {
                    edits.push(replace(*r, format!("return {value};")));
                }
                let last = block.named().last();
                if !last.is_some_and(|n| n.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement])) {
                    let close = block.last_leaf();
                    let line = ctx.file.line_range(close.line());
                    let indent = ctx.file.indent_at(close.start());
                    let step = if indent.starts_with('\t') { "\t" } else { "    " };
                    let at = if ctx.file.slice(line.clone()).trim_start().starts_with('}') { line.start } else { close.start() };
                    edits.push(insert(at, format!("{indent}{step}return {value};{}", ctx.file.newline())));
                }
            }
        }
    }
    ctx.report_fix(id, node, message, Safety::Suggestion, edits);
}

/// Whether control can never leave this statement normally.
fn always_exits(node: Node) -> bool {
    match node.kind() {
        Kind::ReturnStatement | Kind::ThrowStatement | Kind::BreakStatement | Kind::ContinueStatement | Kind::GotoStatement => true,
        Kind::Block => node.named().filter(|s| !s.is(Kind::LocalFunctionStatement)).last().is_some_and(always_exits),
        Kind::IfStatement => {
            node.child(Field::Consequence).is_some_and(always_exits) && node.child(Field::Alternative).and_then(Node::body).is_some_and(always_exits)
        }
        Kind::LabeledStatement => node.body().is_some_and(always_exits),
        Kind::UsingStatement | Kind::LockStatement | Kind::FixedStatement | Kind::CheckedStatement | Kind::UnsafeStatement => {
            node.body().or_else(|| node.named().filter(|n| n.kind().is_statement()).last()).is_some_and(always_exits)
        }
        _ => false,
    }
}

fn unreachable_code(ctx: &mut Ctx, node: Node) {
    if ctx.file.directives.iter().any(|d| d.start < node.end() && d.end > node.start()) {
        return;
    }
    let mut reachable = true;
    let mut dead: Vec<Node> = Vec::new();
    let report = |ctx: &mut Ctx, dead: &mut Vec<Node>| {
        if let Some(first) = dead.first() {
            let edits = dead.iter().map(|s| delete(whole_lines(*s))).collect();
            ctx.report_fix("IDE0035", *first, "Control never gets here", Safety::Safe, edits);
        }
        dead.clear();
    };
    for statement in node.named() {
        if statement.is(Kind::LocalFunctionStatement) {
            continue;
        }
        if statement.is(Kind::LabeledStatement) {
            report(ctx, &mut dead);
            reachable = !always_exits(statement);
            continue;
        }
        if !reachable {
            if !statement.is(Kind::EmptyStatement) {
                dead.push(statement);
            }
            continue;
        }
        reachable = !always_exits(statement);
    }
    report(ctx, &mut dead);
}

fn linq_type_cast(ctx: &mut Ctx, node: Node) {
    let Some(call) = ctx.model.call(node) else { return };
    let linq = |m: cslint_lint::semantic::symbol::MemberRef| m.container.name == "Enumerable" && m.container.namespace == "System.Linq";
    if !linq(call) {
        return;
    }
    let Some(callee) = node.expr() else { return };
    let Some(name) = callee.name() else { return };
    let target = match name.text().split('<').next().unwrap_or("") {
        "Cast" if node.args().next().is_none() => {
            let list = name.find(Kind::TypeArgumentList).filter(|l| l.named().count() == 1);
            let Some(ty) = list.and_then(|l| l.first_named()) else { return };
            ty
        }
        "Select" => {
            let args: Vec<Node> = node.args().collect();
            if args.len() != 1 {
                return;
            }
            let Some(lambda) = args[0].expr().filter(|l| l.is(Kind::LambdaExpression)) else { return };
            let mut params = lambda.params();
            let (Some(param), None) = (params.next(), params.next()) else { return };
            let Some(local) = ctx.model.declared(param) else { return };
            let Some(body) = lambda.body().map(Node::unparen).filter(|b| b.is(Kind::CastExpression)) else { return };
            let Some(ty) = body.ty() else { return };
            if body.expr().is_none_or(|e| ctx.model.local(e.unparen()) != Some(local)) {
                return;
            }
            ty
        }
        _ => return,
    };
    let Some(where_call) = callee.expr().filter(|r| r.is(Kind::InvocationExpression)) else { return };
    if ctx.model.call(where_call).is_none_or(|m| !linq(m) || m.name != "Where") {
        return;
    }
    let args: Vec<Node> = where_call.args().collect();
    if args.len() != 1 {
        return;
    }
    let Some(lambda) = args[0].expr().filter(|l| l.is(Kind::LambdaExpression)) else { return };
    let mut params = lambda.params();
    let (Some(param), None) = (params.next(), params.next()) else { return };
    let Some(local) = ctx.model.declared(param) else { return };
    let Some(body) = lambda.body().map(Node::unparen) else { return };
    if body.expr().is_none_or(|e| ctx.model.local(e.unparen()) != Some(local)) {
        return;
    }
    let tested = if body.is(Kind::IsExpression) {
        body.ty()
    } else if body.is(Kind::IsPatternExpression) {
        let Some(pattern) = body.child(Field::Pattern).filter(|p| p.is(Kind::TypePattern)) else { return };
        pattern.ty().or_else(|| pattern.first_named())
    } else {
        None
    };
    let Some(tested) = tested else { return };
    let (wanted, found) = (ctx.model.ty(target), ctx.model.ty(tested));
    if !wanted.is_known() || wanted.has_error() || !found.is_known() || found.has_error() || !wanted.same(found) {
        return;
    }
    let Some(receiver) = where_call.expr().and_then(|c| c.expr()) else { return };
    let replacement = format!("{}.OfType<{}>()", receiver.text(), target.text());
    ctx.report_fix("IDE0121", node, "`OfType` checks the type and casts in one step", Safety::Safe, vec![replace(node, replacement)]);
}

fn hidden_cast(ctx: &mut Ctx, node: Node) {
    let (Some(target_node), Some(operand)) = (node.ty(), node.expr()) else { return };
    let (target, source) = (ctx.model.ty(target_node), ctx.model.ty(operand));
    if !target.is_known() || target.has_error() || !source.is_known() || source.has_error() {
        return;
    }
    let Some(operator) = ctx.project.user_defined(source, None, target, true) else { return };
    let Some(param) = operator.params.first().map(|p| p.ty) else { return };
    let result = operator.ty;
    let downcast = |from: cslint_lint::semantic::ty::Ty, to: cslint_lint::semantic::ty::Ty| {
        from != to && ctx.project.implicit_reference(to, from) && !ctx.project.implicit_reference(from, to)
    };
    let hidden = if param.same(source) && downcast(result, target) {
        result
    } else if result.same(target) && downcast(param, source) {
        param
    } else {
        return;
    };
    let edit = insert(operand.start(), format!("({})", hidden.display()));
    ctx.report_fix("IDE0221", node, format!("The compiler inserts a hidden cast to `{}`", hidden.display()), Safety::Safe, vec![edit]);
}

fn unused_local_function(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Member(m) && n.is_any(&[Kind::Identifier, Kind::GenericName]) && !node.contains(n));
    if !used {
        if let Some(name) = node.name() {
            ctx.report("UnusedLocalFunction", name, format!("Local function `{}` is never used", m.name));
        }
    }
}
