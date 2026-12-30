//! ReSharper's CQRS validation rules.
use cslint_lint::semantic::bind::{Model, bind};
use cslint_lint::semantic::symbol::{Attr, MemberRef, TypeRef};
use cslint_lint::semantic::world::Project;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Safety};
use cslint_rules_base::edits::without_attribute;
use rustc_hash::FxHashMap;
use std::sync::{Arc, Mutex, OnceLock};

const MEMBERS: &[Kind] = &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::ConstructorDeclaration];
const CALLS: &[Kind] = &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["ConflictCqrsAttribute", "CqrsDebug", "CqrsNamingRecommendation", "MultipleCqrsEntity", "RedundantCqrsAttribute"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::RecordDeclaration,
            Kind::MethodDeclaration,
            Kind::PropertyDeclaration,
            Kind::ConstructorDeclaration,
        ],
        run: declarations,
    },
    Check {
        ids: &["BothContextCallDeclaration.Global", "CommandInvasionDeclaration.Global", "QueryInvasionDeclaration.Global"],
        kinds: MEMBERS,
        run: declaration_calls,
    },
    Check { ids: &["BothContextCallUsage.Global", "CommandInvasionUsage.Global", "QueryInvasionUsage.Global"], kinds: CALLS, run: call_usages },
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum CqrsKind {
    Command,
    Query,
    CommandHandler,
    QueryHandler,
}

impl CqrsKind {
    fn context(self) -> Context {
        match self {
            CqrsKind::Command | CqrsKind::CommandHandler => Context::Command,
            CqrsKind::Query | CqrsKind::QueryHandler => Context::Query,
        }
    }
    fn suffix(self) -> &'static str {
        match self {
            CqrsKind::Command => "Command",
            CqrsKind::Query => "Query",
            CqrsKind::CommandHandler => "CommandHandler",
            CqrsKind::QueryHandler => "QueryHandler",
        }
    }
    fn label(self) -> &'static str {
        self.suffix()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Context {
    Command,
    Query,
}

impl Context {
    fn bit(self) -> u8 {
        match self {
            Context::Command => 1,
            Context::Query => 2,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Context::Command => "Command",
            Context::Query => "Query",
        }
    }
}

fn cqrs_namespace(name: &str) -> bool {
    name == "JetBrains.Annotations" || name.starts_with("Cqrs")
}

fn attr_kind<'a>(a: &Attr<'a>) -> Option<CqrsKind> {
    let d = a.ty.def()?;
    if !cqrs_namespace(d.namespace) {
        return None;
    }
    let name = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    match name {
        "CqrsCommand" | "Command" => Some(CqrsKind::Command),
        "CqrsQuery" | "Query" => Some(CqrsKind::Query),
        "CqrsCommandHandler" | "CommandHandler" => Some(CqrsKind::CommandHandler),
        "CqrsQueryHandler" | "QueryHandler" => Some(CqrsKind::QueryHandler),
        _ => None,
    }
}

fn attr_excluded<'a>(a: &Attr<'a>) -> bool {
    let Some(d) = a.ty.def() else { return false };
    if !cqrs_namespace(d.namespace) {
        return false;
    }
    matches!(d.name.strip_suffix("Attribute").unwrap_or(d.name), "CqrsExcludeFromAnalysis" | "NoCqrs")
}

fn name_kind(name: &str) -> Option<CqrsKind> {
    if name.ends_with("CommandHandler") {
        Some(CqrsKind::CommandHandler)
    } else if name.ends_with("QueryHandler") {
        Some(CqrsKind::QueryHandler)
    } else if name.ends_with("Command") {
        Some(CqrsKind::Command)
    } else if name.ends_with("Query") {
        Some(CqrsKind::Query)
    } else {
        None
    }
}

fn push_unique(out: &mut Vec<CqrsKind>, kind: CqrsKind) {
    if !out.contains(&kind) {
        out.push(kind);
    }
}

struct Entity<'a> {
    excluded: bool,
    attrs: Vec<(&'a Attr<'a>, CqrsKind)>,
    attr_conflict: bool,
    name_kind: Option<CqrsKind>,
    iface_kinds: Vec<CqrsKind>,
    kind: Option<CqrsKind>,
    mismatch: bool,
    has_signal: bool,
}

fn resolve<'a>(mut e: Entity<'a>) -> Entity<'a> {
    let mut kinds: Vec<CqrsKind> = Vec::new();
    for (_, k) in &e.attrs {
        push_unique(&mut kinds, *k);
    }
    e.attr_conflict = kinds.len() > 1;
    if e.attr_conflict {
        e.kind = None;
        e.mismatch = false;
    } else if let Some(k) = kinds.first().copied() {
        e.kind = Some(k);
        e.mismatch = e.name_kind.is_some_and(|n| n != k) || e.iface_kinds.iter().any(|i| *i != k);
    } else if let Some(n) = e.name_kind {
        e.kind = Some(n);
        e.mismatch = e.iface_kinds.iter().any(|i| *i != n);
    } else if e.iface_kinds.len() == 1 {
        e.kind = Some(e.iface_kinds[0]);
    } else if e.iface_kinds.len() > 1 {
        e.kind = None;
        e.mismatch = true;
    }
    e.has_signal = !e.attrs.is_empty() || e.name_kind.is_some() || !e.iface_kinds.is_empty();
    e
}

fn classify_type<'a>(project: &Project<'a>, t: TypeRef<'a>) -> Entity<'a> {
    let attrs = t.attributes();
    let excluded = attrs.iter().any(attr_excluded);
    let cqrs_attrs: Vec<(&'a Attr<'a>, CqrsKind)> = attrs.iter().filter_map(|a| attr_kind(a).map(|k| (a, k))).collect();
    let mut iface_kinds = Vec::new();
    for i in project.all_interfaces(t.self_ty()) {
        let Some(d) = i.def() else { continue };
        if d == t || d.attributes().iter().any(attr_excluded) {
            continue;
        }
        if let Some(k) = name_kind(d.name) {
            push_unique(&mut iface_kinds, k);
        }
        for a in d.attributes() {
            if let Some(k) = attr_kind(a) {
                push_unique(&mut iface_kinds, k);
            }
        }
    }
    resolve(Entity {
        excluded,
        attrs: cqrs_attrs,
        attr_conflict: false,
        name_kind: name_kind(t.name),
        iface_kinds,
        kind: None,
        mismatch: false,
        has_signal: false,
    })
}

fn type_excluded<'a>(project: &Project<'a>, t: TypeRef<'a>) -> bool {
    t.attributes().iter().any(attr_excluded) || classify_type(project, t).excluded
}

fn classify_member_own<'a>(project: &Project<'a>, m: MemberRef<'a>) -> Entity<'a> {
    let attrs = m.attributes();
    let excluded = attrs.iter().any(attr_excluded);
    let cqrs_attrs: Vec<(&'a Attr<'a>, CqrsKind)> = attrs.iter().filter_map(|a| attr_kind(a).map(|k| (a, k))).collect();
    let mut iface_kinds = Vec::new();
    for found in project.implemented(m) {
        if let Some(d) = found.owner.def() {
            if d.attributes().iter().any(attr_excluded) {
                continue;
            }
            if let Some(k) = name_kind(d.name) {
                push_unique(&mut iface_kinds, k);
            }
            for a in d.attributes() {
                if let Some(k) = attr_kind(a) {
                    push_unique(&mut iface_kinds, k);
                }
            }
        }
    }
    if let Some(found) = project.overridden(m) {
        if let Some(d) = found.owner.def() {
            if !d.attributes().iter().any(attr_excluded) {
                if let Some(k) = name_kind(d.name) {
                    push_unique(&mut iface_kinds, k);
                }
                for a in d.attributes() {
                    if let Some(k) = attr_kind(a) {
                        push_unique(&mut iface_kinds, k);
                    }
                }
            }
        }
    }
    resolve(Entity {
        excluded,
        attrs: cqrs_attrs,
        attr_conflict: false,
        name_kind: name_kind(m.name),
        iface_kinds,
        kind: None,
        mismatch: false,
        has_signal: false,
    })
}

fn member_excluded<'a>(project: &Project<'a>, m: MemberRef<'a>) -> bool {
    m.attributes().iter().any(attr_excluded) || type_excluded(project, m.container)
}

/// The CQRS entity a member belongs to, including its containing type.
fn member_kind<'a>(project: &Project<'a>, m: MemberRef<'a>) -> Option<CqrsKind> {
    if member_excluded(project, m) {
        return None;
    }
    let own = classify_member_own(project, m);
    if own.attr_conflict {
        return None;
    }
    if let Some(k) = own.kind {
        return Some(k);
    }
    if own.has_signal {
        return None;
    }
    let container = classify_type(project, m.container);
    if container.excluded || container.mismatch { None } else { container.kind }
}

/// Context of code written inside a member.
fn member_context<'a>(project: &Project<'a>, m: MemberRef<'a>) -> Option<Context> {
    if member_excluded(project, m) {
        return None;
    }
    let attrs: Vec<CqrsKind> = m.attributes().iter().filter_map(attr_kind).collect();
    if attrs.len() > 1 {
        return None;
    }
    if let Some(k) = attrs.first().copied() {
        return Some(k.context());
    }
    if let Some(k) = name_kind(m.name) {
        return Some(k.context());
    }
    let container = classify_type(project, m.container);
    if container.excluded || container.mismatch || container.attr_conflict { None } else { container.kind.map(CqrsKind::context) }
}

fn type_context<'a>(project: &Project<'a>, t: TypeRef<'a>) -> Option<Context> {
    let e = classify_type(project, t);
    if e.excluded || e.mismatch || e.attr_conflict { None } else { e.kind.map(CqrsKind::context) }
}

fn node_context<'a>(project: &Project<'a>, model: &Model<'a>, node: Node<'a>) -> Option<Context> {
    if let Some(m) = model.enclosing_member(node).or_else(|| node.ancestors().find_map(|a| model.member_at(a))) {
        return member_context(project, m);
    }
    model.enclosing_type(node).and_then(|t| type_context(project, t))
}

fn is_shared_member<'a>(project: &Project<'a>, m: MemberRef<'a>) -> bool {
    if !m.container.is_source() || member_excluded(project, m) {
        return false;
    }
    let own = classify_member_own(project, m);
    if own.excluded || own.attr_conflict || own.mismatch || own.has_signal {
        return false;
    }
    let container = classify_type(project, m.container);
    !container.excluded && !container.attr_conflict && !container.mismatch && !container.has_signal && container.kind.is_none()
}

fn callee_member<'a>(model: &Model<'a>, node: Node<'a>) -> Option<MemberRef<'a>> {
    match node.kind() {
        Kind::InvocationExpression => model.call(node),
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => model.call(node).or_else(|| {
            let ty = model.ty(node).strip_nullable();
            ty.def().and_then(|d| d.members().named(".ctor").first().copied())
        }),
        _ => None,
    }
}

fn creation_ty<'a>(model: &Model<'a>, node: Node<'a>) -> cslint_lint::semantic::ty::Ty<'a> {
    let ty = model.ty(node).strip_nullable();
    if ty.is_error() { model.converted(node).strip_nullable() } else { ty }
}

struct CallMap {
    bits: FxHashMap<usize, u8>,
}

type CacheKey = (u64, usize);
static CALL_MAPS: OnceLock<Mutex<FxHashMap<CacheKey, Arc<CallMap>>>> = OnceLock::new();
static HAS_CQRS: OnceLock<Mutex<FxHashMap<CacheKey, bool>>> = OnceLock::new();

fn project_key<'a>(project: &Project<'a>) -> usize {
    std::ptr::from_ref(project).addr()
}

fn member_key(m: MemberRef<'_>) -> usize {
    std::ptr::from_ref(m).addr()
}

fn has_cqrs<'a>(ctx: &Ctx<'a, '_>) -> bool {
    let key = (ctx.run, project_key(ctx.project));
    let cache = HAS_CQRS.get_or_init(|| Mutex::new(FxHashMap::default()));
    if let Some(v) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return *v;
    }
    let found = ctx.project.types.get().is_some_and(|types| {
        types.iter().any(|t| {
            name_kind(t.name).is_some()
                || t.attributes().iter().any(|a| attr_kind(a).is_some())
                || t.members().all.iter().any(|m| name_kind(m.name).is_some() || m.attributes().iter().any(|a| attr_kind(a).is_some()))
                || t.interfaces().iter().any(|i| i.def().is_some_and(|d| name_kind(d.name).is_some() || d.attributes().iter().any(|a| attr_kind(a).is_some())))
        })
    });
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(run, _), _| *run == ctx.run);
    cache.insert(key, found);
    found
}

fn build_call_map<'a>(project: &'a Project<'a>) -> CallMap {
    let mut bits: FxHashMap<usize, u8> = FxHashMap::default();
    for file in &project.files {
        let model = bind(project, file);
        for node in file.root().walk() {
            if !node.is_any(CALLS) {
                continue;
            }
            let Some(context) = node_context(project, &model, node) else { continue };
            let Some(m) = callee_member(&model, node) else { continue };
            if !m.container.is_source() {
                continue;
            }
            *bits.entry(member_key(m)).or_default() |= context.bit();
        }
    }
    CallMap { bits }
}

fn call_map(ctx: &Ctx<'_, '_>) -> Arc<CallMap> {
    let key = (ctx.run, project_key(ctx.project));
    let cache = CALL_MAPS.get_or_init(|| Mutex::new(FxHashMap::default()));
    if let Some(map) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return Arc::clone(map);
    }
    let map = Arc::new(build_call_map(ctx.project));
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(run, _), _| *run == ctx.run);
    cache.insert(key, Arc::clone(&map));
    map
}

fn attr_in_node<'a>(a: &Attr<'a>, node: Node<'a>) -> bool {
    a.decl.is_some_and(|d| std::ptr::eq(d.file(), node.file()) && d.start() >= node.start() && d.end() <= node.end())
}

fn declarations<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let is_type = node.kind().is_type_declaration();
    let entity = if is_type {
        let Some(t) = ctx.model.type_at(node) else { return };
        classify_type(ctx.project, t)
    } else {
        let Some(m) = ctx.model.member_at(node) else { return };
        if type_excluded(ctx.project, m.container) {
            return;
        }
        let own = classify_member_own(ctx.project, m);
        if own.attrs.is_empty() && own.name_kind.is_none() {
            return;
        }
        own
    };
    if entity.excluded {
        return;
    }
    let source_attrs: Vec<(&'a Attr<'a>, CqrsKind)> = entity.attrs.iter().copied().filter(|(a, _)| attr_in_node(a, node)).collect();
    let name_node = node.name().unwrap_or(node);

    if entity.attr_conflict && !source_attrs.is_empty() {
        let first = source_attrs[0].1;
        for (a, k) in &source_attrs[1..] {
            if *k != first {
                if let Some(decl) = a.decl {
                    let at = decl.name().unwrap_or(decl);
                    ctx.report_fix("ConflictCqrsAttribute", at, "Conflicting CQRS attribute", Safety::Suggestion, vec![without_attribute(decl)]);
                }
            }
        }
    }

    if !entity.attr_conflict && !entity.mismatch {
        if let Some(nk) = entity.name_kind {
            for (a, k) in &source_attrs {
                if *k == nk {
                    if let Some(decl) = a.decl {
                        let at = decl.name().unwrap_or(decl);
                        let message = format!("CQRS attribute is redundant; the name already identifies it as a {}", k.label());
                        ctx.report_fix("RedundantCqrsAttribute", at, message, Safety::Safe, vec![without_attribute(decl)]);
                    }
                }
            }
        }
        if let Some(k) = entity.kind {
            if entity.name_kind.is_none() && (is_type || !entity.attrs.is_empty()) {
                let message = format!("Name does not conform to the CQRS naming convention; expected suffix `{}`", k.suffix());
                ctx.report("CqrsNamingRecommendation", name_node, message);
            }
        }
    }

    if !entity.attr_conflict && entity.mismatch {
        ctx.report("MultipleCqrsEntity", name_node, "Unable to identify CQRS entity: its name, interfaces and attributes disagree");
    }
    if is_type && ctx.model.type_at(node).is_some_and(|t| t.namespace.to_ascii_lowercase().contains("cqrs")) {
        if let Some(k) = entity.kind {
            ctx.report("CqrsDebug", name_node, format!("CQRS entity: {}", k.label()));
        }
    }
}

fn declaration_calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !has_cqrs(ctx) {
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if member_excluded(ctx.project, m) {
        return;
    }
    let name_node = node.name().unwrap_or(node);
    let member_name = if m.kind == cslint_lint::semantic::symbol::MemberKind::Constructor { ".ctor" } else { m.name };
    let kind = member_kind(ctx.project, m);
    if let Some(k) = kind {
        let map = call_map(ctx);
        let mut bits = map.bits.get(&member_key(m)).copied().unwrap_or(0);
        for found in ctx.project.implemented(m) {
            bits |= map.bits.get(&member_key(found.member)).copied().unwrap_or(0);
        }
        if let Some(found) = ctx.project.overridden(m) {
            bits |= map.bits.get(&member_key(found.member)).copied().unwrap_or(0);
        }
        let context = k.context();
        if context == Context::Query && bits & Context::Command.bit() != 0 && ctx.enabled("QueryInvasionDeclaration.Global") {
            let message = format!("CQRS context intersection. `{member_name}` is called from the Command context but belongs to the Query context.");
            ctx.report("QueryInvasionDeclaration.Global", name_node, message);
        }
        if context == Context::Command && bits & Context::Query.bit() != 0 && ctx.enabled("CommandInvasionDeclaration.Global") {
            let message = format!("CQRS context intersection. `{member_name}` is called from the Query context but belongs to the Command context.");
            ctx.report("CommandInvasionDeclaration.Global", name_node, message);
        }
    } else if matches!(node.kind(), Kind::MethodDeclaration | Kind::ConstructorDeclaration)
        && is_shared_member(ctx.project, m)
        && ctx.enabled("BothContextCallDeclaration.Global")
    {
        let bits = call_map(ctx).bits.get(&member_key(m)).copied().unwrap_or(0);
        if bits == 3 {
            let message = format!("`{member_name}` is called from both CQRS contexts");
            ctx.report("BothContextCallDeclaration.Global", name_node, message);
        }
    }
}

fn report_invasion_usage<'a>(ctx: &mut Ctx<'a, '_>, at: Node<'a>, caller: Context, callee: CqrsKind, name: &str) {
    let callee_context = callee.context();
    if caller == callee_context {
        return;
    }
    let rule = match (caller, callee_context) {
        (Context::Command, Context::Query) => "QueryInvasionUsage.Global",
        (Context::Query, Context::Command) => "CommandInvasionUsage.Global",
        _ => return,
    };
    if !ctx.enabled(rule) {
        return;
    }
    let message =
        format!("CQRS context intersection. `{name}` is called from the {} context but belongs to the {} context.", caller.name(), callee_context.name());
    ctx.report(rule, at, message);
}

fn call_usages<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !has_cqrs(ctx) {
        return;
    }
    let Some(caller) = node_context(ctx.project, ctx.model, node) else { return };
    match node.kind() {
        Kind::InvocationExpression => {
            let Some(m) = ctx.model.call(node) else { return };
            if !m.container.is_source() || member_excluded(ctx.project, m) {
                return;
            }
            if let Some(k) = member_kind(ctx.project, m) {
                report_invasion_usage(ctx, node, caller, k, m.name);
            } else if is_shared_member(ctx.project, m) && ctx.enabled("BothContextCallUsage.Global") {
                let bits = call_map(ctx).bits.get(&member_key(m)).copied().unwrap_or(0);
                if bits == 3 {
                    let message = format!("`{}` is called from both CQRS contexts", m.name);
                    ctx.report("BothContextCallUsage.Global", node, message);
                }
            }
        }
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => {
            let ty = creation_ty(ctx.model, node);
            let Some(d) = ty.def() else { return };
            if !d.is_source() || type_excluded(ctx.project, d) {
                return;
            }
            let e = classify_type(ctx.project, d);
            if let Some(k) = e.kind {
                report_invasion_usage(ctx, node, caller, k, ".ctor");
            } else if !e.has_signal && !e.mismatch && !e.attr_conflict && !e.excluded && ctx.enabled("BothContextCallUsage.Global") {
                let Some(m) = callee_member(ctx.model, node) else { return };
                if !m.container.is_source() {
                    return;
                }
                let bits = call_map(ctx).bits.get(&member_key(m)).copied().unwrap_or(0);
                if bits == 3 {
                    ctx.report("BothContextCallUsage.Global", node, "`.ctor` is called from both CQRS contexts");
                }
            }
        }
        _ => {}
    }
}
