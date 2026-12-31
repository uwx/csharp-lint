//! The analyzers for code that .NET can generate: interop with native code and COM, and regular expressions.
use cslint_lint::project::LangVersion;
use cslint_lint::semantic::symbol::{Attr, Const, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, insert, replace};
use cslint_rules_base::compiler_signatures::attribute_is;
use cslint_rules_base::edits::{fresh_name_after, type_name};

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["SYSLIB1045"],
        kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
        run: generated_regex,
    },
    Check { ids: &["SYSLIB1054", "SYSLIB1092"], kinds: &[Kind::MethodDeclaration], run: native_method },
    Check { ids: &["SYSLIB1055", "SYSLIB1056", "SYSLIB1057", "SYSLIB1058", "SYSLIB1060", "SYSLIB1061"], kinds: &[Kind::Attribute], run: marshallers },
    Check { ids: &["SYSLIB1090", "SYSLIB1096"], kinds: &[Kind::InterfaceDeclaration], run: com_interface },
    Check { ids: &["SYSLIB1097"], kinds: &[Kind::ClassDeclaration], run: com_class },
    Check {
        ids: &["SYSLIB1098"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration],
        run: com_hosting,
    },
    Check { ids: &["SYSLIB1099"], kinds: &[Kind::CastExpression, Kind::AsExpression], run: mixed_com },
];

const INTEROP: &str = "System.Runtime.InteropServices";
const MARSHALLING: &str = "System.Runtime.InteropServices.Marshalling";

fn attribute<'a>(attributes: &'a [Attr<'a>], namespace: &str, name: &str) -> Option<&'a Attr<'a>> {
    attributes.iter().find(|a| a.ty.def().is_some_and(|d| d.is_named(namespace, name)))
}

/// Declares the generated method at the end of the type and uses it.
fn generated<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>, creates: bool) -> Vec<Edit> {
    let types: Vec<Node<'a>> = node.ancestors().filter(|a| a.kind().is_type_declaration()).collect();
    let Some(owner) = types.first().copied().filter(|_| node.args().all(|a| a.name().is_none())) else { return vec![] };
    let (mut settings, mut rest) = (Vec::new(), Vec::new());
    for (i, a) in node.args().enumerate() {
        if matches!(m.params.get(i).map(|p| p.name), Some("pattern" | "options")) { settings.push(a) } else { rest.push(a.text()) }
    }
    // Attributes cannot see the variables of a method, and other parts of the type may use the name.
    let parted = ctx.model.enclosing_type(node).and_then(|t| t.decls.get()).is_none_or(|d| d.len() > 1);
    let local = parted || settings.iter().any(|a| a.walk().any(|n| ctx.model.local(n).is_some()));
    let close = owner.last_leaf();
    let line = ctx.file.line_range(close.line());
    let alone = ctx.file.slice(line.start..close.start()).trim().is_empty();
    if local || !alone || close.text() != "}" || types.iter().any(|t| t.is_any(&[Kind::InterfaceDeclaration, Kind::EnumDeclaration])) {
        return vec![];
    }
    let mut edits = Vec::new();
    for t in types.iter().filter(|t| !t.has_modifier("partial")) {
        let Some(keyword) = t.children().find(|c| matches!(c.text(), "class" | "struct" | "record")) else { return vec![] };
        edits.push(insert(keyword.start(), "partial "));
    }
    let regex = type_name(ctx, node, "System.Text.RegularExpressions", "Regex");
    let attribute = regex.replace("Regex", "GeneratedRegex");
    let name = fresh_name_after(node, "GeneratedPattern", ctx.fixes("SYSLIB1045"));
    let given: Vec<&str> = settings.iter().map(|a| a.text()).collect();
    let (nl, indent) = (ctx.file.newline(), ctx.file.indent_at(owner.start()));
    let step = if indent.starts_with('\t') { "\t" } else { "    " };
    let method = format!("{nl}{indent}{step}[{attribute}({})]{nl}{indent}{step}private static partial {regex} {name}();{nl}", given.join(", "));
    edits.push(insert(line.start, method));
    edits.push(replace(node, if creates { format!("{name}()") } else { format!("{name}().{}({})", m.name, rest.join(", ")) }));
    edits
}

fn generated_regex<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let expressions = "System.Text.RegularExpressions";
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named(expressions, "Regex")) else { return };
    let creates = !node.is(Kind::InvocationExpression);
    if !creates && !(m.is_static() && matches!(m.name, "Count" | "EnumerateMatches" | "IsMatch" | "Match" | "Matches" | "Replace" | "Split")) {
        return;
    }
    if ctx.project.info.lang_version < LangVersion(110) || ctx.project.find_type(expressions, "GeneratedRegexAttribute", 0).is_none() {
        return;
    }
    let mut pattern = false;
    for (i, a) in node.args().enumerate() {
        let name = a.name().map(Node::text).or_else(|| m.params.get(i).map(|p| p.name));
        let value = a.expr().and_then(|e| ctx.model.constant(e));
        match name {
            Some("pattern") if value.is_some_and(|c| c.as_str().is_some()) => pattern = true,
            Some("options") if value.and_then(Const::as_int).is_some_and(|o| o & 0x400 == 0) => {}
            // A time limit would be lost, and options have to be known.
            Some("pattern" | "options" | "matchTimeout") => return,
            _ => {}
        }
    }
    if pattern {
        let edits = generated(ctx, node, m, creates);
        ctx.report_fix("SYSLIB1045", node, "This can be generated at compile time with `[GeneratedRegex]`", Safety::Suggestion, edits);
    }
}

/// The generated code handles numbers and pointers like the runtime does; everything else needs more attributes.
fn library_import<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, native: Node<'a>, m: MemberRef<'a>) -> Vec<Edit> {
    let number = |t: Ty<'a>| {
        use cslint_lint::semantic::symbol::Special as S;
        let known = [S::SByte, S::Byte, S::Int16, S::UInt16, S::Int32, S::UInt32, S::Int64, S::UInt64, S::Single, S::Double, S::IntPtr, S::UIntPtr];
        t.is_pointer() || t.is_enum() || known.iter().any(|s| t.is(*s))
    };
    let options = native.args().skip(1).all(|a| matches!(a.text().split('=').next().map(str::trim), Some("EntryPoint" | "SetLastError")));
    let plain = options && (m.ty.is_void() || number(m.ty)) && m.params.iter().all(|p| number(p.ty) && p.attributes.is_empty());
    let (Some(name), Some(ty), Some(external)) = (native.name(), node.ty(), node.modifiers().find(|m| m.text() == "extern")) else { return vec![] };
    if !plain || !ctx.project.info.allow_unsafe || !cslint_rules_base::edits::one_target(ctx) || node.find_all(Kind::AttributeList).count() > 1 {
        return vec![];
    }
    let mut edits = vec![
        replace(name, name.text().replace("DllImport", "LibraryImport")),
        cslint_rules_base::edits::without_word(external),
        insert(ty.start(), "partial "),
    ];
    for t in node.ancestors().filter(|a| a.kind().is_type_declaration() && !a.has_modifier("partial")) {
        let Some(keyword) = t.children().find(|c| matches!(c.text(), "class" | "struct" | "record")) else { return vec![] };
        edits.push(insert(keyword.start(), "partial "));
    }
    edits
}

fn native_method<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if attribute(m.attributes(), INTEROP, "LibraryImportAttribute").is_some() {
        for p in m.params.iter().filter(|p| p.ty.element().is_some() && !p.ty.is_pointer() && !p.by_ref()) {
            let marked = p.attributes.iter().any(|a| a.is("System.Runtime.InteropServices.InAttribute") || a.is("System.Runtime.InteropServices.OutAttribute"));
            if let Some(decl) = p.decl.filter(|d| !marked && node.contains(*d)) {
                if let Some(at) = decl.name() {
                    let edits = vec![insert(decl.start(), "[In] ")];
                    ctx.report_fix("SYSLIB1092", at, "Say with `[In]` and `[Out]` in which direction the array is copied", Safety::Suggestion, edits);
                }
            }
        }
        return;
    }
    let native = node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).find(|a| attribute_is(*a, "DllImport"));
    let Some(native) = native.filter(|_| node.has_modifier("extern")) else { return };
    // `[LibraryImport]` has nothing like these.
    let unsupported = native.args().any(|a| matches!(a.text().split('=').next().map(str::trim), Some("BestFitMapping" | "ThrowOnUnmappableChar")));
    let shapes = m.params.iter().any(|p| p.ty.is_named("System.Text", "StringBuilder", 0) || p.ty.is_named(INTEROP, "HandleRef", 0));
    let by_reference = node.ty().is_some_and(|t| t.text().starts_with("ref "));
    let generator = ctx.project.find_type(INTEROP, "LibraryImportAttribute", 0).is_some();
    if generator && !unsupported && !shapes && !by_reference && node.params().all(|p| p.name().is_none_or(|n| n.text() != "__arglist")) {
        let message = format!("The code to call `{}` can be generated at compile time with `[LibraryImport]`", name.text());
        ctx.report_fix("SYSLIB1054", name, message, Safety::Suggestion, library_import(ctx, node, native, m));
    }
}

fn marshallers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let null = |a: Node<'a>| a.expr().is_some_and(|e| e.is(Kind::NullLiteral));
    let args: Vec<Node<'a>> = node.args().collect();
    let named = |a: Node<'a>| a.expr().filter(|e| e.is(Kind::TypeofExpression)).and_then(|e| e.ty().or_else(|| e.first_named()));
    if attribute_is(node, "NativeMarshalling") {
        let Some(first) = args.first() else { return };
        if null(*first) {
            ctx.report("SYSLIB1058", *first, "This has to name a marshaller");
        } else if let Some(at) = named(*first) {
            let entry = ctx.model.ty(at).def().filter(|d| d.is_source());
            if entry.is_some_and(|d| attribute(d.attributes(), MARSHALLING, "CustomMarshallerAttribute").is_none()) {
                ctx.report("SYSLIB1058", at, "The marshaller needs a `[CustomMarshaller]` attribute");
            }
        }
        return;
    }
    if !attribute_is(node, "CustomMarshaller") || args.len() != 3 {
        return;
    }
    for a in [args[0], args[2]] {
        if null(a) {
            ctx.report("SYSLIB1055", a, "This has to name a type");
            return;
        }
    }
    let (Some(managed), Some(at)) = (named(args[0]), named(args[2])) else { return };
    let (managed, mode) = (ctx.model.ty(managed), args[1].text().rsplit('.').next().unwrap_or(""));
    let Some(shape) = ctx.model.ty(at).def() else { return };
    if shape.is_value_type() {
        if matches!(mode, "ElementIn" | "ElementRef" | "ElementOut") {
            ctx.report("SYSLIB1060", at, format!("`{}` is a value type, so it cannot marshal elements one at a time", shape.name));
        } else if shape.is_source() {
            stateful_signatures(ctx, shape, managed, at);
        }
        return;
    }
    if !shape.is_class() || !shape.is_static() {
        ctx.report("SYSLIB1060", at, format!("`{}` must be a static class or a struct", shape.name));
        return;
    }
    if !shape.is_source() {
        return;
    }
    let out = matches!(mode, "Default" | "ManagedToUnmanagedIn" | "UnmanagedToManagedOut" | "ManagedToUnmanagedRef" | "UnmanagedToManagedRef");
    let back = matches!(mode, "Default" | "ManagedToUnmanagedOut" | "UnmanagedToManagedIn" | "ManagedToUnmanagedRef" | "UnmanagedToManagedRef");
    let takes = |m: MemberRef<'a>| m.params.first().is_some_and(|p| p.ty.same(managed));
    let missing_out = out && !shape.members().named("ConvertToUnmanaged").iter().any(|m| takes(*m));
    let missing_back = back && !["ConvertToManaged", "ConvertToManagedFinally"].iter().any(|n| shape.members().named(n).iter().any(|m| m.ty.same(managed)));
    let same_signature = |name: &str| shape.members().named(name).iter().any(|m| m.params.len() == 1 && m.params[0].ty.same(managed));
    let want_out = missing_out;
    let want_back = missing_back && !same_signature("ConvertToManaged") && !same_signature("ConvertToManagedFinally");
    let special = managed.special();
    let simple = special.is_numeric() && special != cslint_lint::semantic::symbol::Special::Decimal
        || matches!(special, cslint_lint::semantic::symbol::Special::Boolean | cslint_lint::semantic::symbol::Special::Char);
    for (missing, name) in [(missing_out, "ConvertToUnmanaged"), (missing_back, "ConvertToManaged")] {
        if missing {
            let edits = if simple && std::ptr::eq(node.file(), ctx.file) {
                shape
                    .decls
                    .get()
                    .and_then(|d| d.first())
                    .filter(|owner| std::ptr::eq(owner.file(), ctx.file))
                    .and_then(|owner| {
                        let close = owner.last_leaf();
                        if close.text() != "}" {
                            return None;
                        }
                        let ty = cslint_rules_base::edits::spell_type(ctx, at, managed);
                        let out = format!("public static {ty} ConvertToUnmanaged({ty} managed) => managed;");
                        let back = format!("public static {ty} ConvertToManaged({ty} unmanaged) => unmanaged;");
                        let members: Vec<String> =
                            [(want_out, &out), (want_back, &back)].into_iter().filter(|(needed, _)| *needed).map(|(_, text)| text.clone()).collect();
                        if members.is_empty() {
                            return None;
                        }
                        let mut edits = cslint_rules_base::edits::new_members(ctx, *owner, &members);
                        if edits.is_empty() {
                            edits.push(insert(close.start(), format!("{} ", members.join(" "))));
                        }
                        Some(edits)
                    })
                    .unwrap_or_default()
            } else {
                vec![]
            };
            ctx.report_fix("SYSLIB1057", at, format!("`{}` needs a method `{name}` for `{}`", shape.name, managed.display()), Safety::Suggestion, edits);
        }
    }
    if missing_out || missing_back {
        return;
    }
    stateless_signatures(ctx, shape, managed, at);
}

/// Whether `ty` is an unmanaged type; `None` when a referenced type cannot be inspected.
fn unmanaged<'a>(ty: Ty<'a>) -> Option<bool> {
    fn walk<'a>(ty: Ty<'a>, seen: &mut Vec<TypeRef<'a>>) -> Option<bool> {
        if ty.has_error() {
            return None;
        }
        if ty.is_void() {
            return Some(false);
        }
        if ty.is_pointer() || ty.is_enum() {
            return Some(true);
        }
        let special = ty.special();
        if special.is_numeric() || special == Special::Boolean {
            return Some(true);
        }
        if let Some(inner) = ty.nullable_underlying() {
            return walk(inner, seen);
        }
        if let Some(elements) = ty.tuple_elements() {
            let mut result = Some(true);
            for element in elements {
                match walk(*element, seen) {
                    Some(false) => return Some(false),
                    None => result = None,
                    Some(true) => {}
                }
            }
            return result;
        }
        if ty.is_type_param() {
            return None;
        }
        if ty.is_value_type() {
            let def = ty.def()?;
            if !def.is_source() {
                return None;
            }
            if seen.contains(&def) {
                return Some(true);
            }
            seen.push(def);
            let mut result = Some(true);
            for m in def.members().all.iter().filter(|m| m.is_field() && !m.is_static()) {
                match walk(m.ty, seen) {
                    Some(false) => {
                        seen.pop();
                        return Some(false);
                    }
                    None => result = None,
                    Some(true) => {}
                }
            }
            seen.pop();
            return result;
        }
        if ty.is_reference_type() || ty.is_dynamic() {
            return Some(false);
        }
        None
    }
    walk(ty, &mut Vec::new())
}

/// Signatures of a stateless (static class) marshaller must agree on the native type.
fn stateless_signatures<'a>(ctx: &mut Ctx<'a, '_>, shape: TypeRef<'a>, managed: Ty<'a>, at: Node<'a>) {
    let methods = shape.members();
    let out: Vec<MemberRef<'a>> =
        methods.named("ConvertToUnmanaged").iter().copied().filter(|m| m.is_method() && m.params.first().is_some_and(|p| p.ty.same(managed))).collect();
    let back: Vec<MemberRef<'a>> = ["ConvertToManaged", "ConvertToManagedFinally"]
        .iter()
        .flat_map(|name| methods.named(name).iter().copied())
        .filter(|m| m.is_method() && m.ty.same(managed) && !m.params.is_empty())
        .collect();
    let native = out.first().map(|m| m.ty);
    if let Some(native) = native {
        if out.iter().any(|m| !m.ty.same(native)) {
            ctx.report("SYSLIB1061", at, "The `ConvertToUnmanaged` overloads have to return the same type");
            return;
        }
        if unmanaged(native) == Some(false) {
            ctx.report("SYSLIB1056", at, format!("`{}` is not an unmanaged type", native.display()));
            return;
        }
        if back.iter().any(|m| !m.params[0].ty.same(native)) {
            ctx.report("SYSLIB1061", at, format!("The marshaller methods have to agree on the native type `{}`", native.display()));
        }
        return;
    }
    let Some(first) = back.first() else { return };
    let native = first.params[0].ty;
    if unmanaged(native) == Some(false) {
        ctx.report("SYSLIB1056", at, format!("`{}` is not an unmanaged type", native.display()));
    } else if back.iter().any(|m| !m.params[0].ty.same(native)) {
        ctx.report("SYSLIB1061", at, format!("The marshaller methods have to agree on the native type `{}`", native.display()));
    }
}

/// Signatures of a stateful (struct) marshaller must agree on the native type.
fn stateful_signatures<'a>(ctx: &mut Ctx<'a, '_>, shape: TypeRef<'a>, managed: Ty<'a>, at: Node<'a>) {
    let methods = shape.members();
    let to_unmanaged = methods.named("ToUnmanaged").iter().copied().find(|m| m.is_method() && m.params.is_empty());
    let from: Vec<MemberRef<'a>> = methods.named("FromUnmanaged").iter().copied().filter(|m| m.is_method() && m.params.len() == 1).collect();
    let to_managed: Vec<MemberRef<'a>> = ["ToManaged", "ToManagedFinally"]
        .iter()
        .flat_map(|name| methods.named(name).iter().copied())
        .filter(|m| m.is_method() && m.params.len() == 1 && m.ty.same(managed))
        .collect();
    let mut native = to_unmanaged.map(|m| m.ty);
    if let Some(t) = native {
        if unmanaged(t) == Some(false) {
            ctx.report("SYSLIB1056", at, format!("`{}` is not an unmanaged type", t.display()));
            return;
        }
    }
    for m in from.iter().chain(to_managed.iter()) {
        let t = m.params[0].ty;
        if let Some(native) = native {
            if !t.same(native) {
                ctx.report("SYSLIB1061", at, format!("The marshaller methods have to agree on the native type `{}`", native.display()));
                return;
            }
        } else {
            if unmanaged(t) == Some(false) {
                ctx.report("SYSLIB1056", at, format!("`{}` is not an unmanaged type", t.display()));
                return;
            }
            native = Some(t);
        }
    }
}

fn is_generated<'a>(t: TypeRef<'a>) -> bool {
    attribute(t.attributes(), MARSHALLING, "GeneratedComInterfaceAttribute").is_some()
}

fn com_interface<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    let kind = attribute(t.attributes(), INTEROP, "InterfaceTypeAttribute");
    let unknown = kind.and_then(|k| k.const_arg(0)).and_then(Const::as_int) == Some(1);
    if is_generated(t) {
        if let Some(at) = kind.filter(|_| !unknown).and_then(|k| k.decl) {
            ctx.report("SYSLIB1090", at, "Code is only generated for interfaces based on `IUnknown`");
        }
        return;
    }
    let simple = t.members().all.iter().all(|m| !m.ty.is_object() && m.params.iter().all(|p| !p.ty.is_object()));
    let known = ctx.project.find_type(MARSHALLING, "GeneratedComInterfaceAttribute", 0).is_some();
    if known && unknown && simple && attribute(t.attributes(), INTEROP, "ComImportAttribute").is_some() {
        let mut edits = cslint_rules_base::edits::with_attribute(ctx, node, MARSHALLING, "GeneratedComInterface");
        if let Some(decl) = attribute(t.attributes(), INTEROP, "ComImportAttribute").and_then(|a| a.decl) {
            edits.push(cslint_rules_base::edits::without_attribute(decl));
        }
        if !node.modifiers().any(|m| m.text() == "partial") {
            if let Some(keyword) = node.find(Kind::KwInterface) {
                edits.push(insert(keyword.start(), "partial "));
            }
        }
        ctx.report_fix("SYSLIB1096", name, "The code for this interface can be generated with `[GeneratedComInterface]`", Safety::Suggestion, edits);
    }
}

fn com_class<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    let implements = t.interfaces().iter().filter_map(|i| i.def()).any(is_generated);
    if implements && attribute(t.attributes(), MARSHALLING, "GeneratedComClassAttribute").is_none() {
        let owner = t.decls.get().and_then(|d| d.first()).copied().filter(|d| std::ptr::eq(d.file(), ctx.file));
        let mut edits = owner.map(|o| cslint_rules_base::edits::with_attribute(ctx, o, MARSHALLING, "GeneratedComClass")).unwrap_or_default();
        if !edits.is_empty() {
            for d in std::iter::once(node).chain(node.ancestors()).filter(|a| a.kind().is_type_declaration() && !a.has_modifier("partial")) {
                let Some(keyword) = d.children().find(|c| matches!(c.text(), "class" | "struct" | "record")) else { continue };
                edits.push(insert(keyword.start(), "partial "));
            }
        }
        let message = format!("`{}` cannot be passed to COM without `[GeneratedComClass]`", name.text());
        ctx.report_fix("SYSLIB1097", name, message, Safety::Suggestion, edits);
    }
}

/// COM hosting only runs built-in COM, so generated COM types cannot be exposed there.
fn com_hosting<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let enabled =
        ctx.project.info.properties.get("enablecomhosting").is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "enable" | "yes" | "on"));
    if !enabled {
        return;
    }
    let visible = attribute(t.attributes(), INTEROP, "ComVisibleAttribute").and_then(|a| a.const_arg(0)).and_then(Const::as_bool) == Some(true);
    if !visible {
        return;
    }
    let generated = attribute(t.attributes(), MARSHALLING, "GeneratedComClassAttribute").is_some()
        || ctx.model.project.all_interfaces(t.self_ty()).iter().any(|i| i.def().is_some_and(is_generated));
    if generated {
        if let Some(name) = node.name() {
            ctx.report("SYSLIB1098", name, format!("`{}` cannot be exposed through COM hosting with generated COM interop", name.text()));
        }
    }
}

/// The two kinds of COM objects cannot be cast to each other.
fn mixed_com<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(mut value) = node.expr().or_else(|| node.left()) else { return };
    // `(I1)(object)value`
    while let Some(inner) = Some(value.unparen()).filter(|v| v.is(Kind::CastExpression) && ctx.model.ty(*v).is_object()).and_then(Node::expr) {
        value = inner;
    }
    let imported = |t: Ty<'a>| t.def().is_some_and(|d| attribute(d.attributes(), INTEROP, "ComImportAttribute").is_some());
    let generated = |t: Ty<'a>| t.def().is_some_and(|d| is_generated(d) || attribute(d.attributes(), MARSHALLING, "GeneratedComClassAttribute").is_some());
    let (from, to) = (ctx.model.ty(value), ctx.model.ty(node));
    if imported(from) && generated(to) || generated(from) && imported(to) {
        ctx.report("SYSLIB1099", node, format!("`{}` is never a `{}`", from.display(), to.display()));
    }
}
