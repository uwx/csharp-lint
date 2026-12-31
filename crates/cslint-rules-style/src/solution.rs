//! Rules that need to know every use in the solution.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Access, Attr, Const, Flags, MemberKind, MemberRef, Special, TypeKind, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::access_expression;
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check { ids: &["UnassignedReadonlyField"], kinds: &[Kind::VariableDeclarator], run: unassigned_readonly },
    Check {
        ids: &[
            "UnusedMember.Global",
            "UnusedMember.Local",
            "UnusedMemberInSuper.Global",
            "UnusedMemberInSuper.Local",
            "UnusedMethodReturnValue.Global",
            "UnusedMethodReturnValue.Local",
            "MemberCanBePrivate.Global",
            "MemberCanBePrivate.Local",
            "MemberCanBeProtected.Global",
            "MemberCanBeProtected.Local",
            "UnusedAutoPropertyAccessor.Global",
            "UnusedAutoPropertyAccessor.Local",
            "AutoPropertyCanBeMadeGetOnly.Global",
            "AutoPropertyCanBeMadeGetOnly.Local",
            "PropertyCanBeMadeInitOnly.Global",
            "PropertyCanBeMadeInitOnly.Local",
            "NotAccessedField.Global",
            "NotAccessedField.Local",
            "UnassignedField.Global",
            "UnassignedField.Local",
            "VirtualMemberNeverOverridden.Global",
            "VirtualMemberNeverOverridden.Local",
            "UnusedMemberHierarchy.Global",
            "UnusedMemberHierarchy.Local",
        ],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::VariableDeclarator,
            Kind::ConstructorDeclaration,
            Kind::EnumMemberDeclaration,
        ],
        run: member,
    },
    Check {
        ids: &[
            "UnusedType.Global",
            "UnusedType.Local",
            "ClassNeverInstantiated.Global",
            "ClassNeverInstantiated.Local",
            "ClassCanBeSealed.Global",
            "ClassCanBeSealed.Local",
            "ClassWithVirtualMembersNeverInherited.Global",
            "ClassWithVirtualMembersNeverInherited.Local",
        ],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::RecordDeclaration,
            Kind::DelegateDeclaration,
        ],
        run: type_usage,
    },
    Check {
        ids: &["FieldCanBeMadeReadOnly.Global", "FieldCanBeMadeReadOnly.Local", "IDE0044", "ConvertToConstant.Global", "ConvertToConstant.Local"],
        kinds: &[Kind::VariableDeclarator],
        run: field_modifiers,
    },
    Check { ids: &["NotAccessedPositionalProperty.Global", "NotAccessedPositionalProperty.Local"], kinds: &[Kind::RecordDeclaration], run: positional },
    Check { ids: &["NotAccessedPrimaryConstructorParameterCompiler"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration], run: primary_parameters },
];

fn suffix(mut ty: TypeRef<'_>, access: Access) -> &'static str {
    if access == Access::Private {
        return "Local";
    }
    loop {
        if ty.access == Access::Private || ty.flags.has(Flags::FILE) {
            return "Local";
        }
        let Some(parent) = ty.container else { return "Global" };
        ty = parent;
    }
}

/// ASP.NET creates these types and calls their members.
fn framework_driven<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    ctx.project.base_chain(t.self_ty()).skip(1).filter_map(Ty::def).any(|b| {
        !b.is_source() && matches!(b.name, "PageModel" | "ControllerBase" | "ViewComponent" | "TagHelper" | "Hub" | "DbContext" | "Migration" | "ComponentBase")
    })
}

fn in_markup<'a>(ctx: &Ctx<'a, '_>, name: &str) -> bool {
    ctx.project.info.markup_words.contains(name)
}

/// Something outside the analyzed code may use the member: a contract, an attribute, an entry point.
fn has_hidden_uses<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    // Serializers reach every member through reflection.
    m.container.attribute("SerializableAttribute").is_some()
        // Attributes such as PublicAPI say the type is used from outside the solution.
        || m.container.attributes().iter().any(|a| !is_harmless(a))
        // The layout matters to someone else even when no code reads the field.
        || m.is_field() && m.container.attribute("StructLayoutAttribute").is_some()
        || m.access != Access::Private && (in_markup(ctx, m.name) || m.kind == MemberKind::Method && framework_driven(ctx, m.container))
        || m.kind == MemberKind::Constructor && framework_driven(ctx, m.container)
        || m.is_override()
        || super::unity::is_called_by_unity(ctx, m)
        || m.explicit_interface.is_some()
        || (m.flags.has(Flags::EXTERN) || m.flags.has(Flags::PARTIAL) && m.access != Access::Private) && m.attribute("LibraryImportAttribute").is_none()
        || m.attributes().iter().any(|a| !is_import(a) && !is_harmless(a) && !is_plain_marker(a))
        || m.is_static() && m.name == "Main" && ctx.project.info.is_executable
        || m.flags.has(Flags::REQUIRED)
        || !ctx.project.implemented(m).is_empty()
        // `[MemberData(nameof(Cases))]` and similar attributes reach the member by name.
        || ctx.model.nodes().any(|(n, i)| i.sym.member() == Some(m) && n.ancestors().any(|a| a.is(Kind::Attribute)))
}

fn access_modifier<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let holder = if node.is(Kind::VariableDeclarator) { node.parent()?.parent()? } else { node };
    let found: Vec<Node<'a>> = holder.modifiers().filter(|m| matches!(m.text(), "public" | "internal" | "protected" | "private")).collect();
    // `protected internal` has two tokens; leave those alone.
    if found.len() == 1 { found.first().copied() } else { None }
}

fn overriders<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> Vec<MemberRef<'a>> {
    let types = ctx.project.types.get().into_iter().flatten();
    let named = types.flat_map(|t| t.members().named(m.name).iter().copied());
    named.filter(|&x| x.is_override() && ctx.project.overridden(x).is_some_and(|f| f.member == m)).collect()
}

/// Members that only their own overriders use, through `base`.
fn hierarchy<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, name: Node<'a>) {
    if !m.is_overridable() || m.container.is_interface() || !(m.is_method() || m.is_property()) {
        return;
    }
    let u = ctx.usage.member(m);
    if u.base_reads + u.base_writes == 0 {
        return;
    }
    let id = format!("UnusedMemberHierarchy.{}", suffix(m.container, m.access));
    let (mut reads, mut writes) = (0, 0);
    for x in overriders(ctx, m) {
        let o = ctx.usage.member(x);
        reads += o.reads - o.base_reads;
        writes += o.writes - o.base_writes;
    }
    let get = u.base_reads > 0 && u.base_reads == u.reads && reads == 0;
    let set = u.base_writes > 0 && u.base_writes == u.writes && writes == 0;
    if m.is_method() {
        if get {
            ctx.report(&id, name, format!("Only overriders of `{}` use it", m.name));
        }
        return;
    }
    if (get || m.getter.is_none()) && (set || m.setter.is_none()) {
        ctx.report(&id, name, format!("Only overriders of `{}` use it", m.name));
        return;
    }
    let accessors = node.child(Field::Accessors);
    for (unused, kind) in [(get, Kind::KwGet), (set, Kind::KwSet)] {
        let accessor = accessors.and_then(|l| l.find_all(Kind::AccessorDeclaration).filter_map(Node::name).find(|n| n.is(kind)));
        if let Some(a) = accessor.filter(|_| unused) {
            ctx.report(&id, a, format!("Only overriders of `{}` use this accessor", m.name));
        }
    }
}

fn member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::IndexerDeclaration) {
        if let Some(m) = ctx
            .model
            .member_at(node)
            .filter(|m| !m.is_override() && m.explicit_interface.is_none() && m.attributes().is_empty() && ctx.project.implemented(m).is_empty())
        {
            init_only(ctx, node, m, suffix(m.container, m.access));
        }
        return;
    }
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    // A class nobody derives from is reported as a whole.
    let inherited = ctx.usage.ty(m.container).derived > 0;
    if m.flags.has(Flags::VIRTUAL)
        && !m.is_override()
        && m.container.is_class()
        && inherited
        && overriders(ctx, m).is_empty()
        && ctx.project.implemented(m).is_empty()
    {
        let keyword = node.modifiers().find(|x| x.text() == "virtual").unwrap_or(name);
        let id = format!("VirtualMemberNeverOverridden.{}", suffix(m.container, m.access));
        ctx.report(&id, keyword, format!("Nothing overrides `{}`", m.name));
    }
    if m.is_property() && !m.is_override() && m.explicit_interface.is_none() && m.attributes().is_empty() && ctx.project.implemented(m).is_empty() {
        init_only(ctx, node, m, suffix(m.container, m.access));
    }
    if has_hidden_uses(ctx, m) {
        return;
    }
    let u = ctx.usage.member(m);
    hierarchy(ctx, node, m, name);
    // Serializers and database mappers read and write these.
    if m.is_property() && (ctx.usage.ty(m.container).bound || ctx.foreign.ty(m.container).bound) {
        return;
    }
    // A static constructor runs before anything else in its type does, without being called.
    if m.kind == MemberKind::StaticConstructor {
        return;
    }
    let local = suffix(m.container, m.access);
    let used = u.reads + u.writes > 0;
    if !used {
        let (reads, writes) = used_below(ctx, m);
        if m.kind == MemberKind::Event && m.container.is_interface() {
            return;
        }
        if reads + writes > 0 {
            ctx.report(&format!("UnusedMemberInSuper.{local}"), name, format!("`{}` is only used through its implementations", m.name));
            // An accessor can still be unused everywhere.
            super_accessors(ctx, node, m, false);
            return;
        }
        // Private fields without a value are the compiler's business.
        if m.access == Access::Private && m.is_field() && node.child(Field::Value).is_none() {
            return;
        }
        // An unused class says enough.
        if m.kind == MemberKind::Constructor {
            if node.has_modifier("static") {
                return;
            }
            // Without any instance, only a constructor that takes something is worth a mention.
            let t = ctx.usage.ty(m.container);
            if t.mentions == 0 || t.created + t.derived == 0 && m.params.is_empty() {
                return;
            }
        }
        let removable = m.access == Access::Private
            && !ctx.usage.may_mean(m.name)
            && !node.is_any(&[Kind::VariableDeclarator, Kind::EnumMemberDeclaration])
            && !node.has(Kind::AttributeList)
            && !(node.is(Kind::MethodDeclaration) && node.has_modifier("partial"));
        let edits = if removable { vec![delete(whole_lines(node))] } else { vec![] };
        ctx.report_fix(&format!("UnusedMember.{local}"), name, format!("`{}` is never used", m.name.trim_start_matches('.')), Safety::Suggestion, edits);
        return;
    }
    let field = m.is_field() && !m.is_const() && !u.by_ref;
    if field && u.reads == 0 {
        // The compiler reports fields that only ever hold constants.
        let constant = |e: Node<'a>| ctx.model.constant(e).is_some();
        let trivial = m.access == Access::Private
            && node.child(Field::Value).is_none_or(constant)
            && ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && *n != name).all(|(n, _)| {
                let assignment = access_expression(n).outer_paren().parent().filter(|p| p.is(Kind::AssignmentExpression));
                assignment.and_then(Node::right).is_some_and(constant)
            });
        if !trivial {
            ctx.report(&format!("NotAccessedField.{local}"), name, format!("`{}` is assigned but never read", m.name));
        }
        return;
    }
    if field && u.writes == 0 && node.child(Field::Value).is_none() && m.access != Access::Private && !m.ty.is_value_type() && !m.flags.has(Flags::READONLY) {
        if super::unity::is_filled_by_unity(ctx, m) {
            return;
        }
        ctx.report(&format!("UnassignedField.{local}"), name, format!("Nothing assigns `{}`", m.name));
        return;
    }
    if m.is_property() && m.container.is_interface() {
        super_accessors(ctx, node, m, true);
    } else if m.is_property() && unused_accessor(ctx, node, m, local) {
        return;
    }
    if m.kind == MemberKind::Method && !m.ty.is_void() && u.results == 0 && !is_awaitable(m) {
        let returns = node.body().map(|b| b.walk().filter(|n| n.is(Kind::ReturnStatement)).filter_map(Node::expr).collect::<Vec<_>>());
        let fluent = returns.is_some_and(|r| {
            !r.is_empty()
                && r.iter().all(|e| {
                    let e = e.unparen();
                    e.is(Kind::This) || e.is(Kind::Identifier) && node.params().any(|p| p.name().is_some_and(|n| n.text() == e.text()))
                })
        });
        if !fluent {
            if let Some(t) = node.ty() {
                ctx.report(&format!("UnusedMethodReturnValue.{local}"), t, format!("No caller uses the result of `{}`", m.name));
            }
        }
    }
    if m.access == Access::Private || m.container.is_interface() || m.container.is_enum() {
        return;
    }
    // Constructors of abstract classes have a rule of their own.
    if m.kind == MemberKind::Constructor && m.container.is_abstract() {
        return;
    }
    let Some(modifier) = access_modifier(node) else { return };
    if m.is_overridable() {
        // Virtual members cannot be private.
        // An overriding property that forwards to this one is no use of its own.
        let forwarded = m.is_property() && u.outside == u.base_reads + u.base_writes;
        if u.outside == u.derived && !forwarded && m.access != Access::Protected && !m.container.is_sealed() && signature_exposable(m) {
            ctx.report(&format!("MemberCanBeProtected.{local}"), modifier, format!("`{}` is only used by its own and derived types", m.name));
        }
        return;
    }
    let narrowable =
        !matches!(m.kind, MemberKind::Operator | MemberKind::Conversion) && (m.kind != MemberKind::Constructor || ctx.usage.ty(m.container).mentions > 0);
    if u.outside == 0 && narrowable && !super::unity::is_filled_by_unity(ctx, m) {
        let edits = if used_elsewhere(ctx, m) { vec![] } else { narrow(node, modifier, "private") };
        ctx.report_fix(
            &format!("MemberCanBePrivate.{local}"),
            modifier,
            format!("`{}` is only used inside its own type", m.name.trim_start_matches('.')),
            Safety::Suggestion,
            edits,
        );
        return;
    }
    if m.is_property() && (u.outside_reads == 0 || u.outside_writes == 0) {
        // The property is needed outside, but one accessor may not be.
        let construction = m.flags.has(Flags::AUTO) && u.late_writes == 0;
        for a in node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)) {
            let getter = a.name().is_some_and(|n| n.is(Kind::KwGet));
            let (all, outside) = if getter { (u.reads, u.outside_reads) } else { (u.writes, u.outside_writes) };
            let modifier = a.modifiers().next();
            let wide = modifier.is_none_or(|x| x.text() != "private");
            if let Some(n) = a.name().filter(|_| !getter && all > 0 && outside == 0 && wide && !construction) {
                let edit = modifier.map_or_else(|| insert(n.start(), "private "), |x| replace(x, "private"));
                ctx.report_fix(
                    "MemberCanBePrivate.Global",
                    modifier.unwrap_or(n),
                    format!("The `{}` accessor is only used inside its own type", n.text()),
                    Safety::Suggestion,
                    if used_elsewhere(ctx, m) { vec![] } else { vec![edit] },
                );
                return;
            }
        }
    }
    if u.outside == u.derived
        && (m.kind != MemberKind::Constructor || u.derived > 0)
        && m.access != Access::Protected
        && !m.container.is_sealed()
        && signature_exposable(m)
    {
        let edits = if used_elsewhere(ctx, m) { vec![] } else { narrow(node, modifier, "protected") };
        ctx.report_fix(
            &format!("MemberCanBeProtected.{local}"),
            modifier,
            format!("`{}` is only used by derived types", m.name.trim_start_matches('.')),
            Safety::Suggestion,
            edits,
        );
    }
}

/// A setter that only ever runs while the object is being created.
fn init_only<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, local: &str) {
    let u = ctx.usage.member(m);
    let bound = ctx.usage.ty(m.container).bound;
    let blocked = m.is_static() || !ctx.project.info.lang_version.at_least(9);
    if blocked || u.late_writes != u.initializer_writes || u.initializer_writes == 0 && !(bound && u.writes == 0) || u.reads == 0 && !bound {
        return;
    }
    let setter = node.child(Field::Accessors).and_then(|l| l.find_all(Kind::AccessorDeclaration).find(|a| a.name().is_some_and(|n| n.is(Kind::KwSet))));
    if let Some(set) = setter.filter(|s| s.modifiers().all(|x| x.text() != "private")).and_then(Node::name) {
        // Older frameworks lack the type that marks `init`.
        let edits = if used_elsewhere(ctx, m) || !cslint_rules_base::edits::one_target(ctx) { vec![] } else { vec![replace(set, "init")] };
        ctx.report_fix(
            &format!("PropertyCanBeMadeInitOnly.{local}"),
            set,
            format!("`{}` is only set while creating the object", m.name),
            Safety::Suggestion,
            edits,
        );
    }
}

/// The name of a positional parameter means the property inside the record's own members.
fn read_inside<'a>(ctx: &Ctx<'a, '_>, record: Node<'a>, parameter: Node<'a>) -> bool {
    let Some(local) = parameter.parent().and_then(|p| ctx.model.declared(p)) else { return false };
    record.body().is_some_and(|b| ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && b.contains(n)))
}

fn positional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    // Generators and serializers read the properties on their own.
    if ctx.usage.ty(t).bound || ctx.usage.ty(t).by_value || t.attributes().iter().any(|a| !is_harmless(a)) {
        return;
    }
    let local = suffix(t, t.access);
    for p in node.params().filter(|p| !p.has(Kind::AttributeList)).filter_map(Node::name) {
        let property = t.members().named(p.text().trim_start_matches('@')).iter().copied().find(|m| m.is_property());
        if let Some(m) = property.filter(|m| {
            ctx.usage.member(m).reads == 0
                && !(ctx.usage.ty(t).rendered && in_markup(ctx, m.name))
                && !read_inside(ctx, node, p)
                && ctx.project.implemented(m).is_empty()
        }) {
            ctx.report(&format!("NotAccessedPositionalProperty.{local}"), p, format!("Nothing reads `{}`", m.name));
        }
    }
}

/// Another project in the solution uses the member, or code outside it might. Tests, generated code
/// and other consumers of a library's public API are not visible from here.
pub fn used_elsewhere<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    let u = ctx.foreign.member(m);
    let published = m.is_externally_visible() && !ctx.project.info.is_executable;
    published || u.reads + u.writes > 0 || ctx.foreign.may_mean(m.name) || ctx.usage.may_mean(m.name)
}

/// Changes a declaration's accessibility. Accessor<'a> modifiers must stay stricter than the property's,
/// so the ones that no longer are get removed.
fn narrow<'a>(node: Node<'a>, modifier: Node<'a>, to: &str) -> Vec<Edit> {
    // `internal const int A = 1, B = 2;` shares one modifier between fields with different uses.
    if node.parent().is_some_and(|d| d.is(Kind::VariableDeclaration) && d.find_all(Kind::VariableDeclarator).count() > 1) {
        return Vec::new();
    }
    let mut edits = vec![replace(modifier, to)];
    for a in node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)) {
        let stale = |m: &Node<'a>| to == "private" || m.text() != "private";
        for m in a.modifiers().filter(|m| matches!(m.text(), "private" | "protected" | "internal")).filter(stale) {
            edits.push(delete(m.start()..m.next_leaf().map_or(m.end(), Node::start)));
        }
    }
    edits
}

/// A type that can appear in the signature of a `protected` member of a public type.
fn exposable<'a>(ty: Ty<'a>) -> bool {
    match ty.kind {
        cslint_lint::semantic::ty::TyKind::Named(d, args) => d.is_externally_visible() && args.iter().all(|a| exposable(*a)),
        cslint_lint::semantic::ty::TyKind::Array(e, _) | cslint_lint::semantic::ty::TyKind::Pointer(e) => exposable(e),
        cslint_lint::semantic::ty::TyKind::Tuple(args, _) => args.iter().all(|a| exposable(*a)),
        _ => true,
    }
}

fn signature_exposable<'a>(m: MemberRef<'a>) -> bool {
    exposable(m.ty) && m.params.iter().all(|p| exposable(p.ty))
}

fn is_awaitable<'a>(m: MemberRef<'a>) -> bool {
    matches!(m.ty.special(), Special::Task | Special::ValueTask)
}

/// Reads and writes of the members that implement or override one.
fn used_below<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> (u32, u32) {
    let mut below = ctx.usage.implementations(m).to_vec();
    if m.is_abstract() || m.is_overridable() {
        below.extend(overriders(ctx, m));
    }
    below.into_iter().map(|x| ctx.usage.member(x)).fold((0, 0), |(r, w), u| (r + u.reads, w + u.writes))
}

/// Accessors of an interface property that nothing uses through the interface.
fn super_accessors<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, below_too: bool) {
    let u = ctx.usage.member(m);
    let (reads, writes) = used_below(ctx, m);
    for name in node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).filter_map(Node::name) {
        let (own, below) = if name.is(Kind::KwGet) { (u.reads, reads) } else { (u.writes, writes) };
        if own == 0 && below == 0 {
            ctx.report("UnusedMember.Global", name, format!("Nothing uses this accessor of `{}`", m.name));
        } else if own == 0 && below_too {
            let local = suffix(m.container, m.access);
            ctx.report(&format!("UnusedMemberInSuper.{local}"), name, format!("This accessor of `{}` is only used through implementations", m.name));
        }
    }
}

fn accessors_len<'a>(node: Node<'a>) -> usize {
    node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).count()
}

fn unused_accessor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, local: &str) -> bool {
    let mut found = false;
    let u = ctx.usage.member(m);
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    for a in accessors {
        let getter = a.name().is_some_and(|n| n.is(Kind::KwGet));
        let unused = if getter { u.reads == 0 } else { u.writes == 0 };
        let local = if a.has_modifier("private") { "Local" } else { local };
        // Constructors and initializers can assign a property without a setter.
        let construction = !getter && u.late_writes == 0 && (u.writes > 0 || node.child(Field::Value).is_some());
        if construction && m.flags.has(Flags::AUTO) && !m.flags.has(Flags::REQUIRED) {
            let start = a.prev_leaf().map_or(a.start(), Node::end);
            ctx.report_fix(
                &format!("AutoPropertyCanBeMadeGetOnly.{local}"),
                a,
                format!("Nothing sets `{}` after construction", m.name),
                Safety::Suggestion,
                if used_elsewhere(ctx, m) { vec![] } else { vec![delete(start..a.end())] },
            );
            continue;
        }
        if !unused {
            continue;
        }
        found = true;
        let id = if m.flags.has(Flags::AUTO) { format!("UnusedAutoPropertyAccessor.{local}") } else { format!("UnusedMember.{local}") };
        if let Some(n) = a.name() {
            let at = if m.flags.has(Flags::AUTO) { a } else { n };
            // A property needs its getter, and named attribute arguments and `required` need the setter.
            let needed = getter || m.flags.has(Flags::REQUIRED) || ctx.project.base_chain(m.container.self_ty()).any(|b| b.is_named("System", "Attribute", 0));
            let edits = if m.flags.has(Flags::AUTO) && !needed && !used_elsewhere(ctx, m) && accessors_len(node) > 1 {
                a.prev_leaf().map_or(vec![], |p| vec![delete(p.end()..a.end())])
            } else {
                vec![]
            };
            ctx.report_fix(&id, at, format!("The `{}` accessor of `{}` is never used", n.text(), m.name), Safety::Suggestion, edits);
        }
    }
    found
}

fn type_usage<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    never_inherited(ctx, node);
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    // Report partial types once.
    if t.decls.get().and_then(|d| d.first()) != Some(&node)
        || t.attributes().iter().any(|a| !is_harmless(a))
        || in_markup(ctx, t.name)
        || framework_driven(ctx, t)
        || super::unity::is_known_to_unity(ctx, t)
        // Whatever runs a marked function knows the class as well.
        || t.members().all.iter().any(|m| m.attributes().iter().any(|a| a.ty.def().is_some_and(|d| matches!(d.namespace, "UnityEditor" | "UnityEditor.Callbacks"))))
    {
        return;
    }
    let u = ctx.usage.ty(t);
    let local = suffix(t, t.access);
    // Top-level statements belong to a partial class with this name.
    let entry =
        ctx.project.info.is_executable && t.members().named("Main").iter().any(|m| m.is_static()) || t.name == "Program" && node.has_modifier("partial");
    let members_used = t.members().all.iter().any(|m| {
        let u = ctx.usage.member(m);
        u.outside > 0
    });
    if u.mentions == 0 && !members_used && !entry {
        ctx.report(&format!("UnusedType.{local}"), name, format!("`{}` is never used", t.name));
        return;
    }
    let instantiable = t.kind == TypeKind::Class && !t.is_static() && !t.is_abstract() && has_public_constructor(t);
    let f = ctx.foreign.ty(t);
    if u.created + f.created > 0 && u.derived + f.derived == 0 && !u.needs_unsealed && super::arrange::can_be_sealed(t) {
        let at = node.modifiers().find(|m| m.text() == "partial").or_else(|| name.prev_leaf()).unwrap_or(name).start();
        let edits = vec![Edit { range: at..at, text: "sealed ".into() }];
        ctx.report_fix(&format!("ClassCanBeSealed.{local}"), name, format!("Nothing derives from `{}`; seal it", t.name), Safety::Safe, edits);
    }
    if instantiable && u.created == 0 && u.derived == 0 && u.reflective == 0 && !u.bound {
        ctx.report(&format!("ClassNeverInstantiated.{local}"), name, format!("No instance of `{}` is ever created", t.name));
    }
}

/// What a native function carries, which says nothing about who calls it.
fn is_import<'a>(a: &Attr<'a>) -> bool {
    a.ty.def().is_some_and(|d| matches!(d.name, "LibraryImportAttribute" | "UnmanagedCallConvAttribute" | "SuppressGCTransitionAttribute"))
}

/// Attributes from the solution itself count as a use only when they say so.
fn is_plain_marker<'a>(a: &Attr<'a>) -> bool {
    a.ty.def().is_some_and(|d| d.is_source() && !d.attributes().iter().any(|x| x.ty.def().is_some_and(|x| x.name == "MeansImplicitUseAttribute")))
        && a.ty.def().is_some_and(|d| !matches!(d.name, "UsedImplicitlyAttribute" | "PublicAPIAttribute"))
}

/// Attributes that say nothing about reflection or code generation.
pub fn is_harmless<'a>(a: &Attr<'a>) -> bool {
    a.ty.def().is_some_and(|d| {
        matches!(
            d.namespace,
            "System"
                | "System.Diagnostics"
                | "System.Security"
                | "System.Runtime.InteropServices"
                | "System.Runtime.CompilerServices"
                | "System.Diagnostics.CodeAnalysis"
        ) && d.name != "SerializableAttribute"
            || super::unity::is_descriptive(d.namespace, d.name)
            || d.namespace == "JetBrains.Annotations" && !matches!(d.name, "UsedImplicitlyAttribute" | "MeansImplicitUseAttribute" | "PublicAPIAttribute")
            // An attribute that names the types it is made for.
            || d.is_source() && d.attributes().iter().any(|m| m.is("JetBrains.Annotations.BaseTypeRequiredAttribute"))
    })
}

fn has_public_constructor<'a>(t: TypeRef<'a>) -> bool {
    t.members().named(".ctor").iter().any(|c| c.access != Access::Private)
}

fn field_modifiers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = node.parent().and_then(Node::parent).filter(|f| f.is(Kind::FieldDeclaration)) else { return };
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let u = ctx.usage.member(m);
    // Constants cannot be passed by reference, not even read-only.
    let by_in = ctx.model.nodes().any(|(n, i)| {
        i.sym == Sym::Member(m)
            && n.is(Kind::Identifier)
            && cslint_lint::usage::access_expression(n).parent().is_some_and(|p| p.is(Kind::Argument) && p.has_modifier("in"))
    });
    if m.is_const() || m.flags.any(Flags::VOLATILE | Flags::FIXED | Flags::REF_RETURN) || u.by_ref || by_in || !m.attributes().is_empty() || u.reads == 0 {
        return;
    }
    let local = suffix(m.container, m.access);
    let value = node.child(Field::Value);
    let single = field.descendants().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1;
    let constant = value.and_then(|v| ctx.model.constant(v)).filter(|c| **c != Const::Null);
    let primitive = m.ty.is_numeric() || m.ty.is_bool() || m.ty.is_string() || m.ty.is_enum();
    if constant.is_some() && primitive && u.writes == 0 {
        // Constants cannot be reached through an instance or be written by another project.
        let folds = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && super::structure::may_fold(ctx, n));
        let fixable = single && !u.through_instance && !used_elsewhere(ctx, m) && !folds;
        let mut edits: Vec<_> = Vec::new();
        for modifier in field.modifiers().filter(|x| matches!(x.text(), "static" | "readonly")) {
            edits.push(delete(modifier.start()..modifier.next_leaf().map_or(modifier.end(), Node::start)));
        }
        let start = field.find(Kind::VariableDeclaration).map_or(field.start(), Node::start);
        edits.push(insert(start, "const "));
        ctx.report_fix(
            &format!("ConvertToConstant.{local}"),
            name,
            format!("`{}` never changes and can be a constant", m.name),
            Safety::Suggestion,
            if fixable { edits } else { vec![] },
        );
    }
    let mutable_struct = m.ty.def().is_some_and(|d| d.is_struct() && d.special == Special::None && !d.flags.has(Flags::READONLY));
    if m.flags.has(Flags::READONLY)
        || u.late_writes > 0
        || u.writes == 0 && value.is_none()
        || mutable_struct
        || m.ty.is_type_param()
        || m.container.attribute("SerializableAttribute").is_some()
    {
        return;
    }
    let start = field.find(Kind::VariableDeclaration).map_or(field.start(), Node::start);
    // `this = …` changes the fields of a struct, `readonly` or not; IDE0064 wants those writable.
    let replaced = m.container.is_struct()
        && ctx.model.nodes().any(|(n, _)| {
            let assigns = n.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(n));
            n.is(Kind::This) && assigns && ctx.model.enclosing_type(n) == Some(m.container) && n.ancestor(Kind::ConstructorDeclaration).is_none()
        });
    let edits = if single && !replaced && !used_elsewhere(ctx, m) { vec![insert(start, "readonly ")] } else { vec![] };
    let message = format!("`{}` is only assigned during construction", m.name);
    if m.access == Access::Private {
        ctx.report_fix("IDE0044", name, message.clone(), Safety::Safe, edits.clone());
    }
    ctx.report_fix(&format!("FieldCanBeMadeReadOnly.{local}"), name, message, Safety::Safe, edits);
}

fn primary_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.child(Field::Parameters) else { return };
    let Some(t) = ctx.model.type_at(node) else { return };
    // Another partial declaration may be the one that uses the parameter.
    if t.decls.get().is_some_and(|d| d.len() > 1) {
        return;
    }
    let params: Vec<Node<'a>> = list.find_all(Kind::Parameter).collect();
    for (index, p) in params.iter().enumerate() {
        let (Some(name), Some(local)) = (p.name(), ctx.model.declared(*p)) else { continue };
        let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n != name);
        if !used {
            let message = format!("Primary constructor parameter '{}' is never accessed", name.text());
            let edits =
                (|| {
                    if !std::ptr::eq(list.file(), ctx.file) {
                        return None;
                    }
                    let derived = ctx
                        .model
                        .declared_types()
                        .any(|(n, other)| n != node && other.self_ty() != t.self_ty() && ctx.project.base_chain(other.self_ty()).any(|b| b.def() == Some(t)));
                    if derived {
                        return None;
                    }
                    let param_edit = if params.len() == 1 {
                        delete(p.range())
                    } else if let Some(next) = params.get(index + 1) {
                        delete(p.start()..next.start())
                    } else {
                        delete(params[index - 1].end()..p.end())
                    };
                    let mut edits = vec![param_edit];
                    for (n, _) in ctx.model.nodes().filter(|(n, _)| {
                        n.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]) && ctx.model.ty(*n).def() == Some(t)
                    }) {
                        if !std::ptr::eq(n.file(), ctx.file) {
                            return None;
                        }
                        let raw: Vec<Node<'a>> = n.args().collect();
                        if raw.len() != params.len() || raw.iter().any(|a| a.name().is_some()) {
                            return None;
                        }
                        let edit = if raw.len() == 1 {
                            delete(raw[0].range())
                        } else if let Some(next) = raw.get(index + 1) {
                            delete(raw[index].start()..next.start())
                        } else {
                            delete(raw[index - 1].end()..raw[index].end())
                        };
                        edits.push(edit);
                    }
                    Some(edits)
                })()
                .unwrap_or_default();
            ctx.report_fix("NotAccessedPrimaryConstructorParameterCompiler", name, message, Safety::Suggestion, edits);
        }
    }
}

fn never_inherited<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || !t.is_class() || t.is_abstract() || t.is_sealed() || t.is_record() {
        return;
    }
    let declares = t.members().all.iter().any(|m| m.flags.has(Flags::VIRTUAL) && !m.is_override());
    // A class nothing mentions is reported as unused instead.
    let u = ctx.usage.ty(t);
    if declares && u.mentions > 0 && u.derived + ctx.foreign.ty(t).derived == 0 {
        let id = format!("ClassWithVirtualMembersNeverInherited.{}", suffix(t, t.access));
        ctx.report(&id, name, format!("`{}` has virtual members but no derived types", t.name));
    }
}

/// Internal and private fields are the compiler's business: `CS0649`.
fn unassigned_readonly<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_field() && !m.is_const()), node.name()) else { return };
    let visible = !matches!(m.access, Access::Private | Access::Internal);
    if m.flags.has(Flags::READONLY) && visible && node.child(Field::Value).is_none() && ctx.usage.member(m).writes == 0 && !ctx.usage.member(m).by_ref {
        let edits = if !m.flags.has(Flags::FIXED) && cslint_rules_base::edits::can_initialize(m) {
            vec![cslint_lint::insert(node.end(), " = default")]
        } else {
            vec![]
        };
        let message = format!("Nothing assigns `{}`; it always has its default value", m.name);
        ctx.report_fix("UnassignedReadonlyField", name, message, Safety::Safe, edits);
    }
}
