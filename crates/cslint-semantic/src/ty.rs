//! Interned types. `Ty` is a pointer into a process-wide interner, so copying and comparing types is
//! as cheap as copying and comparing pointers.

use super::symbol::{Special, TypeParamRef, TypeRef};
use rustc_hash::FxHashMap;
use std::hash::{Hash, Hasher};
use std::sync::{LazyLock, Mutex, OnceLock};

/// Nullable-reference annotation of a type use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ann {
    /// Declared where nullable annotations are disabled.
    Oblivious,
    NotNull,
    Nullable,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum TyKind {
    /// Could not be resolved; converts to and from everything so one failure stays silent.
    Error,
    Named(TypeRef, &'static [Ty]),
    Array(Ty, u8),
    Pointer(Ty),
    FnPointer(&'static [Ty]),
    Param(TypeParamRef),
    /// Element types and names.
    Tuple(&'static [Ty], &'static [Option<&'static str>]),
    Dynamic,
    /// Typeless `null`.
    Null,
    /// Typeless `default`.
    Default,
    /// An expression that only has a type once a target is known: lambdas, method groups, `new()`,
    /// collection expressions, `throw`.
    Typeless,
}

pub struct TyData {
    pub kind: TyKind,
    pub ann: Ann,
    bare: OnceLock<Ty>,
}

#[derive(Clone, Copy)]
pub struct Ty(&'static TyData);

impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
impl Eq for Ty {}
impl Hash for Ty {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self.0, state);
    }
}
impl std::ops::Deref for Ty {
    type Target = TyData;
    fn deref(&self) -> &TyData {
        self.0
    }
}
impl std::fmt::Debug for Ty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.display())
    }
}

const SHARDS: usize = 64;
type Shard = Mutex<FxHashMap<(TyKind, Ann), Ty>>;
static INTERNER: LazyLock<Vec<Shard>> = LazyLock::new(|| (0..SHARDS).map(|_| Mutex::default()).collect());

impl Ty {
    pub fn new(kind: TyKind, ann: Ann) -> Ty {
        let mut hasher = rustc_hash::FxHasher::default();
        (kind, ann).hash(&mut hasher);
        let shard = &INTERNER[(hasher.finish() >> 32) as usize % SHARDS];
        let mut shard = shard.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *shard.entry((kind, ann)).or_insert_with(|| Ty(Box::leak(Box::new(TyData { kind, ann, bare: OnceLock::new() }))))
    }

    pub fn error() -> Ty {
        static ERROR: LazyLock<Ty> = LazyLock::new(|| Ty::new(TyKind::Error, Ann::Oblivious));
        *ERROR
    }

    pub fn typeless() -> Ty {
        Ty::new(TyKind::Typeless, Ann::Oblivious)
    }

    pub fn null() -> Ty {
        Ty::new(TyKind::Null, Ann::Nullable)
    }

    pub fn named(def: TypeRef, args: &[Ty]) -> Ty {
        Ty::new(TyKind::Named(def, leak(args)), Ann::Oblivious)
    }

    pub fn array(element: Ty, rank: u8) -> Ty {
        Ty::new(TyKind::Array(element, rank), Ann::Oblivious)
    }

    pub fn pointer(target: Ty) -> Ty {
        Ty::new(TyKind::Pointer(target), Ann::Oblivious)
    }

    pub fn param(param: TypeParamRef) -> Ty {
        Ty::new(TyKind::Param(param), Ann::Oblivious)
    }

    pub fn tuple(elements: &[Ty], names: &[Option<&'static str>]) -> Ty {
        Ty::new(TyKind::Tuple(leak(elements), leak(names)), Ann::Oblivious)
    }

    pub fn with_ann(self, ann: Ann) -> Ty {
        if self.ann == ann { self } else { Ty::new(self.kind, ann) }
    }

    /// The type without nullable annotations and tuple names, for identity comparisons.
    pub fn bare(self) -> Ty {
        *self.0.bare.get_or_init(|| {
            let kind = match self.kind {
                TyKind::Named(d, args) if !args.is_empty() => TyKind::Named(d, leak(&args.iter().map(|a| a.bare()).collect::<Vec<_>>())),
                TyKind::Array(e, r) => TyKind::Array(e.bare(), r),
                TyKind::Pointer(e) => TyKind::Pointer(e.bare()),
                TyKind::FnPointer(a) => TyKind::FnPointer(leak(&a.iter().map(|a| a.bare()).collect::<Vec<_>>())),
                TyKind::Tuple(e, _) => TyKind::Tuple(leak(&e.iter().map(|a| a.bare()).collect::<Vec<_>>()), &[]),
                k => k,
            };
            Ty::new(kind, Ann::Oblivious)
        })
    }

    /// Identity ignoring nullable annotations and tuple names.
    pub fn same(self, other: Ty) -> bool {
        self == other || self.bare() == other.bare()
    }

    pub fn is_error(self) -> bool {
        self.kind == TyKind::Error
    }

    pub fn is_typeless(self) -> bool {
        self.kind == TyKind::Typeless
    }

    /// Whether the expression has a usable natural type.
    pub fn is_known(self) -> bool {
        !matches!(self.kind, TyKind::Error | TyKind::Typeless | TyKind::Default | TyKind::Null)
    }

    /// Whether any part of the type failed to resolve.
    pub fn has_error(self) -> bool {
        match self.kind {
            TyKind::Error => true,
            TyKind::Named(_, a) | TyKind::Tuple(a, _) | TyKind::FnPointer(a) => a.iter().any(|t| t.has_error()),
            TyKind::Array(e, _) | TyKind::Pointer(e) => e.has_error(),
            _ => false,
        }
    }

    pub fn def(self) -> Option<TypeRef> {
        match self.kind {
            TyKind::Named(d, _) => Some(d),
            _ => None,
        }
    }

    pub fn args(self) -> &'static [Ty] {
        match self.kind {
            TyKind::Named(_, a) => a,
            _ => &[],
        }
    }

    pub fn special(self) -> Special {
        self.def().map_or(Special::None, |d| d.special)
    }

    pub fn is(self, special: Special) -> bool {
        self.special() == special
    }

    /// `is_named("System.Collections.Generic", "List", 1)`.
    pub fn is_named(self, namespace: &str, name: &str, arity: usize) -> bool {
        self.def().is_some_and(|d| d.name == name && d.namespace == namespace && d.arity == arity && d.container.is_none())
    }

    pub fn is_string(self) -> bool {
        self.is(Special::String)
    }
    pub fn is_bool(self) -> bool {
        self.is(Special::Boolean)
    }
    pub fn is_object(self) -> bool {
        self.is(Special::Object)
    }
    pub fn is_void(self) -> bool {
        self.is(Special::Void)
    }
    pub fn is_dynamic(self) -> bool {
        self.kind == TyKind::Dynamic
    }

    /// `T` for `T?` over a value type.
    pub fn nullable_underlying(self) -> Option<Ty> {
        match self.kind {
            TyKind::Named(d, [t]) if d.special == Special::Nullable => Some(*t),
            _ => None,
        }
    }

    pub fn strip_nullable(self) -> Ty {
        self.nullable_underlying().unwrap_or(self)
    }

    pub fn element(self) -> Option<Ty> {
        match self.kind {
            TyKind::Array(e, _) => Some(e),
            _ => None,
        }
    }

    pub fn tuple_elements(self) -> Option<&'static [Ty]> {
        match self.kind {
            TyKind::Tuple(e, _) => Some(e),
            _ => None,
        }
    }
    pub fn is_pointer(self) -> bool {
        matches!(self.kind, TyKind::Pointer(_) | TyKind::FnPointer(_))
    }
    pub fn is_enum(self) -> bool {
        self.def().is_some_and(|d| d.is_enum())
    }
    pub fn is_delegate(self) -> bool {
        self.def().is_some_and(|d| d.is_delegate())
    }
    pub fn is_interface(self) -> bool {
        self.def().is_some_and(|d| d.is_interface())
    }

    pub fn is_value_type(self) -> bool {
        match self.kind {
            TyKind::Named(d, _) => d.is_value_type(),
            TyKind::Tuple(..) | TyKind::Pointer(_) | TyKind::FnPointer(_) => true,
            TyKind::Param(p) => p.is_value_type(),
            _ => false,
        }
    }

    pub fn is_reference_type(self) -> bool {
        match self.kind {
            TyKind::Named(d, _) => !d.is_value_type(),
            TyKind::Array(..) | TyKind::Dynamic | TyKind::Null => true,
            TyKind::Param(p) => p.is_reference_type(),
            _ => false,
        }
    }

    /// Whether `null` is a value of this type.
    pub fn can_be_null(self) -> bool {
        self.nullable_underlying().is_some() || !self.is_value_type() || matches!(self.kind, TyKind::Pointer(_) | TyKind::FnPointer(_))
    }

    /// Pointers compare with `null` but have no `??`, `??=` or `?.`.
    pub fn is_any_pointer(self) -> bool {
        matches!(self.kind, TyKind::Pointer(_) | TyKind::FnPointer(_))
    }

    pub fn is_type_param(self) -> bool {
        matches!(self.kind, TyKind::Param(_))
    }

    pub fn is_integral(self) -> bool {
        self.special().is_integral()
    }
    pub fn is_numeric(self) -> bool {
        self.special().is_numeric()
    }
    pub fn is_floating(self) -> bool {
        matches!(self.special(), Special::Single | Special::Double)
    }

    /// Replaces type parameters through `f`; keeps the annotation of the use site.
    pub fn substitute(self, f: &dyn Fn(TypeParamRef) -> Option<Ty>) -> Ty {
        let map = |items: &'static [Ty]| -> Option<Vec<Ty>> {
            let mapped: Vec<Ty> = items.iter().map(|a| a.substitute(f)).collect();
            (mapped != items).then_some(mapped)
        };
        match self.kind {
            TyKind::Param(p) => match f(p) {
                Some(t) if self.ann == Ann::Nullable && t.is_reference_type() => t.with_ann(Ann::Nullable),
                Some(t) => t,
                None => self,
            },
            TyKind::Named(d, args) => map(args).map_or(self, |a| Ty::new(TyKind::Named(d, leak(&a)), self.ann)),
            TyKind::Array(e, r) => Ty::new(TyKind::Array(e.substitute(f), r), self.ann),
            TyKind::Pointer(e) => Ty::new(TyKind::Pointer(e.substitute(f)), self.ann),
            TyKind::Tuple(e, n) => map(e).map_or(self, |a| Ty::new(TyKind::Tuple(leak(&a), n), self.ann)),
            TyKind::FnPointer(a) => map(a).map_or(self, |a| Ty::new(TyKind::FnPointer(leak(&a)), self.ann)),
            _ => self,
        }
    }

    pub fn contains_param(self, pred: &dyn Fn(TypeParamRef) -> bool) -> bool {
        match self.kind {
            TyKind::Param(p) => pred(p),
            TyKind::Named(_, a) | TyKind::Tuple(a, _) | TyKind::FnPointer(a) => a.iter().any(|t| t.contains_param(pred)),
            TyKind::Array(e, _) | TyKind::Pointer(e) => e.contains_param(pred),
            _ => false,
        }
    }

    /// C# source form with unqualified names.
    pub fn display(self) -> String {
        let suffix = if self.ann == Ann::Nullable && self.kind != TyKind::Null { "?" } else { "" };
        let list = |items: &[Ty]| items.iter().map(|t| t.display()).collect::<Vec<_>>().join(", ");
        match self.kind {
            TyKind::Error => "?".into(),
            TyKind::Null => "<null>".into(),
            TyKind::Default => "default".into(),
            TyKind::Typeless => "?".into(),
            TyKind::Dynamic => format!("dynamic{suffix}"),
            TyKind::Param(p) => format!("{}{suffix}", p.name),
            TyKind::Pointer(t) => format!("{}*", t.display()),
            TyKind::FnPointer(a) => format!("delegate*<{}>", list(a)),
            TyKind::Array(e, rank) => {
                // `int[][,]` lists the outer rank first.
                let mut ranks = format!("[{}]", ",".repeat(rank as usize - 1));
                let mut element = e;
                while let TyKind::Array(inner, r) = element.kind {
                    if element.ann == Ann::Nullable {
                        break;
                    }
                    ranks.push_str(&format!("[{}]", ",".repeat(r as usize - 1)));
                    element = inner;
                }
                format!("{}{ranks}{suffix}", element.display())
            }
            TyKind::Tuple(elements, names) => {
                let parts: Vec<String> = elements
                    .iter()
                    .enumerate()
                    .map(|(i, t)| match names.get(i).copied().flatten() {
                        Some(n) => format!("{} {n}", t.display()),
                        None => t.display(),
                    })
                    .collect();
                format!("({})", parts.join(", "))
            }
            TyKind::Named(d, args) => {
                if let Some(inner) = self.nullable_underlying() {
                    return format!("{}?", inner.display());
                }
                if let Some(keyword) = d.special.keyword() {
                    return format!("{keyword}{suffix}");
                }
                let own = args.len().saturating_sub(args.len().min(d.arity));
                let prefix = match d.container {
                    Some(c) => format!("{}.", Ty::named(c, &args[..own]).display()),
                    None => String::new(),
                };
                if d.arity == 0 { format!("{prefix}{}{suffix}", d.name) } else { format!("{prefix}{}<{}>{suffix}", d.name, list(&args[own..])) }
            }
        }
    }
}

/// Leaks a slice; empty slices are free.
pub fn leak<T: Clone>(items: &[T]) -> &'static [T] {
    if items.is_empty() { &[] } else { Box::leak(items.to_vec().into_boxed_slice()) }
}
