//! What Unity does with a project: functions it calls by name, code that runs every frame, code that Burst compiles.
use super::usage::{Access, access_expression, access_of};
use crate::semantic::bind::{Model, Sym};
use crate::semantic::symbol::{Attr, Const, Flags, MemberRef, TypeRef};
use crate::semantic::ty::{Ty, TyKind};
use crate::semantic::world::Project;
use crate::syntax::{Kind, Node};
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::LazyLock;

/// A function Unity calls by its name.
pub struct Message {
    pub owner: &'static str,
    pub name: &'static str,
    pub is_static: bool,
    pub coroutine: bool,
    pub result: &'static str,
    /// Type names, and whether the parameter may be left out.
    pub params: Vec<(&'static str, bool)>,
}

pub static MESSAGES: LazyLock<Vec<Message>> = LazyLock::new(|| {
    let table = include_str!("../../../catalog/unity_messages.txt");
    let parse = |line: &'static str| {
        let mut parts = line.split('|');
        let mut next = || parts.next().unwrap_or("");
        let (owner, name, marks, result, params) = (next(), next(), next(), next(), next());
        let params = params.split(',').filter(|p| !p.is_empty()).map(|p| (p.trim_start_matches('?'), p.starts_with('?'))).collect();
        Message { owner, name, is_static: marks.contains('s'), coroutine: marks.contains('c'), result, params }
    };
    table.lines().filter(|l| !l.starts_with('#')).map(parse).collect()
});

/// Whether the project uses Unity at all.
pub fn is_unity<'a>(project: &Project<'a>) -> bool {
    project.find_type("UnityEngine", "Object", 0).is_some()
}

pub fn derives<'a>(project: &Project<'a>, t: TypeRef<'a>, namespace: &str, name: &str) -> bool {
    project.base_chain(t.self_ty()).any(|b| b.is_named(namespace, name, 0))
}

pub fn is_object<'a>(project: &Project<'a>, ty: Ty<'a>) -> bool {
    project.base_chain(ty).any(|b| b.is_named("UnityEngine", "Object", 0))
}

/// The messages with this name that Unity would send to the type.
pub fn messages<'a>(project: &Project<'a>, t: TypeRef<'a>, name: &str) -> Vec<&'static Message> {
    let mut named = MESSAGES.iter().filter(|m| m.name == name).peekable();
    if named.peek().is_none() {
        return Vec::new();
    }
    let bases: Vec<String> = project.base_chain(t.self_ty()).filter_map(Ty::def).map(|d| d.full_name()).collect();
    named.filter(|m| bases.iter().any(|b| b == m.owner)).collect()
}

/// `System.Int32[]` against a type.
pub fn is_type<'a>(ty: Ty<'a>, name: &str) -> bool {
    let name = name.trim_end_matches('&');
    match (name.strip_suffix("[]"), ty.element()) {
        (Some(inner), Some(e)) => is_type(e, inner),
        (None, None) => ty.def().is_some_and(|d| d.full_name() == name) || name == "System.Void" && ty.is_void(),
        _ => false,
    }
}

pub fn fits<'a>(message: &Message, m: MemberRef<'a>) -> bool {
    let required = message.params.iter().filter(|p| !p.1).count();
    let count = m.params.len();
    let result = is_type(m.ty, message.result) || message.coroutine && m.ty.is_named("System.Collections", "IEnumerator", 0);
    (count == message.params.len() || count == required)
        && m.params.iter().zip(&message.params).all(|(p, q)| is_type(p.ty, q.0))
        && result
        && m.is_static() == message.is_static
        && m.type_params.is_empty()
}

/// Generic types, interfaces and delegates of the library do not survive serialization; lists do.
fn can_serialize<'a>(ty: Ty<'a>) -> bool {
    if let TyKind::Array(e, rank) = ty.kind {
        return rank == 1 && e.element().is_none() && can_serialize(e);
    }
    let Some(d) = ty.def() else { return true };
    if ty.is_named("System.Collections.Generic", "List", 1) {
        return ty.args().iter().all(|a| can_serialize(*a));
    }
    !(d.is_interface() || d.is_delegate() || !d.is_source() && d.arity > 0 && d.namespace.starts_with("System"))
}

/// Whether Unity keeps the value of the field, which includes setting it.
pub fn is_serialized<'a>(m: MemberRef<'a>) -> bool {
    let marked = |n: &str| m.attributes().iter().any(|a| a.is(n));
    m.is_field()
        && (can_serialize(m.ty) || marked("UnityEngine.SerializeReference"))
        && !m.is_static()
        && !m.is_const()
        && !m.flags.has(Flags::READONLY)
        && !marked("NonSerializedAttribute")
        && (m.access == crate::semantic::symbol::Access::Public || marked("UnityEngine.SerializeField") || marked("UnityEngine.SerializeReference"))
}

/// The function a node belongs to; lambdas are part of the function around them.
pub fn function<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.ancestors().find(|a| {
        a.is_any(&[
            Kind::MethodDeclaration,
            Kind::AccessorDeclaration,
            Kind::LocalFunctionStatement,
            Kind::ConstructorDeclaration,
            Kind::DestructorDeclaration,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
        ])
    })
}

#[derive(Default)]
pub struct Index<'a> {
    /// Runs every frame, or many times while a coroutine is active.
    pub frequent: FxHashSet<Node<'a>>,
    /// Does something slow, directly or in a function it calls.
    pub slow: FxHashSet<Node<'a>>,
    pub burst: FxHashSet<Node<'a>>,
    /// Functions called through their name in a string.
    pub started: FxHashSet<MemberRef<'a>>,
}

const COMPONENT: &[&str] = &[
    "GetComponent",
    "GetComponents",
    "GetComponentInChildren",
    "GetComponentsInChildren",
    "GetComponentInParent",
    "GetComponentsInParent",
    "SendMessage",
    "SendMessageUpwards",
    "BroadcastMessage",
];

/// Library functions that are too slow for every frame.
pub fn is_slow<'a>(m: MemberRef<'a>) -> bool {
    match (m.container.namespace, m.container.name) {
        ("UnityEngine", "Component") => COMPONENT.contains(&m.name),
        ("UnityEngine", "GameObject") => COMPONENT.contains(&m.name) || m.name == "AddComponent" || m.name.starts_with("Find"),
        ("UnityEngine", "Transform") => m.name == "Find",
        ("UnityEngine", "Resources") => m.name.starts_with("FindObjects"),
        ("UnityEngine", "Object") => m.name.starts_with("Find"),
        ("UnityEngine", "MonoBehaviour") => matches!(m.name, "Invoke" | "InvokeRepeating" | "CancelInvoke" | "IsInvoking"),
        ("UnityEngine", "Debug") => m.name.starts_with("Log"),
        ("UnityEditor", "PropertyDrawer") => m.name == "OnGUI",
        _ => false,
    }
}

pub fn is_main_camera<'a>(m: MemberRef<'a>) -> bool {
    m.is_property() && m.is("UnityEngine", "Camera", "main")
}

/// A type Burst cannot handle. Strings and arrays have rules of their own.
pub fn is_managed<'a>(ty: Ty<'a>) -> bool {
    ty.is_reference_type() && !ty.is_string() && ty.element().is_none() && !ty.is_type_param() && ty.is_known() && !ty.has_error()
}

pub fn is_discarded<'a>(m: MemberRef<'a>) -> bool {
    m.attribute("Unity.Burst.BurstDiscardAttribute").is_some()
}

pub fn has_managed_signature<'a>(m: MemberRef<'a>) -> bool {
    m.container.is_source() && m.is_method() && (is_managed(m.ty) || m.params.iter().any(|p| is_managed(p.ty)))
}

fn is_burst<'a>(attributes: &[Attr<'a>]) -> bool {
    attributes.iter().any(|a| a.is("Unity.Burst.BurstCompileAttribute"))
}

/// Whether the first argument may name a function of the object.
pub fn takes_name<'a>(m: MemberRef<'a>) -> bool {
    matches!(m.name, "StartCoroutine" | "StopCoroutine" | "Invoke" | "InvokeRepeating" | "CancelInvoke" | "IsInvoking")
        && m.container.is_named("UnityEngine", "MonoBehaviour")
}

/// Whether `StartCoroutine` or `Invoke` can run the function.
pub fn can_start<'a>(caller: MemberRef<'a>, m: MemberRef<'a>) -> bool {
    if caller.name.ends_with("Coroutine") { m.ty.is_named("System.Collections", "IEnumerator", 0) } else { m.ty.is_void() && m.params.is_empty() }
}

/// The coroutine or function a string argument names.
fn by_name<'a>(model: &Model<'a>, call: Node<'a>, m: MemberRef<'a>) -> Option<MemberRef<'a>> {
    let first = call.args().next().and_then(Node::expr).filter(|_| takes_name(m))?;
    let name = model.constant(first).and_then(Const::as_str)?;
    model.enclosing_type(call)?.members().named(name).iter().copied().find(|m| m.is_method())
}

fn starts_frequent<'a>(project: &Project<'a>, m: MemberRef<'a>) -> bool {
    let of = |namespace: &str, name: &str| derives(project, m.container, namespace, name);
    match m.name {
        "Update" | "LateUpdate" | "FixedUpdate" => of("UnityEngine", "MonoBehaviour"),
        "OnGUI" => of("UnityEngine", "MonoBehaviour") || of("UnityEditor", "EditorWindow") || of("UnityEditor", "PropertyDrawer"),
        "OnInspectorGUI" => of("UnityEditor", "Editor"),
        _ => false,
    }
}

fn starts_burst<'a>(project: &Project<'a>, m: MemberRef<'a>) -> bool {
    if !is_burst(m.container.attributes()) {
        return false;
    }
    if m.is_static() {
        return is_burst(m.attributes());
    }
    // A job is run by the producer its interface names.
    let jobs = project
        .all_interfaces(m.container.self_ty())
        .into_iter()
        .filter_map(Ty::def)
        .filter(|d| d.attributes().iter().any(|a| a.is("JobProducerTypeAttribute")));
    m.container.is_struct() && jobs.flat_map(|j| j.members().named(m.name)).next().is_some()
}

impl<'a> Index<'a> {
    pub fn collect<'m>(models: impl Iterator<Item = &'m Model<'a>>) -> Index<'a>
    where
        'a: 'm,
    {
        let mut index = Index::default();
        let mut edges: FxHashMap<Node<'a>, Vec<Node<'a>>> = FxHashMap::default();
        let mut calls: FxHashMap<Node<'a>, Vec<MemberRef<'a>>> = FxHashMap::default();
        let mut overriders: FxHashMap<MemberRef<'a>, Vec<MemberRef<'a>>> = FxHashMap::default();
        for model in models {
            for (_, t) in model.declared_types() {
                for m in t.members().all.iter().filter(|m| m.decl.is_some_and(|d| d.is(Kind::MethodDeclaration))) {
                    let Some(d) = m.decl else { continue };
                    if m.is_override() {
                        if let Some(base) = model.project.overridden(m) {
                            overriders.entry(base.member).or_default().push(m);
                        }
                    }
                    if starts_frequent(model.project, m) {
                        index.frequent.insert(d);
                    }
                    if starts_burst(model.project, m) {
                        index.burst.insert(d);
                    }
                }
            }
            for (n, info) in model.nodes() {
                let Sym::Member(m) = info.sym else { continue };
                if !n.is_any(&[Kind::Identifier, Kind::GenericName]) || m.decl.is_some_and(|d| d.name() == Some(n)) {
                    continue;
                }
                let Some(from) = function(n) else { continue };
                calls.entry(from).or_default().push(m);
                if is_slow(m) || is_main_camera(m) {
                    index.slow.insert(from);
                }
                let call = access_expression(n).parent().filter(|p| p.is(Kind::InvocationExpression));
                if let Some(target) = call.and_then(|c| by_name(model, c, m)) {
                    index.started.insert(target);
                    calls.entry(from).or_default().push(target);
                    if m.name == "StartCoroutine" {
                        index.frequent.extend(target.decl);
                    }
                } else if m.name == "StartCoroutine" && m.container.is_named("UnityEngine", "MonoBehaviour") {
                    let started = call.and_then(|c| c.args().next()).and_then(Node::expr).and_then(|e| model.call(e));
                    index.frequent.extend(started.and_then(|s| s.decl));
                }
                // An accessor stands for the property it belongs to.
                if m.is_property() && m.container.is_source() {
                    let access = access_of(access_expression(n));
                    let accessors = [m.getter.as_ref().filter(|_| access != Access::Write), m.setter.as_ref().filter(|_| access != Access::Read)];
                    for a in accessors.into_iter().flatten().filter_map(|a| a.decl) {
                        edges.entry(from).or_default().push(if a.is(Kind::AccessorDeclaration) { a } else { m.decl.unwrap_or(a) });
                    }
                }
            }
        }
        for (from, targets) in &calls {
            let out = edges.entry(*from).or_default();
            for m in targets.iter().filter(|m| m.is_method()) {
                out.extend(m.decl);
                out.extend(overriders.get(m).into_iter().flatten().filter_map(|o| o.decl));
            }
        }
        let mut open: Vec<Node<'a>> = index.frequent.iter().copied().collect();
        while let Some(f) = open.pop() {
            open.extend(edges.get(&f).into_iter().flatten().copied().filter(|t| index.frequent.insert(*t)));
        }
        // Burst gives up on a function that passes managed types around.
        let refused = |f: &Node<'a>| calls.get(f).is_some_and(|c| c.iter().any(|m| has_managed_signature(m) && !is_discarded(m)));
        let discarded: FxHashSet<Node<'a>> = calls.values().flatten().filter(|m| is_discarded(m)).filter_map(|m| m.decl).collect();
        let mut open: Vec<Node<'a>> = index.burst.iter().copied().collect();
        while let Some(f) = open.pop() {
            if refused(&f) {
                continue;
            }
            open.extend(edges.get(&f).into_iter().flatten().copied().filter(|t| !discarded.contains(t) && index.burst.insert(*t)));
        }
        let mut callers: FxHashMap<Node<'a>, Vec<Node<'a>>> = FxHashMap::default();
        for (from, targets) in &edges {
            targets.iter().for_each(|t| callers.entry(*t).or_default().push(*from));
        }
        let mut open: Vec<Node<'a>> = index.slow.iter().copied().collect();
        while let Some(f) = open.pop() {
            open.extend(callers.get(&f).into_iter().flatten().copied().filter(|t| index.slow.insert(*t)));
        }
        index
    }
}
