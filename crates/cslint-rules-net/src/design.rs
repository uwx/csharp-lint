//! .NET design, naming and reliability rules for declarations.
use cslint_lint::semantic::symbol::{Access, Const, Flags, MemberKind, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete, insert, replace};
use cslint_rules_base::edits::type_name;

const TYPES: &[Kind] =
    &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::EnumDeclaration, Kind::RecordDeclaration, Kind::DelegateDeclaration];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["CA1012", "CA1018", "CA1034", "CA1040", "CA1050", "CA1052", "ConvertToStaticClass", "CA1064", "CA1707", "CA1710", "CA1711", "CA1715"],
        kinds: TYPES,
        run: types,
    },
    Check { ids: &["CA1008", "CA1028", "CA1069", "CA1707"], kinds: &[Kind::EnumDeclaration], run: enums },
    Check { ids: &["CA1041"], kinds: &[Kind::Attribute], run: obsolete },
    Check { ids: &["CA1000", "CA1002", "CA1021", "CA1045", "CS0628", "CA1068", "CA1401", "CA1707"], kinds: &[Kind::MethodDeclaration], run: methods },
    Check { ids: &["CA1000", "CA1002", "CA1044", "CS0628", "CA1707", "CA1819", "CA2227"], kinds: &[Kind::PropertyDeclaration], run: properties },
    Check { ids: &["CA1002", "CS0628"], kinds: &[Kind::ConstructorDeclaration], run: constructors },
    Check { ids: &["CA1002", "CA1051", "CA1707", "CA2211"], kinds: &[Kind::VariableDeclarator], run: fields },
    Check { ids: &["CA1070"], kinds: &[Kind::EventFieldDeclaration], run: events },
];

fn is_exception<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    ctx.project.is_exception(t.self_ty())
}

fn derives<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>, base: Special) -> bool {
    ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is(base))
}

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let visible = t.is_externally_visible();
    let attribute = derives(ctx, t, Special::Attribute);
    if t.is_abstract() && t.is_class() && !t.is_static() && visible {
        for c in t.members().named(".ctor").iter().filter(|c| c.access == Access::Public) {
            if let Some(m) = c.decl.filter(|d| d.is(Kind::ConstructorDeclaration)).and_then(|d| d.modifiers().find(|m| m.text() == "public")) {
                ctx.report_fix(
                    "CA1012",
                    name,
                    "Only derived types can call this constructor; make it `protected`",
                    Safety::Safe,
                    vec![replace(m, "protected")],
                );
                break;
            }
        }
    }
    if attribute && !t.is_abstract() && t.attribute("AttributeUsageAttribute").is_none() {
        // The usage may be inherited from another attribute.
        let inherited = ctx
            .project
            .base_chain(t.self_ty())
            .skip(1)
            .filter_map(Ty::def)
            .any(|b| b.special != Special::Attribute && b.attribute("AttributeUsageAttribute").is_some());
        if !inherited {
            let first = node.children().next().unwrap_or(node);
            let (usage, targets) = (type_name(ctx, node, "System", "AttributeUsage"), type_name(ctx, node, "System", "AttributeTargets"));
            let usage = if ctx.project.env(node, None).simple(ctx.file, "AttributeUsageAttribute", 0).is_some() { "AttributeUsage".to_string() } else { usage };
            let edits = vec![insert(first.start(), format!("[{usage}({targets}.All)]{}{}", ctx.file.newline(), ctx.file.indent_at(node.start())))];
            ctx.report_fix("CA1018", name, format!("Say what `{}` may be applied to with `[AttributeUsage]`", t.name), Safety::Safe, edits);
        }
    }
    if visible {
        underscore(ctx, name, true);
    }
    if visible && t.access == Access::Public && t.container.is_some_and(|c| !c.is_interface()) && !t.is_enum() && !t.is_delegate() {
        ctx.report("CA1034", name, format!("`{}` is visible although it is nested", t.name));
    }
    if visible && t.is_interface() && t.members().all.is_empty() && ctx.project.all_interfaces(t.self_ty()).is_empty() {
        ctx.report("CA1040", name, format!("`{}` declares no members", t.name));
    }
    if t.namespace.is_empty() && t.container.is_none() && visible {
        ctx.report("CA1050", name, format!("Put `{}` in a namespace", t.name));
    }
    let members = &t.members().all;
    let holder = t.is_class() && !t.is_static() && !t.is_record() && !t.is_abstract() && t.base().is_none_or(|b| b.is_object()) && t.interfaces().is_empty();
    let written: Vec<_> = members.iter().filter(|m| !m.flags.has(Flags::SYNTHESIZED)).collect();
    let holds_something = !written.is_empty() || !t.nested().is_empty();
    let offers =
        members.iter().any(|m| m.kind != MemberKind::Constructor && m.access != Access::Private) || t.nested().iter().any(|n| n.access != Access::Private);
    if visible && holder && !t.is_sealed() && offers && holds_something && written.iter().all(|m| m.is_static() && m.kind != MemberKind::Operator) {
        let keyword = node.find(Kind::KwClass).unwrap_or(name);
        // Static classes cannot be derived from or used as a type, and code outside a library might do either.
        let used = |u: cslint_lint::usage::TypeUse| u.as_type || u.derived + u.created + u.reflective > 0;
        let fixable = ctx.project.info.is_executable && !used(ctx.usage.ty(t)) && !used(ctx.foreign.ty(t)) && !ctx.usage.may_mean(t.name);
        let edits = if fixable { vec![insert(keyword.start(), "static ")] } else { vec![] };
        let message = format!("`{}` only has static members; make it static", t.name);
        ctx.report_fix("CA1052", name, message.clone(), Safety::Suggestion, edits.clone());
        // ReSharper keeps its code-style suggestion away from types whose static
        // fields need initializers.
        let plain = written
            .iter()
            .all(|m| !m.is_field() || m.flags.has(Flags::CONST) || m.decl.and_then(|d| d.child(Field::Value)).is_some_and(|v| ctx.model.constant(v).is_some()));
        if plain {
            ctx.report_fix("ConvertToStaticClass", name, message, Safety::Suggestion, edits);
        }
    }
    if !visible
        && is_exception(ctx, t)
        && t.base().and_then(Ty::def).is_some_and(|b| matches!(b.name, "Exception" | "SystemException" | "ApplicationException") && b.namespace == "System")
    {
        let message = format!("Callers outside the assembly cannot catch `{}`", t.name);
        let edits = if node.parent().is_some_and(|p| p.kind().is_type_declaration()) {
            vec![]
        } else if let Some(modifier) = node.modifiers().find(|m| m.text() == "internal") {
            vec![replace(modifier, "public")]
        } else if node.modifiers().any(|m| matches!(m.text(), "public" | "protected" | "private")) {
            vec![]
        } else if let Some(keyword) = node.find(Kind::KwClass).or_else(|| node.name()) {
            vec![insert(keyword.start(), "public ")]
        } else {
            vec![]
        };
        ctx.report_fix("CA1064", name, message, Safety::Suggestion, edits);
    }
    if !visible {
        return;
    }
    // Suffixes that promise a base type, in both directions.
    let below = |namespace: &str, names: &[&str]| {
        ctx.project.base_chain(t.self_ty()).skip(1).filter_map(Ty::def).any(|b| b.namespace == namespace && names.contains(&b.name))
    };
    let application = below("System", &["ApplicationException"]);
    for (namespace, suffix) in [("System.IO", "Stream"), ("System.Collections", "Queue"), ("System.Collections", "Stack")] {
        if t.base().is_some_and(|b| b.is_named(namespace, suffix, 0)) && !t.name.ends_with(suffix) {
            ctx.report("CA1710", name, format!("End the name of `{}` with `{suffix}`", t.name));
        }
    }
    let expected = [
        ("Attribute", attribute),
        ("Exception", is_exception(ctx, t) && t.special != Special::Exception && !application),
        ("EventArgs", ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is_named("System", "EventArgs", 0))),
    ];
    for (suffix, needed) in expected {
        if needed && !t.name.ends_with(suffix) {
            ctx.report("CA1710", name, format!("End the name of `{}` with `{suffix}`", t.name));
        } else if !needed && !(application && suffix == "Exception") && t.name.ends_with(suffix) && t.name != suffix && !t.is_interface() {
            ctx.report("CA1711", name, format!("`{}` ends with `{suffix}` but is not one", t.name));
        }
    }
    let flags = t.attribute("FlagsAttribute").is_some();
    if t.is_enum() && (t.name.ends_with("Enum") || t.name.ends_with("Flags") || t.name.ends_with("Flag") && !flags)
        || t.is_delegate() && t.name.ends_with("Delegate")
    {
        ctx.report("CA1711", name, format!("The suffix of `{}` repeats what kind of type it is", t.name));
    }
    let prefixed = |s: &str, p: char| s.starts_with(p) && (s.len() == 1 || s.chars().nth(1).is_some_and(char::is_uppercase));
    if t.is_interface() && !prefixed(t.name, 'I') {
        ctx.report("CA1715", name, format!("Interface names start with `I`: `I{}`", t.name));
    }
    // `T1` is fine, `Type` is not.
    let typed = |s: &str| s.strip_prefix('T').is_some_and(|r| !r.starts_with(char::is_lowercase));
    for p in node.child(Field::TypeParameters).into_iter().flat_map(|l| l.find_all(Kind::TypeParameter)) {
        if let Some(n) = p.name().filter(|n| (n.text().len() > 1 || t.arity > 1) && !typed(n.text())) {
            ctx.report("CA1715", n, format!("Type parameter names start with `T`: `T{}`", n.text()));
        }
    }
}

fn enums<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    let values: Vec<_> = t.members().all.iter().filter(|m| m.kind == MemberKind::EnumMember).collect();
    let flags = t.attribute("FlagsAttribute").is_some();
    if t.is_externally_visible() {
        for v in values.iter().filter_map(|v| v.decl.and_then(Node::name)) {
            underscore(ctx, v, true);
        }
        let zero = values.iter().find(|m| m.constant().is_some_and(Const::is_zero));
        match zero {
            None if !values.is_empty() && !flags => {
                // The first member has a value, or it would be 0 itself.
                let first = values.first().and_then(|v| v.decl).filter(|d| node.contains(*d) && !values.iter().any(|v| v.name == "None"));
                let edits = first.map(|f| {
                    let own_line = ctx.file.line_col(f.start()).1 as usize == ctx.file.indent_at(f.start()).len();
                    let gap = if own_line { format!("{}{}", ctx.file.newline(), ctx.file.indent_at(f.start())) } else { " ".to_string() };
                    insert(f.start(), format!("None = 0,{gap}"))
                });
                let message = format!("`default({})` has no name; add a member with value 0", t.name);
                ctx.report_fix("CA1008", name, message, Safety::Suggestion, edits.into_iter().collect());
            }
            Some(z) if flags && z.name != "None" => {
                ctx.report("CA1008", z.decl.and_then(Node::name).unwrap_or(name), format!("Call the empty value of `{}` `None`", t.name))
            }
            _ => {}
        }
        let underlying = t.enum_underlying();
        if !(underlying == Special::Int32 || flags && matches!(underlying, Special::Int64 | Special::UInt64)) {
            let fits = values.iter().all(|v| v.constant().and_then(Const::as_int).is_some_and(|c| i32::try_from(c).is_ok()));
            let edits = node.find(Kind::BaseList).filter(|_| fits).map(|b| delete(name.end()..b.end())).into_iter().collect();
            ctx.report_fix("CA1028", name, format!("`{}` does not use `int` storage", t.name), Safety::Suggestion, edits);
        }
    }
    let mut seen: Vec<(i128, &str)> = Vec::new();
    for m in values {
        let (Some(v), Some(d)) = (m.constant().and_then(Const::as_int), m.decl) else { continue };
        let Some((_, first)) = seen.iter().find(|(s, _)| *s == v) else {
            seen.push((v, m.name));
            continue;
        };
        // `B = A` states the alias on purpose.
        if d.child(Field::Value).is_none_or(|e| e.unparen().kind().is_literal() || e.is(Kind::PrefixUnaryExpression)) {
            ctx.report("CA1069", d.name().unwrap_or(d), format!("`{}` has the same value as `{first}`", m.name));
        }
    }
}

fn obsolete<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if ctx.model.ty(name).is_named("System", "ObsoleteAttribute", 0) && node.args().next().is_none() {
        let owner = node.parent().and_then(Node::parent);
        let visible = owner.is_some_and(|o| {
            ctx.model.member_at(o).is_some_and(|m| m.is_externally_visible()) || ctx.model.type_at(o).is_some_and(|t| t.is_externally_visible())
        });
        if visible {
            ctx.report("CA1041", node, "Tell callers what to use instead");
        }
    }
}

fn underscore<'a>(ctx: &mut Ctx<'a, '_>, name: Node<'a>, visible: bool) {
    if visible && name.text().trim_start_matches('_').contains('_') {
        ctx.report("CA1707", name, format!("Remove the underscores from `{}`", name.text()));
    }
}

/// The analyzers have CA1047 for this, but leave C# to the compiler warning.
fn protected_in_sealed<'a>(ctx: &mut Ctx<'a, '_>, m: MemberRef<'a>, name: Node<'a>) {
    if m.container.is_class() && m.container.is_sealed() && m.access == Access::Protected && !m.is_override() {
        ctx.report("CS0628", name, format!("Nothing can derive from `{}`, so `protected` has no effect", m.container.name));
    }
}

fn exposed_list<'a>(ctx: &mut Ctx<'a, '_>, m: MemberRef<'a>, name: Node<'a>) {
    if is_list(m.ty) {
        ctx.report("CA1002", name, format!("`{}` exposes `List<T>`; prefer a collection interface", m.name));
    }
    for p in m.params.iter().filter(|p| is_list(p.ty)) {
        if let Some(d) = p.decl.and_then(Node::name) {
            ctx.report("CA1002", d, format!("`{}` exposes `List<T>`; prefer a collection interface", p.name));
        }
    }
}

/// `[LibraryImport]` declares a plain extern method when no argument needs marshalling.
fn forwards<'a>(m: MemberRef<'a>, import: &cslint_lint::semantic::symbol::Attr<'a>) -> bool {
    let plain = |t: Ty<'a>| {
        t.is_void() || t.is_pointer() || t.is_enum() || t.is_numeric() && !t.is(Special::Char) || matches!(t.special(), Special::IntPtr | Special::UIntPtr)
    };
    let last_error = import.named.iter().any(|(n, _)| *n == "SetLastError");
    !last_error && plain(m.ty) && m.params.iter().all(|p| !p.by_ref() && plain(p.ty))
}

fn is_list<'a>(t: Ty<'a>) -> bool {
    t.is_named("System.Collections.Generic", "List", 1)
}

fn methods<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let visible = m.is_externally_visible();
    let contract = ctx.project.is_contract(m);
    // The generator implements these with marshalling code, which hides them from the analyzers.
    let generated = m.attribute("LibraryImportAttribute").is_some_and(|a| !forwards(m, a));
    let native = m.attribute("DllImportAttribute").is_some() || m.attribute("LibraryImportAttribute").is_some() && !generated;
    if visible && !contract && !generated {
        underscore(ctx, name, true);
        if m.is_static() && m.access == Access::Public && m.container.arity > 0 && m.type_params.is_empty() {
            ctx.report("CA1000", name, format!("Callers must spell out type arguments to reach `{}`", m.name));
        }
        exposed_list(ctx, m, name);
        let by_ref: Vec<_> = m.params.iter().filter(|p| !p.flags.has(Flags::THIS)).collect();
        // The Try pattern is what `out` is for.
        let try_pattern = m.name.starts_with("Try") && m.ty.is_bool();
        for p in by_ref {
            if p.flags.has(Flags::OUT) && !try_pattern && m.name != "Deconstruct" {
                ctx.report("CA1021", name, format!("Return `{}` instead of using `out`", p.name));
            } else if p.flags.has(Flags::REF) {
                ctx.report("CA1045", p.decl.and_then(Node::name).unwrap_or(name), format!("`{}` is passed by `ref`", p.name));
            }
        }
    }
    protected_in_sealed(ctx, m, name);
    let token = |t: Ty<'a>| t.is_named("System.Threading", "CancellationToken", 0);
    if !contract {
        if let Some(i) = m.params.iter().position(|p| token(p.ty) && !p.flags.any(Flags::REF | Flags::OUT)) {
            let progress = |t: Ty<'a>| t.is_named("System", "IProgress", 1);
            let rest = &m.params[i + 1..];
            // Tokens may be followed by parameters that have to come last themselves.
            if !rest
                .iter()
                .all(|p| p.is_params() || p.is_optional() || token(p.ty) || progress(p.ty) || p.flags.any(Flags::REF | Flags::OUT) || !p.attributes.is_empty())
                && !(i == 0 && m.is_extension())
            {
                ctx.report("CA1068", name, "Put the `CancellationToken` last");
            }
        }
    }
    if visible && native {
        ctx.report("CA1401", name, format!("Do not expose the native function `{}`", m.name));
    }
}

fn constructors<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    protected_in_sealed(ctx, m, name);
    if m.is_externally_visible() {
        exposed_list(ctx, m, name);
    }
}

fn properties<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    protected_in_sealed(ctx, m, name);
    protected_in_sealed(ctx, m, name);
    if !m.is_externally_visible() || ctx.project.is_contract(m) {
        return;
    }
    underscore(ctx, name, true);
    if m.is_static() && m.access == Access::Public && m.container.arity > 0 {
        ctx.report("CA1000", name, format!("Callers must spell out type arguments to reach `{}`", m.name));
    }
    if is_list(m.ty) {
        ctx.report("CA1002", name, format!("`{}` exposes `List<T>`; prefer a collection interface", m.name));
    }
    let setter = m.setter.filter(|s| s.access.is_external());
    if setter.is_some() && m.getter.is_none_or(|g| !g.access.is_external()) {
        ctx.report("CA1044", name, format!("Callers can set `{}` but not read it", m.name));
    }
    let attribute = derives(ctx, m.container, Special::Attribute);
    if m.ty.element().is_some() && !attribute {
        ctx.report("CA1819", name, format!("Callers can change the array behind `{}`", m.name));
    }
    let collection = ctx.project.implements(m.ty, "System.Collections.Generic", "ICollection", 1).is_some()
        || ctx.project.implements(m.ty, "System.Collections", "ICollection", 0).is_some();
    let immutable = m.ty.def().is_some_and(|d| d.namespace == "System.Collections.Immutable" || d.name.starts_with("ReadOnly"));
    if setter.is_some_and(|s| !s.init) && collection && !immutable && m.ty.element().is_none() && !m.ty.is_string() {
        ctx.report("CA2227", name, format!("Callers can replace the whole collection `{}`; remove the setter", m.name));
    }
}

fn fields<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_field()), node.name()) else { return };
    protected_in_sealed(ctx, m, name);
    if !m.is_externally_visible() {
        return;
    }
    if m.is_static() || m.is_const() {
        underscore(ctx, name, true);
    }
    exposed_list(ctx, m, name);
    let layout = m.container.attribute("StructLayoutAttribute").is_some();
    if !m.is_static() && !m.is_const() && !layout {
        ctx.report("CA1051", name, format!("Expose `{}` through a property", m.name));
    }
    if m.is_static() && !m.is_const() && !m.flags.has(Flags::READONLY) {
        ctx.report("CA2211", name, format!("Anyone can change the static field `{}`", m.name));
    }
}

fn events<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(v) = node.modifiers().find(|m| m.text() == "virtual") {
        let name = node.descendants().find(|n| n.is(Kind::VariableDeclarator)).and_then(Node::name).unwrap_or(node);
        let overridden = ctx.model.enclosing_type(node).is_none_or(|t| ctx.usage.ty(t).derived > 0 || ctx.foreign.ty(t).derived > 0);
        ctx.report_fix(
            "CA1070",
            name,
            "An override of a field-like event gets its own delegate and misses subscribers",
            Safety::Suggestion,
            if overridden { vec![] } else { vec![delete(v.start()..v.next_leaf().map_or(v.end(), Node::start))] },
        );
    }
}
