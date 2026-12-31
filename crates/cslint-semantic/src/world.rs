//! Worlds (one set of framework references), projects, namespace scopes and type-name resolution.

use super::metadata;
use super::symbol::*;
use super::ty::{Ann, Ty, TyData, TyKind, alloc_slice};
use crate::arena::Bump;
use crate::project::{Nullable, ProjectInfo};
use crate::syntax::{DirectiveKind, Field, Kind, Node, SourceFile};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

type TypeKey<'a> = (&'a str, &'a str, usize);

/// All assemblies of one analysis, sharing type identity.
pub struct World<'a> {
    pub arena: &'a Bump<'a>,
    assemblies: OnceLock<FxHashMap<String, &'a Assembly<'a>>>,
    types: OnceLock<FxHashMap<TypeKey<'a>, Vec<TypeRef<'a>>>>,
    specials: OnceLock<FxHashMap<Special, Ty<'a>>>,
    /// Every file that was read, also where another version of the assembly was chosen.
    files: OnceLock<FxHashMap<PathBuf, &'a Assembly<'a>>>,
    tys: [Mutex<FxHashMap<u64, Vec<Ty<'a>>>>; 64],
}

impl<'a> World<'a> {
    /// Loads metadata references (deduplicated by simple name, highest version wins).
    pub fn load(arena: &'a Bump<'a>, paths: &[PathBuf]) -> &'a World<'a> {
        let mut key = paths.to_vec();
        key.sort();
        key.dedup();
        let world: &'a World<'a> = arena.alloc(World {
            arena,
            assemblies: OnceLock::new(),
            types: OnceLock::new(),
            specials: OnceLock::new(),
            files: OnceLock::new(),
            tys: std::array::from_fn(|_| Mutex::new(FxHashMap::default())),
        });
        let files: FxHashMap<PathBuf, &'a Assembly<'a>> = paths.par_iter().filter_map(|p| Some((p.clone(), metadata::load(arena, p, world).ok()?))).collect();
        let mut by_name: FxHashMap<String, &'a Assembly<'a>> = FxHashMap::default();
        for assembly in paths.iter().filter_map(|p| files.get(p).copied()) {
            let entry = by_name.entry(assembly.name.to_ascii_lowercase()).or_insert(assembly);
            if assembly.version > entry.version {
                *entry = assembly;
            }
        }
        let assemblies: Vec<&'a Assembly<'a>> = by_name.values().copied().collect();
        assemblies.par_iter().for_each(|a| {
            if let Some(m) = &a.module {
                m.declare(a, world);
                let _ = a.friends.set(m.friends());
            }
        });
        let mut types: FxHashMap<TypeKey<'a>, Vec<TypeRef<'a>>> = FxHashMap::default();
        let mut specials = FxHashMap::default();
        for assembly in &assemblies {
            for t in assembly.types.get().into_iter().flatten() {
                types.entry((t.namespace, t.name, t.arity)).or_default().push(t);
                if t.special != Special::None && t.access == Access::Public {
                    specials.entry(t.special).or_insert_with(|| Ty::named(world, t, &[]));
                }
            }
        }
        let _ = world.files.set(files);
        let _ = world.specials.set(specials);
        let _ = world.types.set(types);
        let _ = world.assemblies.set(by_name);
        for a in &assemblies {
            if let Some(m) = &a.module {
                m.resolve_constraints();
            }
        }
        world
    }

    pub(crate) fn intern(&'a self, kind: TyKind<'a>, ann: Ann) -> Ty<'a> {
        let mut hasher = FxHasher::default();
        kind.hash(&mut hasher);
        ann.hash(&mut hasher);
        let hash = hasher.finish();
        // Types are compared by address, so that no other thread may add the same one in between.
        let mut shard = self.tys[(hash >> 32) as usize % 64].lock().unwrap_or_else(|e| e.into_inner());
        let list = shard.entry(hash).or_default();
        if let Some(&t) = list.iter().find(|t| t.ann == ann && t.kind == kind) {
            return t;
        }
        let ty = Ty::from_data(self.arena.alloc(TyData { kind, ann, bare: OnceLock::new() }));
        list.push(ty);
        ty
    }

    pub(crate) fn intern_named(&'a self, def: TypeRef<'a>, args: &[Ty<'a>], ann: Ann) -> Ty<'a> {
        let mut hasher = FxHasher::default();
        std::mem::discriminant(&TyKind::Named(def, &[])).hash(&mut hasher);
        def.hash(&mut hasher);
        args.hash(&mut hasher);
        ann.hash(&mut hasher);
        let hash = hasher.finish();
        let shard = &self.tys[(hash >> 32) as usize % 64];
        if let Some(list) = shard.lock().unwrap_or_else(|e| e.into_inner()).get(&hash) {
            if let Some(&t) = list
                .iter()
                .find(|t| t.ann == ann && matches!(t.kind, TyKind::Named(d, a) if d == def && a.len() == args.len() && a.iter().zip(args).all(|(x, y)| x == y)))
            {
                return t;
            }
        }
        let slice = alloc_slice(self.arena, args);
        self.intern(TyKind::Named(def, slice), ann)
    }

    pub fn assembly(&self, name: &str) -> Option<&'a Assembly<'a>> {
        self.assemblies.get()?.get(&name.to_ascii_lowercase()).copied()
    }

    /// Resolves a metadata reference; forwarded types are found wherever they are defined.
    pub(super) fn resolve(&self, assembly: &str, namespace: &str, name: &str, arity: usize) -> Option<TypeRef<'a>> {
        let candidates = self.lookup(namespace, name, arity);
        candidates
            .iter()
            .find(|t| t.assembly.name.eq_ignore_ascii_case(assembly))
            .or_else(|| candidates.iter().find(|t| t.access == Access::Public))
            .or_else(|| candidates.first())
            .copied()
    }

    fn lookup<'b>(&'b self, namespace: &str, name: &str, arity: usize) -> &'b [TypeRef<'a>] {
        let key = KeyRef(namespace, name, arity);
        let key: &dyn Key = &key;
        self.types.get().and_then(|t| t.get(key)).map_or(&[], Vec::as_slice)
    }

    /// The unconstructed special type, or an error type when the framework lacks it.
    pub fn special(&'a self, special: Special) -> Ty<'a> {
        self.specials.get().and_then(|s| s.get(&special)).copied().unwrap_or_else(|| Ty::error(self))
    }

    /// Every type with this metadata name, in load order.
    pub fn lookup_all<'b>(&'b self, namespace: &str, name: &str, arity: usize) -> &'b [TypeRef<'a>] {
        self.lookup(namespace, name, arity)
    }

    /// The assembly loaded from this path, if it was part of the world.
    pub fn assembly_at(&self, path: &Path) -> Option<&'a Assembly<'a>> {
        self.files.get()?.get(path).copied()
    }

    pub fn find(&self, namespace: &str, name: &str, arity: usize) -> Option<TypeRef<'a>> {
        self.lookup(namespace, name, arity).iter().find(|t| t.access == Access::Public).copied()
    }

    /// `special` constructed over `args`, e.g. `Nullable<int>`.
    pub fn generic(&'a self, special: Special, args: &[Ty<'a>]) -> Ty<'a> {
        self.special(special).def().map_or_else(|| Ty::error(self), |d| Ty::named(self, d, args))
    }

    pub fn nullable(&'a self, ty: Ty<'a>) -> Ty<'a> {
        self.generic(Special::Nullable, &[ty.with_ann(self, Ann::Oblivious)])
    }
}

/// Reads a netmodule without adding its types to the world.
pub fn load_module<'a>(path: &Path, world: &'a World<'a>) -> Option<&'a Assembly<'a>> {
    let assembly = metadata::load(world.arena, path, world).ok()?;
    if let Some(m) = &assembly.module {
        m.declare(assembly, world);
    }
    Some(assembly)
}

/// Borrowed lookup into maps keyed by `TypeKey`.
trait Key {
    fn parts(&self) -> (&str, &str, usize);
}
struct KeyRef<'a>(&'a str, &'a str, usize);
impl Key for KeyRef<'_> {
    fn parts(&self) -> (&str, &str, usize) {
        (self.0, self.1, self.2)
    }
}
impl<'a> Key for TypeKey<'a> {
    fn parts(&self) -> (&str, &str, usize) {
        (self.0, self.1, self.2)
    }
}
impl std::hash::Hash for dyn Key + '_ {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.parts().hash(state);
    }
}
impl PartialEq for dyn Key + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.parts() == other.parts()
    }
}
impl Eq for dyn Key + '_ {}
impl<'a, 'b> std::borrow::Borrow<dyn Key + 'b> for TypeKey<'a>
where
    'a: 'b,
{
    fn borrow(&self) -> &(dyn Key + 'b) {
        self
    }
}

#[derive(Default)]
pub struct Namespace<'a> {
    pub types: FxHashMap<&'a str, Vec<TypeRef<'a>>>,
    /// Static classes that declare extension members.
    pub extensions: Vec<TypeRef<'a>>,
}

/// A using directive (or implicit global using).
pub struct Using<'a> {
    pub node: Option<Node<'a>>,
    pub target: UsingTarget<'a>,
    pub alias: Option<&'a str>,
    used: AtomicBool,
    /// `used` at the end of binding; rules also look names up, which does not count as a use.
    settled: OnceLock<bool>,
}

#[derive(Clone, Copy, Debug)]
pub enum UsingTarget<'a> {
    Namespace(&'a str),
    Type(Ty<'a>),
    Unresolved,
}

impl<'a> Using<'a> {
    pub fn mark(&self) {
        self.used.store(true, Ordering::Relaxed);
    }
    pub fn is_used(&self) -> bool {
        self.settled.get().copied().unwrap_or_else(|| self.used.load(Ordering::Relaxed))
    }
}

/// One namespace declaration (or the compilation unit) of a file.
pub struct NamespaceScope<'a> {
    pub node: Node<'a>,
    pub name: &'a str,
    pub usings: OnceLock<Vec<Using<'a>>>,
    pub parent: Option<usize>,
}

pub struct Project<'a> {
    pub arena: &'a Bump<'a>,
    pub info: ProjectInfo,
    pub world: &'a World<'a>,
    pub assembly: &'a Assembly<'a>,
    pub files: Vec<&'a SourceFile>,
    /// Referenced source projects, transitively.
    pub projects: Vec<&'a Project<'a>>,
    pub namespaces: OnceLock<FxHashMap<&'a str, Namespace<'a>>>,
    pub scopes: OnceLock<FxHashMap<usize, Vec<NamespaceScope<'a>>>>,
    pub global_usings: OnceLock<Vec<Using<'a>>>,
    /// Every type declared in the project, nested ones included.
    pub types: OnceLock<Vec<TypeRef<'a>>>,
    /// `[assembly: CLSCompliant]` and `[module: CLSCompliant]`.
    pub cls_compliant: OnceLock<[Option<bool>; 2]>,
    pub older_framework: OnceLock<bool>,
    /// Files also compiled by another project in the workspace.
    pub shared: OnceLock<FxHashSet<PathBuf>>,
}

/// Identity of a leaked source file, usable as a map key.
pub fn file_key(file: &SourceFile) -> usize {
    std::ptr::from_ref(file).addr()
}

/// What a name in type position refers to.
#[derive(Clone, Copy, Debug)]
pub enum Named<'a> {
    Type(TypeRef<'a>),
    Alias(Ty<'a>),
    Param(TypeParamRef<'a>),
    Namespace(&'a str),
}

/// Where a type name is looked up from.
#[derive(Clone, Copy)]
pub struct Env<'a, 'b> {
    pub project: &'a Project<'a>,
    pub scope: usize,
    pub enclosing: Option<TypeRef<'a>>,
    pub method_params: &'b [TypeParamRef<'a>],
    /// Do not follow base types while they are being resolved.
    pub shallow: bool,
}

impl<'a> Project<'a> {
    /// Call when all files are bound: later lookups no longer make an import used.
    pub fn settle_usings(&self) {
        let scoped = self.scopes.get().into_iter().flat_map(|s| s.values()).flatten().filter_map(|s| s.usings.get());
        for u in scoped.chain(self.global_usings.get()).flatten() {
            let _ = u.settled.set(u.used.load(Ordering::Relaxed));
        }
    }

    pub fn scopes_of(&self, file: &'a SourceFile) -> &[NamespaceScope<'a>] {
        self.scopes.get().and_then(|s| s.get(&file_key(file))).map_or(&[], Vec::as_slice)
    }

    /// Innermost namespace scope containing `node`.
    pub fn scope_at(&self, node: Node<'a>) -> usize {
        let scopes = self.scopes_of(node.file());
        scopes.iter().rposition(|s| s.node.contains(node)).unwrap_or(0)
    }

    pub fn env(&'a self, node: Node<'a>, enclosing: Option<TypeRef<'a>>) -> Env<'a, 'a> {
        Env { project: self, scope: self.scope_at(node), enclosing, method_params: &[], shallow: false }
    }

    pub fn special(&self, special: Special) -> Ty<'a> {
        self.world.special(special)
    }

    pub fn namespace(&self, name: &str) -> Option<&Namespace<'a>> {
        self.namespaces.get()?.get(name)
    }

    pub fn is_namespace(&self, name: &str) -> bool {
        self.namespace(name).is_some()
    }

    fn namespace_key(&self, name: &str) -> Option<&'a str> {
        self.namespaces.get()?.get_key_value(name).map(|(k, _)| *k)
    }

    /// A framework or project type visible to this project.
    pub fn find_type(&self, namespace: &str, name: &str, arity: usize) -> Option<TypeRef<'a>> {
        self.find_type_in(None, namespace, name, arity)
    }

    fn find_type_in(&self, file: Option<&SourceFile>, namespace: &str, name: &str, arity: usize) -> Option<TypeRef<'a>> {
        let mut fallback = None;
        for &t in self.namespace(namespace)?.types.get(name)? {
            if t.arity != arity {
                continue;
            }
            if t.flags.has(Flags::FILE) {
                if file.is_some_and(|f| Self::visible_in_file(t, f)) {
                    return Some(t);
                }
            } else if fallback.is_none() && self.sees(t) {
                fallback = Some(t);
            }
        }
        fallback
    }

    pub(crate) fn visible_in_file(t: TypeRef<'a>, file: &SourceFile) -> bool {
        !t.flags.has(Flags::FILE) || t.decls.get().and_then(|ds| ds.first()).is_some_and(|d| std::ptr::eq(d.file(), file))
    }

    fn own_assemblies(&self) -> impl Iterator<Item = &'a Assembly<'a>> {
        let files = self.world.files.get();
        self.info.references.iter().filter_map(move |r| files?.get(r).copied())
    }

    /// Whether another project targets a newer framework, whose assemblies then stand for those of this one.
    pub fn has_older_framework(&self) -> bool {
        *self.older_framework.get_or_init(|| {
            self.own_assemblies()
                .filter(|a| a.name.eq_ignore_ascii_case("System.Runtime") || a.name.eq_ignore_ascii_case("mscorlib"))
                .any(|a| self.world.assembly(&a.name).is_none_or(|chosen| !std::ptr::eq(chosen, a)))
        })
    }

    pub fn has_type(&self, full_name: &str) -> bool {
        let (ns, name) = full_name.rsplit_once('.').unwrap_or(("", full_name));
        let (name, arity) = name.split_once('`').map_or((name, 0), |(n, a)| (n, a.parse().unwrap_or(0)));
        let Some(found) = self.find_type(ns, name, arity) else { return false };
        let shared = found.assembly.module.is_some() && self.has_older_framework();
        !shared || self.own_assemblies().filter_map(|a| a.module.as_ref()).any(|m| m.defines(ns, name, arity))
    }

    /// Whether a top-level type is accessible from this project.
    pub fn sees(&self, ty: TypeRef<'a>) -> bool {
        ty.access == Access::Public || ty.assembly.grants_internals_to(self.assembly)
    }

    /// Nullable context at `offset`: `#nullable` directives over the project default.
    pub fn nullable_at(&self, file: &'a SourceFile, offset: u32) -> Nullable {
        let default = if file.generated { Nullable::default() } else { self.info.nullable };
        let mut state = default;
        for d in file.directives.iter().take_while(|d| d.start <= offset) {
            if d.kind != DirectiveKind::Nullable || !d.active {
                continue;
            }
            let mut words = d.argument.split_whitespace();
            let value = match words.next() {
                Some("enable") => Nullable { annotations: true, warnings: true },
                Some("disable") => Nullable::default(),
                _ => default,
            };
            match words.next() {
                Some("annotations") => state.annotations = value.annotations,
                Some("warnings") => state.warnings = value.warnings,
                _ => state = value,
            }
        }
        state
    }

    // ---- building ----

    pub(super) fn build_namespaces(&self, own: &[TypeRef<'a>]) {
        let mut map: FxHashMap<&'a str, Namespace<'a>> = FxHashMap::default();
        map.insert("", Namespace::default());
        let mut add = |t: TypeRef<'a>| {
            if !map.contains_key(t.namespace) {
                let mut end = 0;
                while let Some(dot) = t.namespace[end..].find('.') {
                    map.entry(&t.namespace[..end + dot]).or_default();
                    end += dot + 1;
                }
            }
            let ns = map.entry(t.namespace).or_default();
            ns.types.entry(t.name).or_default().push(t);
            if t.flags.has(Flags::EXTENSION) {
                ns.extensions.push(t);
            }
        };
        own.iter().for_each(|t| add(t));
        for p in &self.projects {
            p.types.get().into_iter().flatten().filter(|t| t.container.is_none()).for_each(|t| add(t));
        }
        let sees_internals: FxHashSet<*const Assembly<'a>> =
            self.references().filter(|a| a.grants_internals_to(self.assembly)).map(std::ptr::from_ref).collect();
        for a in self.references() {
            let internals = sees_internals.contains(&std::ptr::from_ref(a));
            a.types.get().into_iter().flatten().filter(|t| internals || t.access == Access::Public).for_each(|t| add(t));
        }
        let _ = self.namespaces.set(map);
    }

    fn references(&self) -> impl Iterator<Item = &'a Assembly<'a>> {
        let mut seen = FxHashSet::default();
        let mut paths: Vec<&PathBuf> = self.info.references.iter().collect();
        for p in &self.projects {
            paths.extend(&p.info.references);
        }
        paths
            .into_iter()
            .filter_map(|p| p.file_stem()?.to_str().map(str::to_ascii_lowercase))
            .filter(move |n| seen.insert(n.clone()))
            .filter_map(|n| self.world.assembly(&n))
    }

    /// Collects namespace declarations of a file; using targets are resolved later.
    pub(super) fn collect_scopes(arena: &'a Bump<'a>, file: &'a SourceFile) -> Vec<NamespaceScope<'a>> {
        let mut scopes = vec![NamespaceScope { node: file.root(), name: "", usings: OnceLock::new(), parent: None }];
        fn visit<'a>(arena: &'a Bump<'a>, node: Node<'a>, parent: usize, scopes: &mut Vec<NamespaceScope<'a>>) {
            for child in node.named() {
                if !matches!(child.kind(), Kind::NamespaceDeclaration | Kind::FileScopedNamespaceDeclaration) {
                    continue;
                }
                let own: String = child.name().map_or(String::new(), |n| n.leaves().map(Node::text).collect());
                let outer = scopes[parent].name;
                let name: &'a str = arena.alloc_str(&(if outer.is_empty() { own } else { format!("{outer}.{own}") }));
                let id = scopes.len();
                scopes.push(NamespaceScope { node: child, name, usings: OnceLock::new(), parent: Some(parent) });
                visit(arena, child.body().filter(|_| child.is(Kind::NamespaceDeclaration)).unwrap_or(child), id, scopes);
            }
        }
        visit(arena, file.root(), 0, &mut scopes);
        scopes
    }

    pub(super) fn resolve_usings(&'a self) {
        let parse_global = |text: &String| -> Using {
            let (alias, target) = match text.split_once('=') {
                Some((a, t)) => (Some(self.arena.alloc_str(a.trim())), t.trim()),
                None => (None, text.as_str()),
            };
            let (is_static, target) = target.strip_prefix("static ").map_or((false, target), |t| (true, t));
            Using {
                node: None,
                target: self.dotted(target.trim(), is_static || alias.is_some()),
                alias,
                used: AtomicBool::new(false),
                settled: OnceLock::new(),
            }
        };
        let mut globals: Vec<Using<'a>> = self.info.global_usings.iter().map(parse_global).collect();
        for file in &self.files {
            for u in file.root().find_all(Kind::UsingDirective).filter(|u| u.has(Kind::KwGlobal)) {
                globals.push(self.using(u, 0, file));
            }
        }
        let _ = self.global_usings.set(globals);
        for file in &self.files {
            for (i, scope) in self.scopes_of(file).iter().enumerate() {
                let holder = if scope.node.is(Kind::NamespaceDeclaration) { scope.node.body().unwrap_or(scope.node) } else { scope.node };
                let usings = holder.find_all(Kind::UsingDirective).filter(|u| !u.has(Kind::KwGlobal)).map(|u| self.using(u, i, file)).collect();
                let _ = scope.usings.set(usings);
            }
        }
    }

    fn using(&'a self, node: Node<'a>, scope: usize, _file: &'a SourceFile) -> Using<'a> {
        let alias = node.name().map(Node::text);
        let env = Env { project: self, scope, enclosing: None, method_params: &[], shallow: true };
        let target = node.ty().map_or(UsingTarget::Unresolved, |t| {
            // Usings see the enclosing namespaces but not sibling usings, which are unset at this point.
            if alias.is_none() && !node.has(Kind::KwStatic) {
                let name: String = t.leaves().map(Node::text).collect();
                let name = name.strip_prefix("global::").unwrap_or(&name).to_string();
                let mut outer = self.scopes_of(node.file())[scope].name;
                loop {
                    let full = if outer.is_empty() { name.clone() } else { format!("{outer}.{name}") };
                    if let Some(key) = self.namespace_key(&full) {
                        return UsingTarget::Namespace(key);
                    }
                    if outer.is_empty() {
                        return UsingTarget::Unresolved;
                    }
                    outer = outer.rsplit_once('.').map_or("", |(o, _)| o);
                }
            }
            match env.name(t) {
                Some(Named::Namespace(n)) => UsingTarget::Namespace(n),
                Some(_) | None => {
                    let ty = env.ty(t);
                    if ty.is_error() { UsingTarget::Unresolved } else { UsingTarget::Type(ty) }
                }
            }
        });
        Using { node: Some(node), target, alias, used: AtomicBool::new(false), settled: OnceLock::new() }
    }

    fn dotted(&'a self, name: &str, prefer_type: bool) -> UsingTarget<'a> {
        if !prefer_type || self.is_namespace(name) {
            if let Some(key) = self.namespace_key(name) {
                return UsingTarget::Namespace(key);
            }
        }
        let (ns, simple) = name.rsplit_once('.').unwrap_or(("", name));
        self.find_type(ns, simple, 0).map_or(UsingTarget::Unresolved, |t| UsingTarget::Type(Ty::named(self.world, t, &[])))
    }
}

impl<'a, 'b> Env<'a, 'b> {
    pub fn with_enclosing(self, enclosing: Option<TypeRef<'a>>) -> Self {
        Env { enclosing, ..self }
    }

    /// Type members that are types, searched through base classes.
    pub fn nested_type(&self, owner: TypeRef<'a>, name: &str, arity: usize) -> Option<TypeRef<'a>> {
        let mut current = Some(owner);
        let mut depth = 0;
        while let Some(t) = current {
            if let Some(n) = t.nested().iter().find(|n| n.name == name && n.arity == arity) {
                return Some(n);
            }
            depth += 1;
            if self.shallow && t.is_source() || depth > 64 {
                break;
            }
            current = t.base().and_then(Ty::def);
        }
        None
    }

    /// Whether several imported namespaces declare the name, which the compiler rejects.
    pub fn is_ambiguous(&self, file: &'a SourceFile, name: &str, arity: usize) -> bool {
        let scopes = self.project.scopes_of(file).iter().flat_map(|s| s.usings.get().into_iter().flatten());
        let all = scopes.chain(self.project.global_usings.get().into_iter().flatten()).filter(|u| u.alias.is_none());
        let mut found = all.filter_map(|u| match u.target {
            UsingTarget::Namespace(ns) => self.project.find_type_in(Some(file), ns, name, arity),
            _ => None,
        });
        found.next().is_some_and(|first| found.any(|t| t != first))
    }

    /// Resolves a simple name as a type, type parameter or namespace.
    pub fn simple(&self, file: &'a SourceFile, name: &str, arity: usize) -> Option<Named<'a>> {
        if arity == 0 {
            if let Some(p) = self.method_params.iter().rev().find(|p| p.name == name) {
                return Some(Named::Param(p));
            }
        }
        let mut current = self.enclosing;
        while let Some(t) = current {
            if arity == 0 {
                if let Some(p) = t.type_params.get().into_iter().copied().flatten().find(|p| p.name == name) {
                    return Some(Named::Param(p));
                }
            }
            if let Some(n) = self.nested_type(t, name, arity) {
                return Some(Named::Type(n));
            }
            current = t.container;
        }
        let project = self.project;
        let scopes = project.scopes_of(file);
        let mut index = Some(self.scope);
        while let Some(i) = index {
            let Some(scope) = scopes.get(i) else { break };
            let outer = scope.parent.map_or("", |p| scopes[p].name);
            let mut ns = scope.name;
            loop {
                if let Some(found) = self.in_namespace(file, ns, name, arity) {
                    return Some(found);
                }
                if ns == outer || ns.is_empty() {
                    break;
                }
                ns = ns.rsplit_once('.').map_or("", |(o, _)| o);
                if ns.len() <= outer.len() {
                    break;
                }
            }
            // Enclosing namespaces come before the imports of this scope.
            if let Some(found) = self.in_usings(scope, i == 0, name, arity) {
                return Some(found);
            }
            index = scope.parent;
        }
        None
    }

    fn in_namespace(&self, file: &SourceFile, ns: &str, name: &str, arity: usize) -> Option<Named<'a>> {
        let project = self.project;
        if let Some(t) = project.find_type_in(Some(file), ns, name, arity) {
            return Some(Named::Type(t));
        }
        if arity > 0 {
            return None;
        }
        let map = project.namespaces.get()?;
        if ns.is_empty() {
            return map.get_key_value(name).filter(|(k, _)| !k.is_empty()).map(|(k, _)| Named::Namespace(k));
        }
        map.get_key_value(format!("{ns}.{name}").as_str()).map(|(k, _)| Named::Namespace(k))
    }

    fn in_usings(&self, scope: &NamespaceScope<'a>, root: bool, name: &str, arity: usize) -> Option<Named<'a>> {
        let globals = if root { self.project.global_usings.get() } else { None };
        let usings = || scope.usings.get().into_iter().flatten().chain(globals.into_iter().flatten());
        if arity == 0 {
            if let Some(u) = usings().find(|u| u.alias == Some(name)) {
                u.mark();
                return match u.target {
                    UsingTarget::Namespace(n) => Some(Named::Namespace(n)),
                    UsingTarget::Type(t) => Some(Named::Alias(t)),
                    UsingTarget::Unresolved => None,
                };
            }
        }
        let mut found: Option<TypeRef<'a>> = None;
        for u in usings().filter(|u| u.alias.is_none()) {
            let hit = match u.target {
                UsingTarget::Namespace(ns) => self.project.find_type_in(Some(scope.node.file()), ns, name, arity),
                UsingTarget::Type(t) => t.def().and_then(|d| self.nested_type(d, name, arity)),
                UsingTarget::Unresolved => None,
            };
            if let Some(t) = hit {
                if found.is_none_or(|f| f == t) {
                    u.mark();
                    found = Some(t);
                }
            }
        }
        found.map(Named::Type)
    }

    /// Resolves a (possibly qualified) name node to a type or namespace, without type arguments.
    pub fn name(&self, node: Node<'a>) -> Option<Named<'a>> {
        match node.kind() {
            Kind::Identifier => self.simple(node.file(), identifier(node), 0),
            Kind::GenericName => {
                let list = node.find(Kind::TypeArgumentList)?;
                self.simple(node.file(), identifier(node.name()?), list.find_all(Kind::Comma).count() + 1)
            }
            Kind::QualifiedName | Kind::MemberAccessExpression => {
                let left = self.name(node.child(Field::Qualifier).or_else(|| node.expr())?)?;
                let (name, arity) = name_and_arity(node.name()?);
                self.member_name(node.file(), left, name, arity)
            }
            Kind::AliasQualifiedName => {
                let alias = node.child(Field::Alias)?.text();
                let (name, arity) = name_and_arity(node.name()?);
                if alias == "global" {
                    return self.in_namespace(node.file(), "", name, arity);
                }
                let left = self.simple(node.file(), alias, 0)?;
                self.member_name(node.file(), left, name, arity)
            }
            _ => None,
        }
    }

    pub fn member_name(&self, file: &SourceFile, left: Named<'a>, name: &str, arity: usize) -> Option<Named<'a>> {
        match left {
            Named::Namespace(ns) => self.in_namespace(file, ns, name, arity),
            Named::Type(t) => self.nested_type(t, name, arity).map(Named::Type),
            Named::Alias(t) => self.nested_type(t.def()?, name, arity).map(Named::Type),
            Named::Param(_) => None,
        }
    }

    /// Resolves type syntax. Unresolvable parts become error types.
    pub fn ty(&self, node: Node<'a>) -> Ty<'a> {
        let ty = self.ty_inner(node);
        if ty.ann == Ann::Oblivious
            && matches!(
                node.kind(),
                Kind::Identifier | Kind::GenericName | Kind::QualifiedName | Kind::AliasQualifiedName | Kind::PredefinedType | Kind::ArrayType
            )
        {
            let annotated = ty.is_reference_type() || ty.is_type_param();
            if annotated && self.project.nullable_at(node.file(), node.start()).annotations {
                return ty.with_ann(self.project.world, Ann::NotNull);
            }
        }
        ty
    }

    fn ty_inner(&self, node: Node<'a>) -> Ty<'a> {
        let world = self.project.world;
        match node.kind() {
            Kind::PredefinedType => world.special(Special::from_keyword(node.text())),
            Kind::NullableType => {
                let inner = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t));
                if inner.is_value_type() { world.nullable(inner) } else { inner.with_ann(self.project.world, Ann::Nullable) }
            }
            Kind::ArrayType => {
                let mut ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t));
                let ranks: Vec<u8> = node.find_all(Kind::ArrayRankSpecifier).map(|r| r.find_all(Kind::Comma).count() as u8 + 1).collect();
                let ann = if self.project.nullable_at(node.file(), node.start()).annotations { Ann::NotNull } else { Ann::Oblivious };
                for rank in ranks.iter().rev() {
                    ty = Ty::array(self.project.world, ty, *rank).with_ann(self.project.world, ann);
                }
                ty
            }
            Kind::PointerType => Ty::pointer(self.project.world, node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t))),
            Kind::RefType | Kind::ScopedType => node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t)),
            Kind::TupleType => {
                let elements: Vec<Node<'a>> = node.find_all(Kind::TupleElement).collect();
                let types: Vec<Ty<'a>> = elements.iter().map(|e| e.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t))).collect();
                let names: Vec<_> = elements.iter().map(|e| e.name().map(identifier)).collect();
                Ty::tuple(self.project.world, &types, &names)
            }
            Kind::FunctionPointerType => {
                let mut types: Vec<Ty<'a>> =
                    node.find_all(Kind::FunctionPointerParameter).map(|p| p.ty().map_or_else(|| Ty::error(self.project.world), |t| self.ty(t))).collect();
                types.rotate_right(1);
                Ty::new(self.project.world, super::ty::TyKind::FnPointer(alloc_slice(self.project.arena, &types)), Ann::Oblivious)
            }
            Kind::Identifier | Kind::GenericName | Kind::QualifiedName | Kind::AliasQualifiedName => match self.name(node) {
                Some(Named::Type(t)) => self.construct(t, node),
                Some(Named::Alias(t)) => t,
                Some(Named::Param(p)) => Ty::param(self.project.world, p),
                _ => match node.text() {
                    "dynamic" => Ty::new(self.project.world, super::ty::TyKind::Dynamic, Ann::Oblivious),
                    "nint" => world.special(Special::IntPtr),
                    "nuint" => world.special(Special::UIntPtr),
                    _ => Ty::error(self.project.world),
                },
            },
            _ => Ty::error(self.project.world),
        }
    }

    /// Applies the type arguments written in `node`, and implicit ones of enclosing generic types.
    fn construct(&self, def: TypeRef<'a>, node: Node<'a>) -> Ty<'a> {
        let total = def.all_type_params().len();
        if total == 0 {
            return Ty::named(self.project.world, def, &[]);
        }
        let mut args: Vec<Ty<'a>> = Vec::new();
        let mut current = Some(node);
        while let Some(n) = current {
            let simple = if n.is_any(&[Kind::QualifiedName, Kind::AliasQualifiedName, Kind::MemberAccessExpression]) { n.name() } else { Some(n) };
            if let Some(list) = simple.and_then(|s| s.find(Kind::TypeArgumentList)) {
                let written: Vec<Ty<'a>> = list.named().map(|a| self.ty(a)).collect();
                if written.is_empty() {
                    // `typeof(List<>)`: the open type.
                    return Ty::named(
                        self.project.world,
                        def,
                        &def.all_type_params().into_iter().map(|p| Ty::param(self.project.world, p)).collect::<Vec<_>>(),
                    );
                }
                args.splice(0..0, written);
            }
            current = n.child(Field::Qualifier).or_else(|| n.is(Kind::MemberAccessExpression).then(|| n.expr()).flatten());
        }
        if args.len() < total {
            // Nested in a generic type we are inside of: reuse its parameters.
            let missing = total - args.len();
            let implicit: Vec<Ty<'a>> = def.all_type_params().into_iter().take(missing).map(|p| Ty::param(self.project.world, p)).collect();
            args.splice(0..0, implicit);
        }
        args.truncate(total);
        Ty::named(self.project.world, def, &args)
    }
}

/// Identifier text without the `@` prefix.
pub fn identifier<'a>(node: Node<'a>) -> &'a str {
    node.text().trim_start_matches('@')
}

pub fn name_and_arity<'a>(node: Node<'a>) -> (&'a str, usize) {
    match node.find(Kind::TypeArgumentList) {
        Some(list) => (node.name().map_or("", identifier), list.find_all(Kind::Comma).count() + 1),
        None => (identifier(node), 0),
    }
}
