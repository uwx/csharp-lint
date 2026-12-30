//! .NET analyzer rules about public types, serialization attributes and better-suited types.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::{Access, AttrValue, Const, Flags, MemberKind, MemberRef, Param, Special, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_expression, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};
use cslint_rules_base::edits::without_word;

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1003", "CA1713"], kinds: &[Kind::DelegateDeclaration, Kind::VariableDeclarator, Kind::EventDeclaration], run: events },
    Check { ids: &["CA1027", "CA1700"], kinds: &[Kind::EnumDeclaration], run: enums },
    Check { ids: &["CA1043"], kinds: &[Kind::IndexerDeclaration], run: indexer_argument },
    Check { ids: &["CA1054", "CA1055", "CA1056"], kinds: &[Kind::MethodDeclaration, Kind::ConstructorDeclaration, Kind::PropertyDeclaration], run: text_uris },
    Check { ids: &["CA2226"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration], run: operator_symmetry },
    Check { ids: &["CA1047"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration], run: sealed_protected },
    Check { ids: &["CA1014", "CA1017", "CA1016", "CA1824", "CS1616", "CS1700"], kinds: &[Kind::CompilationUnit], run: assembly_attributes },
    Check { ids: &["CA1058", "CA1844", "CA2237"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration], run: bases },
    Check { ids: &["CA1508"], kinds: &[Kind::CompilationUnit], run: dead_conditions },
    Check { ids: &["CA1517"], kinds: &[Kind::Parameter], run: read_only_span },
    Check { ids: &["CA1802"], kinds: &[Kind::VariableDeclarator], run: constant_field },
    Check { ids: &["CA1810"], kinds: &[Kind::ConstructorDeclaration], run: static_constructor },
    Check { ids: &["CA1859"], kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration, Kind::MethodDeclaration, Kind::Parameter], run: concrete_type },
    Check { ids: &["CA1874", "CA1875", "CA2026"], kinds: &[Kind::MemberAccessExpression], run: direct_calls },
    Check { ids: &["CA2012"], kinds: &[Kind::InvocationExpression], run: value_tasks },
    Check { ids: &["CA2235"], kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration], run: unserializable_member },
    Check { ids: &["CA2243"], kinds: &[Kind::Attribute], run: attribute_text },
];

/// The type is `void (object, EventArgs)`.
fn is_handler<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> bool {
    let (Some(d), Some(invoke)) = (ty.def(), ty.def().and_then(|d| d.invoke())) else { return false };
    let [sender, args] = invoke.params else { return false };
    let args = cslint_lint::semantic::relations::substitute(ctx.project.world, args.ty, d, ty.args());
    let sender = cslint_lint::semantic::relations::substitute(ctx.project.world, sender.ty, d, ty.args());
    invoke.ty.is_void() && sender.is_object() && ctx.project.base_chain(args).any(|b| b.is_named("System", "EventArgs", 0))
}

fn events<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if node.is(Kind::DelegateDeclaration) {
        let Some(t) = ctx.model.type_at(node).filter(|t| t.is_externally_visible()) else { return };
        if is_handler(ctx, t.self_ty()) {
            ctx.report("CA1003", name, "`EventHandler<T>` already has this signature");
        }
        return;
    }
    let Some(m) = ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Event && m.is_externally_visible() && !m.is_override()) else { return };
    if m.ty.def().is_some_and(|d| d.is_delegate()) && !is_handler(ctx, m.ty) && ctx.project.implemented(m).is_empty() {
        ctx.report("CA1003", name, "Events should pass a sender and `EventArgs`, as `EventHandler<T>` does");
    }
    let timed = ["Before", "After"].iter().any(|p| m.name.strip_prefix(p).is_some_and(|r| r.starts_with(|c: char| c.is_uppercase())));
    if timed {
        ctx.report("CA1713", name, "Say when the event happens with a tense: `Closing` and `Closed`");
    }
}

fn enums<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node).filter(|t| t.is_externally_visible()), node.name()) else { return };
    let mut values: Vec<i128> = Vec::new();
    let mut reserved = Vec::new();
    for m in &t.members().all {
        if let Some(v) = m.constant().and_then(Const::as_int) {
            values.push(v);
        }
        if words(m.name).iter().any(|w| w == "reserved") {
            reserved.extend(m.decl.and_then(Node::name));
        }
    }
    for r in reserved {
        ctx.report("CA1700", r, "Add the value once it means something");
    }
    values.sort_unstable();
    values.dedup();
    if t.attribute("FlagsAttribute").is_some() || values.len() < 2 || values[0] < 0 {
        return;
    }
    let consecutive = values.windows(2).all(|w| w[1] == w[0] + 1);
    let bits = values.iter().filter(|v| v.count_ones() == 1).fold(0, |a, v| a | v);
    if !consecutive && values.iter().all(|v| v & !bits == 0) {
        let edits = cslint_rules_base::edits::with_attribute(ctx, node, "System", "Flags");
        ctx.report_fix("CA1027", name, "The values can be combined, so the enum should have `[Flags]`", Safety::Suggestion, edits);
    }
}

fn indexer_argument<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_externally_visible() && !m.is_override() && m.params.len() == 1) else { return };
    let ty = m.params[0].ty;
    let fine = ty.is_type_param()
        || ty.is_enum()
        || ty.has_error()
        || ty.is_integral() && !ty.is(Special::Char)
        || [Special::String, Special::Object, Special::Index, Special::Range].iter().any(|s| ty.is(*s));
    if let Some(this) = node.children().find(|c| c.is(Kind::This)).filter(|_| !fine) {
        ctx.report("CA1043", this, format!("Index with a number or a string, not with `{}`", ty.display()));
    }
}

/// `myURL2` is `my`, `url`.
fn words(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut found: Vec<String> = Vec::new();
    let mut current = String::new();
    for (i, c) in chars.iter().enumerate() {
        let starts = c.is_uppercase() && i > 0 && (!chars[i - 1].is_uppercase() || chars.get(i + 1).is_some_and(|n| n.is_lowercase()));
        if (starts || !c.is_alphabetic()) && !current.is_empty() {
            found.push(std::mem::take(&mut current));
        }
        if c.is_alphabetic() {
            current.extend(c.to_lowercase());
        }
    }
    if !current.is_empty() {
        found.push(current);
    }
    found
}

fn names_uri(name: &str) -> bool {
    words(name).iter().any(|w| matches!(w.as_str(), "uri" | "url" | "urn"))
}

fn text_uris<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_externally_visible() && !m.is_override()), node.name()) else { return };
    if ctx.project.base_chain(m.container.self_ty()).any(|b| b.is(Special::Attribute)) || !ctx.project.implemented(m).is_empty() {
        return;
    }
    if m.is_property() {
        if m.ty.is_string() && names_uri(m.name) {
            ctx.report("CA1056", name, "`Uri` says what the text is and checks it");
        }
        return;
    }
    if m.kind == MemberKind::Method && m.ty.is_string() && names_uri(m.name) {
        ctx.report("CA1055", name, "`Uri` says what the text is and checks it");
    }
    let overloads = m.container.members().named(m.name);
    for (i, (p, declared)) in m.params.iter().zip(node.params()).enumerate() {
        if !p.ty.is_string() || !names_uri(p.name) {
            continue;
        }
        // An overload with a `Uri` in the same place is the other way out.
        let alternative = overloads.iter().any(|o| {
            o.params.len() == m.params.len()
                && o.params.iter().zip(m.params).enumerate().all(|(j, (a, b))| if i == j { a.ty.is_named("System", "Uri", 0) } else { a.ty.same(b.ty) })
        });
        if let Some(at) = declared.name().filter(|_| !alternative) {
            let edits = uri_overload(ctx, node, m, i).unwrap_or_default();
            ctx.report_fix("CA1054", at, "`Uri` says what the text is and checks it", Safety::Suggestion, edits);
        }
    }
}

/// Adds an overload that takes a `Uri` and forwards to the string version.
fn uri_overload<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, index: usize) -> Option<Vec<Edit>> {
    if !std::ptr::eq(node.file(), ctx.file) || !ctx.project.has_type("System.Uri") {
        return None;
    }
    if node.is(Kind::MethodDeclaration) && (node.has_modifier("override") || node.has_modifier("abstract") || node.has_modifier("extern")) {
        return None;
    }
    if node.find(Kind::TypeParameterList).is_some() {
        return None;
    }
    let has_body = node.body().is_some() || node.find(Kind::ArrowExpressionClause).is_some();
    if !has_body {
        return None;
    }
    let list = node.find(Kind::ParameterList)?;
    let params: Vec<Node<'a>> = list.find_all(Kind::Parameter).collect();
    if params.len() != m.params.len() {
        return None;
    }
    if params.iter().any(|p| p.modifiers().next().is_some()) {
        return None;
    }
    let name = node.name()?.text().to_string();
    let mut rendered = Vec::new();
    let mut args = Vec::new();
    for (j, p) in params.iter().enumerate() {
        let ty = p.ty()?;
        let mut text = if j == index {
            let offset = (ty.start() - p.start()) as usize;
            format!("{}System.Uri{}", &p.text()[..offset], &p.text()[(ty.end() - p.start()) as usize..])
        } else {
            p.text().to_string()
        };
        if let Some(value) = p.child(Field::Value) {
            let offset = (value.start() - p.start()) as usize;
            let cut = text[..offset.min(text.len())].rfind('=')?;
            text.truncate(cut);
            text = text.trim_end().to_string();
        }
        rendered.push(text);
        let pname = p.name()?.text().to_string();
        args.push(if j == index { format!("{pname}.ToString()") } else { pname });
    }
    let prefix = ctx.file.slice(node.start()..list.start());
    let args = args.join(", ");
    let declaration = if node.is(Kind::ConstructorDeclaration) {
        format!("{prefix}({}) : this({args}) {{ }}", rendered.join(", "))
    } else {
        format!("{prefix}({}) => {name}({args});", rendered.join(", "))
    };
    let nl = ctx.file.newline();
    let indent = ctx.file.indent_at(node.start());
    Some(vec![cslint_lint::insert(node.end(), format!("{nl}{indent}{declaration}"))])
}

fn operator_symmetry<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let ops: Vec<MemberRef<'a>> =
        t.members().all.iter().copied().filter(|m| m.kind == MemberKind::Operator && m.params.len() == 2 && m.ty.special() == Special::Boolean).collect();
    let name_of = |m: MemberRef<'a>| match m.name {
        "op_Equality" => "==",
        "op_Inequality" => "!=",
        "op_LessThan" => "<",
        "op_GreaterThan" => ">",
        "op_LessThanOrEqual" => "<=",
        "op_GreaterThanOrEqual" => ">=",
        _ => "",
    };
    let pairs = [("==", "!="), ("!=", "=="), ("<", ">"), (">", "<"), ("<=", ">="), (">=", "<=")];
    for (name, other) in pairs {
        for m in ops.iter().copied().filter(|m| name_of(m) == name) {
            let has = ops
                .iter()
                .any(|o| name_of(*o) == other && o.params.iter().zip(m.params.iter()).all(|(a, b)| a.ty.same(b.ty)) && o.params.len() == m.params.len());
            if has {
                continue;
            }
            let Some(decl) = m.decl.filter(|d| d.is(Kind::OperatorDeclaration) && std::ptr::eq(d.file(), ctx.file)) else { continue };
            let Some(keyword) = decl.leaves().find(|l| l.text() == "operator") else { continue };
            if keyword.next_leaf().is_some_and(|l| l.text() == "checked") {
                continue;
            }
            let prefix = ctx.file.slice(decl.start()..keyword.start());
            let params: Vec<Node<'a>> = decl.params().collect();
            let Some(a) = params.first().copied().and_then(Node::name).map(Node::text) else { continue };
            let Some(b) = params.get(1).copied().and_then(Node::name).map(Node::text) else { continue };
            let body = match name {
                "==" => format!("!({a} == {b})"),
                "!=" => format!("!({a} != {b})"),
                "<" => format!("{b} > {a}"),
                ">" => format!("{b} < {a}"),
                "<=" => format!("{b} >= {a}"),
                ">=" => format!("{b} <= {a}"),
                _ => continue,
            };
            let rendered = params.iter().map(|p| p.text()).collect::<Vec<_>>().join(", ");
            let declaration = format!("{prefix}operator {other}({rendered}) => {body};");
            let nl = ctx.file.newline();
            let indent = ctx.file.indent_at(decl.start());
            let edits = vec![cslint_lint::insert(decl.end(), format!("{nl}{indent}{declaration}"))];
            let message = format!("Add the matching `{other}` operator");
            ctx.report_fix("CA2226", keyword, message, Safety::Suggestion, edits);
        }
    }
}

fn assembly_attributes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let (mut cls, mut com, mut version, mut neutral) = (false, false, false, false);
    let mut keyfile_attr = None;
    for f in &ctx.project.files {
        for list in f.root().find_all(Kind::AttributeList) {
            if list.first_leaf().next_leaf().map(Node::text) != Some("assembly") {
                continue;
            }
            for a in list.find_all(Kind::Attribute) {
                let name = a.name().map(Node::text).unwrap_or("");
                if matches!(name, "CLSCompliant" | "CLSCompliantAttribute") {
                    cls = true;
                }
                if matches!(name, "ComVisible" | "ComVisibleAttribute") {
                    com = true;
                }
                if matches!(name, "AssemblyVersion" | "AssemblyVersionAttribute") {
                    version = true;
                }
                if matches!(name, "NeutralResourcesLanguage" | "NeutralResourcesLanguageAttribute") {
                    neutral = true;
                }
                if matches!(name, "AssemblyKeyFile" | "AssemblyKeyFileAttribute") {
                    keyfile_attr = a.name();
                }
                if matches!(name, "InternalsVisibleTo" | "InternalsVisibleToAttribute") {
                    let bad = a
                        .args()
                        .next()
                        .and_then(Node::expr)
                        .and_then(|e| ctx.model.constant(e))
                        .and_then(cslint_lint::semantic::symbol::Const::as_str)
                        .is_some_and(|s| !valid_assembly_name(s));
                    if bad {
                        if let Some(at) = a.name() {
                            ctx.report("CS1700", at, "The `InternalsVisibleTo` assembly name is not valid");
                        }
                    }
                }
            }
        }
    }
    let at = node.first_leaf();
    if !cls {
        ctx.report("CA1014", at, "Mark assemblies with `CLSCompliant`");
    }
    if !com {
        ctx.report("CA1017", at, "Mark assemblies with `ComVisible`");
    }
    if let Some(at) = keyfile_attr.filter(|_| ctx.project.info.properties.get("keyfile").is_some_and(|v| !v.trim().is_empty())) {
        ctx.report("CS1616", at, "The `KeyFile` option overrides `AssemblyKeyFile`");
    }
    let generated =
        ctx.project.info.path.is_some() && !ctx.project.info.properties.get("GenerateAssemblyInfo").is_some_and(|v| v.eq_ignore_ascii_case("false"));
    if !generated && !version {
        ctx.report("CA1016", at, "Mark assemblies with `AssemblyVersion`");
    }
    if !generated && !neutral {
        ctx.report("CA1824", at, "Mark assemblies with `NeutralResourcesLanguage`");
    }
}

fn valid_assembly_name(name: &str) -> bool {
    if name.is_empty() || name.contains('\0') {
        return false;
    }
    let mut parts = name.split(',');
    let simple = parts.next().unwrap_or("").trim();
    if simple.is_empty() || simple.contains('=') {
        return false;
    }
    for part in parts {
        let part = part.trim();
        if part.is_empty() {
            return false;
        }
        let Some((key, value)) = part.split_once('=') else { return false };
        if key.trim().is_empty() || value.trim().is_empty() {
            return false;
        }
    }
    true
}

fn sealed_protected<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.type_at(node).is_some_and(|t| t.is_class() && t.is_sealed()) {
        return;
    }
    // Nested types may be open to derivation themselves.
    for member in node.body().into_iter().flat_map(Node::named).filter(|n| n.kind().is_member_declaration()) {
        if member.modifiers().any(|m| m.text() == "override") || member.modifiers().any(|m| m.text() == "internal") {
            continue;
        }
        let Some(protected) = member.modifiers().find(|m| m.text() == "protected") else { continue };
        let edit = if member.has_modifier("private") { cslint_rules_base::edits::without_word(protected) } else { replace(protected, "private") };
        ctx.report_fix("CA1047", protected, "A sealed type cannot be derived from, so `protected` is unreachable", Safety::Suggestion, vec![edit]);
    }
}

fn bases<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let base = t.base().and_then(Ty::def).filter(|_| t.is_class());
    if let Some(b) = base.filter(|_| t.is_externally_visible()) {
        let outdated = match (b.namespace, b.name) {
            ("System", "ApplicationException") => Some("derive from `Exception`"),
            ("System.Xml", "XmlDocument") => Some("hold a document instead of being one"),
            ("System.Collections", "CollectionBase" | "DictionaryBase" | "Queue" | "ReadOnlyCollectionBase" | "SortedList" | "Stack") => {
                Some("use the generic collection")
            }
            _ => None,
        };
        if let Some(advice) = outdated {
            ctx.report("CA1058", name, format!("`{}` is no longer meant as a base class; {advice}", b.name));
        }
    }
    if t.is_class() && ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is_named("System.IO", "Stream", 0)) {
        for method in ["ReadAsync", "WriteAsync"] {
            let overridden = |parameters: usize| t.members().named(method).iter().any(|m| m.is_override() && m.params.len() == parameters);
            if overridden(4) && !overridden(2) {
                ctx.report("CA1844", name, format!("Override the `{method}` that takes memory as well; it saves copies"));
            }
        }
    }
    let serializes = t.interfaces().iter().any(|i| i.is_named("System.Runtime.Serialization", "ISerializable", 0));
    if serializes && t.is_externally_visible() && t.attribute("SerializableAttribute").is_none() {
        let edits = cslint_rules_base::edits::with_attribute(ctx, node, "System", "Serializable");
        ctx.report_fix("CA2237", name, "Without `[Serializable]` nothing calls the `ISerializable` methods", Safety::Suggestion, edits);
    }
}

fn dead_conditions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    for c in cslint_lint::values::analyze(ctx.model, node).conditions {
        let equality = c.node.is(Kind::BinaryExpression) && matches!(c.node.op(), "==" | "!=") || c.node.is(Kind::IsPatternExpression);
        if equality && !c.by_contract {
            ctx.report("CA1508", c.node, format!("This is always {}", c.value));
        }
    }
}

/// Only the assembly itself can call the method, and only directly.
fn is_own<'a>(m: MemberRef<'a>) -> bool {
    !m.is_externally_visible() && !m.is_overridable() && !m.is_override() && !m.is_abstract() && !m.container.is_interface()
}

fn uses<'a>(ctx: &Ctx<'a, '_>, sym: Sym<'a>, declared: Option<Node<'a>>) -> Vec<Node<'a>> {
    ctx.model.nodes().filter(|(n, i)| i.sym == sym && n.is(Kind::Identifier) && Some(*n) != declared).map(|(n, _)| n).collect()
}

fn read_only_span<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(local), Some(name)) = (ctx.model.declared(node), node.name()) else { return };
    let span = local.ty.is(Special::Span) || local.ty.is_named("System", "Memory", 1);
    let owner = node.parent().and_then(Node::parent);
    if !span || local.kind != LocalKind::Parameter || node.modifiers().next().is_some() {
        return;
    }
    let Some(m) = owner.and_then(|o| ctx.model.member_at(o)).filter(|m| is_own(m) && m.kind == MemberKind::Method) else { return };
    if !ctx.project.implemented(m).is_empty() {
        return;
    }
    let reads = |n: &Node<'a>| {
        let whole = n.outer_paren();
        let Some(p) = whole.parent() else { return false };
        match p.kind() {
            Kind::MemberAccessExpression => p.name().is_some_and(|x| matches!(x.text(), "Length" | "IsEmpty" | "CopyTo" | "TryCopyTo" | "ToArray")),
            // `data[1..]` is a slice of the same memory.
            Kind::ElementAccessExpression => {
                !ctx.model.ty(p).same(local.ty) && access_of(p) == Use::Read && !p.parent().is_some_and(|q| q.is(Kind::RefExpression))
            }
            Kind::ForeachStatement => !p.ty().is_some_and(|t| t.is(Kind::RefType)),
            Kind::AssignmentExpression => p.left() == Some(whole),
            Kind::Argument => {
                let target = ctx.model.converted(whole);
                target.is(Special::ReadOnlySpan) || target.is_named("System", "ReadOnlyMemory", 1)
            }
            _ => false,
        }
    };
    let found = uses(ctx, Sym::Local(local), Some(name));
    if !found.is_empty() && found.iter().all(reads) {
        let wanted = if local.ty.is(Special::Span) { "ReadOnlySpan" } else { "ReadOnlyMemory" };
        let edits = node
            .ty()
            .and_then(|t| t.walk().find(|n| n.is(Kind::Identifier) && matches!(n.text(), "Span" | "Memory")))
            .map(|n| vec![replace(n, wanted)])
            .unwrap_or_default();
        ctx.report_fix("CA1517", name, "The method only reads it, so a read-only span or memory would do", Safety::Suggestion, edits);
    }
}

fn constant_field<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_field() && m.is_static() && m.flags.has(Flags::READONLY)), node.name()) else {
        return;
    };
    let kind = m.ty.is_numeric() || m.ty.is_bool() || m.ty.is_string() || m.ty.is_enum() || m.ty.is(Special::Char);
    let value = node.child(Field::Value).and_then(|v| ctx.model.constant(v));
    if kind && !m.is_externally_visible() && value.is_some_and(|c| *c != Const::Null) {
        let field = node.ancestor(Kind::FieldDeclaration).filter(|f| f.descendants().filter(|d| d.is(Kind::VariableDeclarator)).count() == 1);
        let word = |w: &str| field.and_then(|f| f.modifiers().find(|m| m.text() == w));
        let edits = word("static").zip(word("readonly")).map_or(vec![], |(s, r)| vec![without_word(s), replace(r, "const")]);
        ctx.report_fix("CA1802", name, format!("`{}` never changes and can be `const`", m.name), Safety::Safe, edits);
    }
}

fn static_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.enclosing_type(node).filter(|t| t.is_class() && !t.is_static() && node.has_modifier("static")) else { return };
    let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
    let assigns = body.walk_same_function().any(|n| {
        n.is(Kind::AssignmentExpression) && n.left().and_then(|l| ctx.model.member(l)).is_some_and(|m| m.is_field() && m.is_static() && m.container == t)
    });
    if let Some(name) = node.name().filter(|_| assigns) {
        ctx.report("CA1810", name, "Initialize the static fields where they are declared; the constructor slows down every access");
    }
}

/// The one type behind all the values, when it is a class that says more than the declared interface.
fn common_type<'a>(ctx: &Ctx<'a, '_>, declared: Ty<'a>, values: &[Node<'a>]) -> Option<Ty<'a>> {
    let mut found: Option<Ty<'a>> = None;
    let mut pending: Vec<Node<'a>> = values.to_vec();
    while let Some(v) = pending.pop() {
        let v = v.unparen();
        if v.is(Kind::ConditionalExpression) {
            pending.extend(v.child(Field::Consequence).into_iter().chain(v.child(Field::Alternative)));
            continue;
        }
        if ctx.model.constant(v) == Some(&Const::Null) {
            continue;
        }
        let ty = ctx.model.ty(v);
        if !v.is(Kind::ObjectCreationExpression) || found.is_some_and(|f| !f.same(ty)) {
            return None;
        }
        found = Some(ty);
    }
    found.filter(|f| f.def().is_some_and(|d| d.is_class()) && !f.same(declared))
}

/// A member of the interface itself is called on the value.
fn calls_interface<'a>(ctx: &Ctx<'a, '_>, found: &[Node<'a>]) -> bool {
    found.iter().any(|n| {
        let whole = access_expression(*n).outer_paren();
        let suppressed = whole.parent().filter(|p| p.is(Kind::PostfixUnaryExpression)).unwrap_or(whole);
        let access = suppressed.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(suppressed));
        access.is_some_and(|a| {
            let member = a.parent().filter(|c| c.is(Kind::InvocationExpression)).and_then(|c| ctx.model.call(c)).or_else(|| ctx.model.member(a));
            member.is_some_and(|m| !m.is_extension())
        })
    })
}

fn assigned<'a>(found: &[Node<'a>]) -> Option<Vec<Node<'a>>> {
    let mut values = Vec::new();
    for n in found {
        let whole = access_expression(*n).outer_paren();
        match access_of(whole) {
            Use::Read => {}
            Use::Write => values.push(whole.parent().filter(|p| p.is(Kind::AssignmentExpression)).and_then(Node::right)?),
            _ => return None,
        }
    }
    Some(values)
}

fn concrete_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let (declared, values, used) = if let Some(l) = ctx.model.declared(node) {
        if l.kind == LocalKind::Parameter {
            let Some(owner) = node.parent().and_then(Node::parent).filter(|o| o.is(Kind::MethodDeclaration)) else { return };
            let Some(m) = ctx.model.member_at(owner).filter(|m| m.access == Access::Private && is_own(m) && m.explicit_interface.is_none()) else { return };
            let Some(index) = m.params.iter().position(|p| p.name == l.name && !p.by_ref() && !p.is_optional()) else { return };
            let mut values = Vec::new();
            for n in uses(ctx, Sym::Member(m), owner.name()) {
                let whole = access_expression(n);
                let Some(call) = whole.parent().filter(|c| c.is(Kind::InvocationExpression) && c.expr() == Some(whole)) else { return };
                let named = call.args().find(|a| a.name().is_some_and(|x| x.text() == l.name));
                let Some(e) = named.or_else(|| call.args().nth(index)).and_then(Node::expr) else { return };
                values.push(e);
            }
            let found = uses(ctx, Sym::Local(l), Some(name));
            if assigned(&found).is_none_or(|v| !v.is_empty()) {
                return;
            }
            (l.ty, values, found)
        } else {
            let explicit = node.parent().and_then(Node::ty).is_some_and(|t| !t.is(Kind::ImplicitType));
            if l.kind != LocalKind::Local || !explicit {
                return;
            }
            let found = uses(ctx, Sym::Local(l), Some(name));
            let Some(mut values) = assigned(&found) else { return };
            values.extend(node.child(Field::Value));
            (l.ty, values, found)
        }
    } else {
        let Some(m) = ctx.model.member_at(node).filter(|m| m.access == Access::Private && m.explicit_interface.is_none() && m.attributes().is_empty()) else {
            return;
        };
        if m.is_method() {
            let Some(body) = node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) else { return };
            if m.flags.has(Flags::ASYNC) || m.flags.has(Flags::ITERATOR) || node.has_modifier("async") {
                return;
            }
            let values: Vec<Node<'a>> = if body.is(Kind::Block) {
                body.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).filter_map(Node::expr).collect()
            } else {
                body.expr().or_else(|| body.first_named()).or(Some(body)).into_iter().collect()
            };
            report_concrete(ctx, name, m.ty, &values);
            return;
        }
        if m.is_property() && !m.flags.has(Flags::AUTO) || !(m.is_field() || m.is_property()) {
            return;
        }
        let found = uses(ctx, Sym::Member(m), Some(name));
        let Some(mut values) = assigned(&found) else { return };
        values.extend(node.child(Field::Value));
        (m.ty, values, found)
    };
    if calls_interface(ctx, &used) {
        report_concrete(ctx, name, declared, &values);
    }
}

fn report_concrete<'a>(ctx: &mut Ctx<'a, '_>, name: Node<'a>, declared: Ty<'a>, values: &[Node<'a>]) {
    if !declared.is_interface() {
        return;
    }
    if let Some(ty) = common_type(ctx, declared, values) {
        ctx.report("CA1859", name, format!("It is always a `{}`; calls on that type are faster", ty.bare(ctx.project.world).display()));
    }
}

/// `Match(…).Success`, `Matches(…).Count` and `Parse(…).RootElement` have direct counterparts.
fn direct_calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(call), Some(name)) = (node.expr().filter(|e| e.is(Kind::InvocationExpression)), node.name()) else { return };
    let Some(m) = ctx.model.call(call).filter(|m| !m.container.is_source()) else { return };
    let Some(access) = call.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let count = call.args().count();
    let regex = m.container.is_named("System.Text.RegularExpressions", "Regex");
    let (id, method, target) = match (name.text(), m.name) {
        ("Success", "Match") if regex && (m.is_static() || count <= 2) => ("CA1874", "IsMatch", None),
        ("Count", "Matches") if regex && (m.is_static() || count == 1) => ("CA1875", "Count", None),
        ("RootElement", "Parse") if m.container.is_named("System.Text.Json", "JsonDocument") => {
            let text = m.params.first().is_some_and(|p| p.ty.is_string());
            let available = ctx.project.world.find("System.Text.Json", "JsonElement", 0).is_some_and(|t| !t.members().named("Parse").is_empty());
            if !text || !available {
                return;
            }
            ("CA2026", "Parse", access.expr().and_then(|e| e.text().strip_suffix("JsonDocument")).map(|q| format!("{q}JsonElement")))
        }
        _ => return,
    };
    if id != "CA2026" && m.container.members().named(method).is_empty()
        || node.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(node))
    {
        return;
    }
    let (Some(called), Some(receiver)) = (access.name(), access.expr()) else { return };
    let mut edits = vec![Edit { range: called.range(), text: method.to_string() }, Edit { range: call.end()..node.end(), text: String::new() }];
    if id == "CA2026" {
        let Some(target) = target else {
            ctx.report(id, node, "`JsonElement.Parse` needs no document that has to be disposed");
            return;
        };
        edits.push(Edit { range: receiver.range(), text: target });
    }
    ctx.report_fix(id, node, format!("`{method}` gives the answer directly"), Safety::Safe, edits);
}

fn is_value_task<'a>(ty: Ty<'a>) -> bool {
    ty.is(Special::ValueTask) || ty.is(Special::ValueTaskT)
}

/// A `ValueTask` may only be consumed once, and only when it has finished.
fn value_tasks<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !is_value_task(ctx.model.ty(node)) || ctx.model.call(node).is_none() {
        return;
    }
    // `ConfigureAwait` and the like pass the same task on.
    let whole = node.outer_paren();
    let Some(parent) = whole.parent() else { return };
    let blocked = |access: Node<'a>| match access.name().map(Node::text) {
        Some("Result") => true,
        Some("GetAwaiter") => {
            let result = access.parent().and_then(Node::parent);
            result.is_some_and(|r| r.is(Kind::MemberAccessExpression) && r.name().is_some_and(|n| n.text() == "GetResult"))
        }
        _ => false,
    };
    let message = match parent.kind() {
        Kind::ExpressionStatement => "The task is never awaited, so its errors get lost",
        Kind::MemberAccessExpression if blocked(parent) => "The result may not be there yet; await the task",
        Kind::AssignmentExpression if parent.right() == Some(whole) => {
            let target = parent.left().map(Node::unparen);
            let local = target.and_then(|t| ctx.model.local(t));
            match local {
                Some(l) if awaited_twice(ctx, Sym::Local(l), parent) => "The task is consumed more than once",
                Some(_) => return,
                None => "Await the task here instead of keeping it",
            }
        }
        Kind::VariableDeclarator => {
            let Some(l) = ctx.model.declared(parent) else { return };
            if !awaited_twice(ctx, Sym::Local(l), parent) {
                return;
            }
            "The task is consumed more than once"
        }
        _ => return,
    };
    ctx.report("CA2012", node, message);
}

/// Two of the awaits follow each other in one block.
fn awaited_twice<'a>(ctx: &Ctx<'a, '_>, sym: Sym<'a>, from: Node<'a>) -> bool {
    let awaits: Vec<Node<'a>> = uses(ctx, sym, None)
        .into_iter()
        .filter(|n| n.start() > from.end())
        .filter(|n| n.outer_paren().parent().is_some_and(|p| p.is(Kind::AwaitExpression)))
        .filter_map(|n| n.ancestors().find(|a| a.kind().is_statement()))
        .collect();
    awaits.iter().enumerate().any(|(i, a)| awaits[..i].iter().any(|b| a.parent() == b.parent()))
}

fn unserializable_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let stored = m.is_field() || m.is_property() && m.flags.has(Flags::AUTO);
    if !stored || m.is_static() || m.container.attribute("SerializableAttribute").is_none() || m.attribute("NonSerializedAttribute").is_some() {
        return;
    }
    let plain = |d: TypeRef<'a>| d.is_source() && (d.is_class() || d.is_struct()) && d.attribute("SerializableAttribute").is_none();
    if m.ty.strip_nullable().def().is_some_and(plain) {
        let message = format!("`{}` is not serializable; mark it, or this member with `[NonSerialized]`", m.ty.bare(ctx.project.world).display());
        let decl = node.parent().and_then(Node::parent).filter(|p| p.is(Kind::FieldDeclaration));
        let edits = decl.map(|d| cslint_rules_base::edits::with_attribute(ctx, d, "System", "NonSerialized")).unwrap_or_default();
        ctx.report_fix("CA2235", name, message, Safety::Suggestion, edits);
    }
}

/// What `Uri.IsWellFormedUriString` accepts, near enough for text in attributes.
fn is_uri(text: &str) -> bool {
    let bytes = text.as_bytes();
    let escaped = |i: usize| bytes.get(i + 1..i + 3).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit));
    let clean = bytes.iter().enumerate().all(|(i, b)| match b {
        b'%' => escaped(i),
        b' ' | b'<' | b'>' | b'"' | b'{' | b'}' | b'|' | b'\\' | b'^' | b'`' => false,
        b => *b >= 0x20,
    });
    clean && !text.is_empty() && text.split_once("://").is_none_or(|(scheme, rest)| !scheme.is_empty() && !rest.is_empty())
}

fn is_guid(text: &str) -> bool {
    let inner = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')).or_else(|| text.strip_prefix('(').and_then(|t| t.strip_suffix(')'))).unwrap_or(text);
    let parts: Vec<&str> = inner.split('-').collect();
    let shape = parts.iter().map(|p| p.len()).collect::<Vec<_>>();
    (shape == [32] || shape == [8, 4, 4, 4, 12]) && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn attribute_text<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let declared = if owner.is(Kind::FieldDeclaration) { owner.walk().find(|n| n.is(Kind::VariableDeclarator)).unwrap_or(owner) } else { owner };
    let attributes = ctx.model.type_at(declared).map(|t| t.attributes()).or_else(|| ctx.model.member_at(declared).map(|m| m.attributes()));
    let Some(a) = attributes.into_iter().flatten().find(|a| a.decl == Some(node)) else { return };
    let text = |v: &AttrValue<'a>| if let AttrValue::Const(Const::Str(s)) = v { Some(s.clone()) } else { None };
    let parameters: &[Param<'a>] = a.constructor.or_else(|| ctx.model.call(node)).map_or(&[], |c| c.params);
    let positional = parameters.iter().map(|p| p.name).zip(&a.args);
    let wrong = positional.chain(a.named.iter().map(|(n, v)| (*n, v))).filter_map(|(n, v)| Some((n, text(v)?))).find(|(n, v)| {
        let guid = words(n).iter().any(|w| w == "guid");
        names_uri(n) && !is_uri(v) || guid && !is_guid(v)
    });
    if let Some((name, _)) = wrong {
        ctx.report("CA2243", node, format!("The text for `{name}` is not valid"));
    }
}
