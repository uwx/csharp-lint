//! Append-only arena whose allocations are dropped with it.

use super::bind::Local;
use super::symbol::{Assembly, Attr, Const, Member, MemberTable, Param, TypeParam, TypeParamRef, TypeSymbol};
use super::ty::{Ty, TyData};
use super::world::{Project, World};
use cslint_syntax::SourceFile;
use elsa::sync::FrozenVec;
use std::sync::atomic::{AtomicUsize, Ordering};

const SHARDS: usize = 8;

static NEXT_SHARD: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static SHARD: usize = NEXT_SHARD.fetch_add(1, Ordering::Relaxed) % SHARDS;
}
fn shard() -> usize {
    SHARD.with(|s| *s)
}

/// Safe to share between threads; entries are dropped when the arena is dropped.
pub struct Bump<'a> {
    worlds: [FrozenVec<Box<World<'a>>>; SHARDS],
    projects: [FrozenVec<Box<Project<'a>>>; SHARDS],
    assemblies: [FrozenVec<Box<Assembly<'a>>>; SHARDS],
    types: [FrozenVec<Box<TypeSymbol<'a>>>; SHARDS],
    type_params: [FrozenVec<Box<TypeParam<'a>>>; SHARDS],
    members: [FrozenVec<Box<Member<'a>>>; SHARDS],
    locals: [FrozenVec<Box<Local<'a>>>; SHARDS],
    member_tables: [FrozenVec<Box<MemberTable<'a>>>; SHARDS],
    ty_data: [FrozenVec<Box<TyData<'a>>>; SHARDS],
    source_files: [FrozenVec<Box<SourceFile>>; SHARDS],
    consts: [FrozenVec<Box<Const>>; SHARDS],
    strings: [FrozenVec<Box<str>>; SHARDS],
    ty_slices: [FrozenVec<Box<[Ty<'a>]>>; SHARDS],
    param_slices: [FrozenVec<Box<[Param<'a>]>>; SHARDS],
    attr_slices: [FrozenVec<Box<[Attr<'a>]>>; SHARDS],
    type_param_slices: [FrozenVec<Box<[TypeParamRef<'a>]>>; SHARDS],
    opt_str_slices: [FrozenVec<Box<[Option<&'a str>]>>; SHARDS],
    u8_slices: [FrozenVec<Box<[u8]>>; SHARDS],
}

impl<'a> Bump<'a> {
    pub fn new() -> Self {
        Self {
            worlds: std::array::from_fn(|_| FrozenVec::new()),
            projects: std::array::from_fn(|_| FrozenVec::new()),
            assemblies: std::array::from_fn(|_| FrozenVec::new()),
            types: std::array::from_fn(|_| FrozenVec::new()),
            type_params: std::array::from_fn(|_| FrozenVec::new()),
            members: std::array::from_fn(|_| FrozenVec::new()),
            locals: std::array::from_fn(|_| FrozenVec::new()),
            member_tables: std::array::from_fn(|_| FrozenVec::new()),
            ty_data: std::array::from_fn(|_| FrozenVec::new()),
            source_files: std::array::from_fn(|_| FrozenVec::new()),
            consts: std::array::from_fn(|_| FrozenVec::new()),
            strings: std::array::from_fn(|_| FrozenVec::new()),
            ty_slices: std::array::from_fn(|_| FrozenVec::new()),
            param_slices: std::array::from_fn(|_| FrozenVec::new()),
            attr_slices: std::array::from_fn(|_| FrozenVec::new()),
            type_param_slices: std::array::from_fn(|_| FrozenVec::new()),
            opt_str_slices: std::array::from_fn(|_| FrozenVec::new()),
            u8_slices: std::array::from_fn(|_| FrozenVec::new()),
        }
    }

    pub fn alloc<T: Alloc<'a>>(&'a self, value: T) -> &'a T {
        T::alloc_in(value, self)
    }

    pub fn alloc_slice<T: SliceAlloc<'a>>(&'a self, items: &[T]) -> &'a [T] {
        T::alloc_slice_in(items, self)
    }

    pub fn alloc_slice_copy<T: Copy + SliceAlloc<'a>>(&'a self, items: &[T]) -> &'a [T] {
        T::alloc_slice_in(items, self)
    }

    pub fn alloc_str(&'a self, value: &str) -> &'a str {
        self.strings[shard()].push_get(value.into())
    }
}

impl Default for Bump<'_> {
    fn default() -> Self {
        Self::new()
    }
}

pub trait Alloc<'a>: Sized {
    fn alloc_in(self, arena: &'a Bump<'a>) -> &'a Self;
}

macro_rules! alloc_impl {
    ($field:ident, $ty:ty) => {
        impl<'a> Alloc<'a> for $ty {
            fn alloc_in(self, arena: &'a Bump<'a>) -> &'a Self {
                arena.$field[shard()].push_get(Box::new(self))
            }
        }
    };
}

alloc_impl!(worlds, World<'a>);
alloc_impl!(projects, Project<'a>);
alloc_impl!(assemblies, Assembly<'a>);
alloc_impl!(types, TypeSymbol<'a>);
alloc_impl!(type_params, TypeParam<'a>);
alloc_impl!(members, Member<'a>);
alloc_impl!(locals, Local<'a>);
alloc_impl!(member_tables, MemberTable<'a>);
alloc_impl!(ty_data, TyData<'a>);
alloc_impl!(source_files, SourceFile);
alloc_impl!(consts, Const);

pub trait SliceAlloc<'a>: Clone {
    fn alloc_slice_in(items: &[Self], arena: &'a Bump<'a>) -> &'a [Self];
}

macro_rules! slice_impl {
    ($field:ident, $ty:ty) => {
        impl<'a> SliceAlloc<'a> for $ty {
            fn alloc_slice_in(items: &[Self], arena: &'a Bump<'a>) -> &'a [Self] {
                if items.is_empty() { &[] } else { arena.$field[shard()].push_get(items.to_vec().into_boxed_slice()) }
            }
        }
    };
}

slice_impl!(ty_slices, Ty<'a>);
slice_impl!(param_slices, Param<'a>);
slice_impl!(attr_slices, Attr<'a>);
slice_impl!(type_param_slices, TypeParamRef<'a>);
slice_impl!(opt_str_slices, Option<&'a str>);
slice_impl!(u8_slices, u8);
