//! Types allocated in the analysis arena.

use super::symbol::{Special, TypeParamRef, TypeRef};
use crate::arena::{Bump, SliceAlloc};
use std::hash::Hash;

/// Nullable-reference annotation of a type use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ann {
    /// Declared where nullable annotations are disabled.
    Oblivious,
    NotNull,
    Nullable,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum TyKind<'a> {
    /// Could not be resolved; converts to and from everything so one failure stays silent.
    Error,
    Named(TypeRef<'a>, &'a [Ty<'a>]),
    Array(Ty<'a>, u8),
    Pointer(Ty<'a>),
    FnPointer(&'a [Ty<'a>]),
    Param(TypeParamRef<'a>),
    /// Element types and names.
    Tuple(&'a [Ty<'a>], &'a [Option<&'a str>]),
    Dynamic,
    /// Typeless `null`.
    Null,
    /// Typeless `default`.
    Default,
    /// An expression that only has a type once a target is known: lambdas, method groups, `new()`,
    /// collection expressions, `throw`.
    Typeless,
}

pub struct TyData<'a> {
    pub kind: TyKind<'a>,
    pub ann: Ann,
    pub bare: std::sync::OnceLock<Ty<'a>>,
}

#[derive(Clone, Copy)]
pub struct Ty<'a>(&'a TyData<'a>);

impl PartialEq for Ty<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}
impl Eq for Ty<'_> {}
impl std::hash::Hash for Ty<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.0 as *const TyData<'_> as usize).hash(state);
    }
}

impl<'a> std::ops::Deref for Ty<'a> {
    type Target = TyData<'a>;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl std::fmt::Debug for Ty<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.display())
    }
}

impl<'a> Ty<'a> {
    pub(crate) fn from_data(data: &'a TyData<'a>) -> Ty<'a> {
        Ty(data)
    }

    pub fn new(world: &'a super::world::World<'a>, kind: TyKind<'a>, ann: Ann) -> Ty<'a> {
        world.intern(kind, ann)
    }

    pub fn error(world: &'a super::world::World<'a>) -> Ty<'a> {
        world.intern(TyKind::Error, Ann::Oblivious)
    }

    pub fn typeless(world: &'a super::world::World<'a>) -> Ty<'a> {
        world.intern(TyKind::Typeless, Ann::Oblivious)
    }

    pub fn null(world: &'a super::world::World<'a>) -> Ty<'a> {
        world.intern(TyKind::Null, Ann::Nullable)
    }

    pub fn named(world: &'a super::world::World<'a>, def: TypeRef<'a>, args: &[Ty<'a>]) -> Ty<'a> {
        world.intern_named(def, args, Ann::Oblivious)
    }

    pub fn array(world: &'a super::world::World<'a>, element: Ty<'a>, rank: u8) -> Ty<'a> {
        world.intern(TyKind::Array(element, rank), Ann::Oblivious)
    }

    pub fn pointer(world: &'a super::world::World<'a>, target: Ty<'a>) -> Ty<'a> {
        world.intern(TyKind::Pointer(target), Ann::Oblivious)
    }

    pub fn param(world: &'a super::world::World<'a>, param: TypeParamRef<'a>) -> Ty<'a> {
        world.intern(TyKind::Param(param), Ann::Oblivious)
    }

    pub fn tuple(world: &'a super::world::World<'a>, elements: &[Ty<'a>], names: &[Option<&'a str>]) -> Ty<'a> {
        let elements = alloc_slice(world.arena, elements);
        let names = alloc_slice(world.arena, names);
        world.intern(TyKind::Tuple(elements, names), Ann::Oblivious)
    }

    pub fn with_ann(self, world: &'a super::world::World<'a>, ann: Ann) -> Ty<'a> {
        if self.ann == ann { self } else { world.intern(self.kind, ann) }
    }

    /// The type without nullable annotations and tuple names, for identity comparisons.
    pub fn bare(self, world: &'a super::world::World<'a>) -> Ty<'a> {
        *self.0.bare.get_or_init(|| {
            let kind = match self.kind {
                TyKind::Named(d, args) if !args.is_empty() => {
                    TyKind::Named(d, alloc_slice(world.arena, &args.iter().map(|a| a.bare(world)).collect::<Vec<_>>()))
                }
                TyKind::Array(e, r) => TyKind::Array(e.bare(world), r),
                TyKind::Pointer(e) => TyKind::Pointer(e.bare(world)),
                TyKind::FnPointer(a) => TyKind::FnPointer(alloc_slice(world.arena, &a.iter().map(|a| a.bare(world)).collect::<Vec<_>>())),
                TyKind::Tuple(e, _) => TyKind::Tuple(alloc_slice(world.arena, &e.iter().map(|a| a.bare(world)).collect::<Vec<_>>()), &[]),
                k => k,
            };
            world.intern(kind, Ann::Oblivious)
        })
    }

    /// Identity ignoring nullable annotations and tuple names.
    pub fn same(self, other: Ty<'a>) -> bool {
        if self == other {
            return true;
        }
        match (self.kind, other.kind) {
            (TyKind::Named(a, aa), TyKind::Named(b, bb)) => a == b && aa.len() == bb.len() && aa.iter().zip(bb).all(|(x, y)| x.same(*y)),
            (TyKind::Array(a, r), TyKind::Array(b, s)) => r == s && a.same(b),
            (TyKind::Pointer(a), TyKind::Pointer(b)) => a.same(b),
            (TyKind::FnPointer(a), TyKind::FnPointer(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same(*y)),
            (TyKind::Param(a), TyKind::Param(b)) => a == b,
            (TyKind::Tuple(a, _), TyKind::Tuple(b, _)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same(*y)),
            (TyKind::Error, TyKind::Error)
            | (TyKind::Dynamic, TyKind::Dynamic)
            | (TyKind::Null, TyKind::Null)
            | (TyKind::Default, TyKind::Default)
            | (TyKind::Typeless, TyKind::Typeless) => true,
            _ => false,
        }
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

    pub fn def(self) -> Option<TypeRef<'a>> {
        match self.kind {
            TyKind::Named(d, _) => Some(d),
            _ => None,
        }
    }

    pub fn args(self) -> &'a [Ty<'a>] {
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
    pub fn nullable_underlying(self) -> Option<Ty<'a>> {
        match self.kind {
            TyKind::Named(d, [t]) if d.special == Special::Nullable => Some(*t),
            _ => None,
        }
    }

    pub fn strip_nullable(self) -> Ty<'a> {
        self.nullable_underlying().unwrap_or(self)
    }

    pub fn element(self) -> Option<Ty<'a>> {
        match self.kind {
            TyKind::Array(e, _) => Some(e),
            _ => None,
        }
    }

    pub fn tuple_elements(self) -> Option<&'a [Ty<'a>]> {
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
    pub fn substitute(self, world: &'a super::world::World<'a>, f: &dyn Fn(TypeParamRef<'a>) -> Option<Ty<'a>>) -> Ty<'a> {
        let map = |items: &'a [Ty<'a>]| -> Option<Vec<Ty<'a>>> {
            let mapped: Vec<Ty<'a>> = items.iter().map(|a| a.substitute(world, f)).collect();
            (mapped != items).then_some(mapped)
        };
        match self.kind {
            TyKind::Param(p) => match f(p) {
                Some(t) if self.ann == Ann::Nullable && (t.is_reference_type() || t.is_type_param() && !t.is_value_type()) => t.with_ann(world, Ann::Nullable),
                Some(t) => t,
                None => self,
            },
            TyKind::Named(d, args) => map(args).map_or(self, |a| world.intern_named(d, &a, self.ann)),
            TyKind::Array(e, r) => Ty::new(world, TyKind::Array(e.substitute(world, f), r), self.ann),
            TyKind::Pointer(e) => Ty::new(world, TyKind::Pointer(e.substitute(world, f)), self.ann),
            TyKind::Tuple(e, n) => map(e).map_or(self, |a| Ty::tuple(world, &a, n).with_ann(world, self.ann)),
            TyKind::FnPointer(a) => map(a).map_or(self, |a| Ty::new(world, TyKind::FnPointer(alloc_slice(world.arena, &a)), self.ann)),
            _ => self,
        }
    }

    pub fn contains_param(self, pred: &dyn Fn(TypeParamRef<'a>) -> bool) -> bool {
        match self.kind {
            TyKind::Param(p) => pred(p),
            TyKind::Named(_, a) | TyKind::Tuple(a, _) | TyKind::FnPointer(a) => a.iter().any(|t| t.contains_param(pred)),
            TyKind::Array(e, _) | TyKind::Pointer(e) => e.contains_param(pred),
            _ => false,
        }
    }

    /// C# source form with unqualified names.
    pub fn display(self) -> String {
        display_kind(self.kind, self.ann)
    }
}

fn display_kind(kind: TyKind<'_>, ann: Ann) -> String {
    let suffix = if ann == Ann::Nullable && kind != TyKind::Null { "?" } else { "" };
    let list = |items: &[Ty<'_>]| items.iter().map(|t| t.display()).collect::<Vec<_>>().join(", ");
    match kind {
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
            if let TyKind::Named(inner_def, [inner]) = kind {
                if inner_def.special == Special::Nullable {
                    return format!("{}?", inner.display());
                }
            }
            if let Some(keyword) = d.special.keyword() {
                return format!("{keyword}{suffix}");
            }
            let own = args.len().saturating_sub(args.len().min(d.arity));
            let prefix = match d.container {
                Some(c) => format!("{}.", display_kind(TyKind::Named(c, &args[..own]), Ann::Oblivious)),
                None => String::new(),
            };
            if d.arity == 0 { format!("{prefix}{}{suffix}", d.name) } else { format!("{prefix}{}<{}>{suffix}", d.name, list(&args[own..])) }
        }
    }
}

/// Copies a slice into the arena; empty slices are free.
pub fn alloc_slice<'a, T: SliceAlloc<'a>>(arena: &'a Bump<'a>, items: &[T]) -> &'a [T] {
    T::alloc_slice_in(items, arena)
}
