//! ECMA-335 metadata reader. Only tables and heaps are decoded, lazily per type; IL is never read.

use super::symbol::*;
use super::ty::{Ann, Ty, TyKind, alloc_slice};
use super::world::World;
use crate::arena::Bump;
use anyhow::{Context, Result, bail};
use rustc_hash::FxHashMap;
use std::path::Path;
use std::sync::OnceLock;

const TYPE_REF: usize = 0x01;
const TYPE_DEF: usize = 0x02;
const FIELD: usize = 0x04;
const METHOD: usize = 0x06;
const PARAM: usize = 0x08;
const INTERFACE_IMPL: usize = 0x09;
const MEMBER_REF: usize = 0x0a;
const CONSTANT: usize = 0x0b;
const CUSTOM_ATTRIBUTE: usize = 0x0c;
const EVENT_MAP: usize = 0x12;
const EVENT: usize = 0x14;
const PROPERTY_MAP: usize = 0x15;
const PROPERTY: usize = 0x17;
const METHOD_SEMANTICS: usize = 0x18;
const METHOD_IMPL: usize = 0x19;
const MODULE_REF: usize = 0x1a;
const TYPE_SPEC: usize = 0x1b;
const ASSEMBLY: usize = 0x20;
const ASSEMBLY_REF: usize = 0x23;
const NESTED_CLASS: usize = 0x29;
const GENERIC_PARAM: usize = 0x2a;
const GENERIC_PARAM_CONSTRAINT: usize = 0x2c;

#[derive(Clone, Copy)]
enum Col {
    U16,
    U32,
    Str,
    Guid,
    Blob,
    Table(usize),
    Coded(u8, &'static [usize]),
}
use Col::{Blob, Coded, Guid, Str, Table, U16, U32};

const NO: usize = usize::MAX;
const TYPE_DEF_OR_REF: Col = Coded(2, &[TYPE_DEF, TYPE_REF, TYPE_SPEC]);
const HAS_CONSTANT: Col = Coded(2, &[FIELD, PARAM, PROPERTY]);
const HAS_CUSTOM_ATTRIBUTE: Col = Coded(
    5,
    &[
        METHOD,
        FIELD,
        TYPE_REF,
        TYPE_DEF,
        PARAM,
        INTERFACE_IMPL,
        MEMBER_REF,
        0x00,
        0x0e,
        PROPERTY,
        EVENT,
        0x11,
        MODULE_REF,
        TYPE_SPEC,
        ASSEMBLY,
        ASSEMBLY_REF,
        0x26,
        0x27,
        0x28,
        GENERIC_PARAM,
        GENERIC_PARAM_CONSTRAINT,
        0x2b,
    ],
);
const HAS_SEMANTICS: Col = Coded(1, &[EVENT, PROPERTY]);
const METHOD_DEF_OR_REF: Col = Coded(1, &[METHOD, MEMBER_REF]);
const TYPE_OR_METHOD_DEF: Col = Coded(1, &[TYPE_DEF, METHOD]);

const SCHEMA: [&[Col]; 0x2d] = [
    &[U16, Str, Guid, Guid, Guid],
    &[Coded(2, &[0x00, MODULE_REF, ASSEMBLY_REF, TYPE_REF]), Str, Str],
    &[U32, Str, Str, TYPE_DEF_OR_REF, Table(FIELD), Table(METHOD)],
    &[Table(FIELD)],
    &[U16, Str, Blob],
    &[Table(METHOD)],
    &[U32, U16, U16, Str, Blob, Table(PARAM)],
    &[Table(PARAM)],
    &[U16, U16, Str],
    &[Table(TYPE_DEF), TYPE_DEF_OR_REF],
    &[Coded(3, &[TYPE_DEF, TYPE_REF, MODULE_REF, METHOD, TYPE_SPEC]), Str, Blob],
    &[U16, HAS_CONSTANT, Blob],
    &[HAS_CUSTOM_ATTRIBUTE, Coded(3, &[NO, NO, METHOD, MEMBER_REF, NO]), Blob],
    &[Coded(1, &[FIELD, PARAM]), Blob],
    &[U16, Coded(2, &[TYPE_DEF, METHOD, ASSEMBLY]), Blob],
    &[U16, U32, Table(TYPE_DEF)],
    &[U32, Table(FIELD)],
    &[Blob],
    &[Table(TYPE_DEF), Table(EVENT)],
    &[Table(EVENT)],
    &[U16, Str, TYPE_DEF_OR_REF],
    &[Table(TYPE_DEF), Table(PROPERTY)],
    &[Table(PROPERTY)],
    &[U16, Str, Blob],
    &[U16, Table(METHOD), HAS_SEMANTICS],
    &[Table(TYPE_DEF), METHOD_DEF_OR_REF, METHOD_DEF_OR_REF],
    &[Str],
    &[Blob],
    &[U16, Coded(1, &[FIELD, METHOD]), Str, Table(MODULE_REF)],
    &[U32, Table(FIELD)],
    &[U32, U32],
    &[U32],
    &[U32, U16, U16, U16, U16, U32, Blob, Str, Str],
    &[U32],
    &[U32, U32, U32],
    &[U16, U16, U16, U16, U32, Blob, Str, Str, Blob],
    &[U32, Table(ASSEMBLY_REF)],
    &[U32, U32, U32, Table(ASSEMBLY_REF)],
    &[U32, Str, Blob],
    &[U32, U32, Str, Str, Coded(2, &[0x26, ASSEMBLY_REF, 0x27])],
    &[U32, U32, Str, Coded(2, &[0x26, ASSEMBLY_REF, 0x27])],
    &[Table(TYPE_DEF), Table(TYPE_DEF)],
    &[U16, U16, TYPE_OR_METHOD_DEF, Str],
    &[METHOD_DEF_OR_REF, Blob],
    &[Table(GENERIC_PARAM), TYPE_DEF_OR_REF],
];

#[derive(Default, Clone)]
struct TableInfo {
    rows: u32,
    offset: usize,
    row_size: usize,
    /// `(offset, size)` of each column.
    columns: Vec<(usize, usize)>,
}

pub struct Module<'a> {
    data: &'a [u8],
    strings: (usize, usize),
    blobs: (usize, usize),
    tables: Vec<TableInfo>,
    arena: &'a Bump<'a>,
    world: &'a World<'a>,
    /// Type symbols by TypeDef row (1-based; slot 0 unused).
    types: OnceLock<Vec<Option<TypeRef<'a>>>>,
    refs: OnceLock<Vec<OnceLock<Option<TypeRef<'a>>>>>,
    /// Type parameters by owner token (`TypeOrMethodDef` coded value).
    params: OnceLock<FxHashMap<u32, Vec<TypeParamRef<'a>>>>,
}

fn u16_at(d: &[u8], o: usize) -> u32 {
    d.get(o..o + 2).map_or(0, |b| u32::from(u16::from_le_bytes([b[0], b[1]])))
}
fn u32_at(d: &[u8], o: usize) -> u32 {
    d.get(o..o + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> u8 {
        let b = self.data.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        b
    }
    fn done(&self) -> bool {
        self.pos >= self.data.len()
    }
    fn compressed(&mut self) -> u32 {
        let b = u32::from(self.u8());
        if b & 0x80 == 0 {
            b
        } else if b & 0x40 == 0 {
            (b & 0x3f) << 8 | u32::from(self.u8())
        } else {
            (b & 0x1f) << 24 | u32::from(self.u8()) << 16 | u32::from(self.u8()) << 8 | u32::from(self.u8())
        }
    }
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        let slice = self.data.get(self.pos..self.pos + n).unwrap_or(&[]);
        self.pos += n;
        slice
    }
    /// `SerString`: length-prefixed UTF-8 or 0xFF for null.
    fn string(&mut self) -> Option<&'a str> {
        if self.data.get(self.pos) == Some(&0xff) {
            self.pos += 1;
            return None;
        }
        let len = self.compressed() as usize;
        std::str::from_utf8(self.bytes(len)).ok()
    }
}

/// Reads an assembly from disk. Returns `None` for native images.
pub fn load<'a>(arena: &'a Bump<'a>, path: &Path, world: &'a World<'a>) -> Result<&'a Assembly<'a>> {
    let data: &'a [u8] = arena.alloc_slice_copy(&std::fs::read(path)?);
    let module = Module::parse(arena, world, data).with_context(|| format!("{}", path.display()))?;
    let row = 1;
    let (name, version) = if module.tables[ASSEMBLY].rows > 0 {
        let v = |c| module.get(ASSEMBLY, row, c) as u16;
        (module.str(ASSEMBLY, row, 7).to_string(), (v(1), v(2), v(3), v(4)))
    } else {
        (path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string(), (0, 0, 0, 0))
    };
    Ok(arena.alloc(Assembly {
        arena,
        world,
        name,
        version,
        module: Some(module),
        friends: OnceLock::new(),
        types: OnceLock::new(),
        attributes: OnceLock::new(),
        project: OnceLock::new(),
    }))
}

impl<'a> Assembly<'a> {
    /// Assemblies named by this assembly's AssemblyRef table.
    pub fn references(&'a self) -> Vec<AssemblyReference> {
        self.module.as_ref().map_or_else(Vec::new, |m| m.assembly_references())
    }

    /// Full public key of the assembly, empty when it is not strong-named.
    pub fn public_key(&'a self) -> &'a [u8] {
        self.module.as_ref().map_or(&[], |m| m.public_key())
    }

    /// Name of the manifest module, when metadata has one.
    pub fn module_name(&self) -> Option<&'a str> {
        self.module.as_ref().and_then(Module::module_name)
    }
}

impl<'a> Module<'a> {
    fn assembly_references(&self) -> Vec<AssemblyReference> {
        (1..=self.rows(ASSEMBLY_REF))
            .map(|row| {
                let v = |c| self.get(ASSEMBLY_REF, row, c) as u16;
                AssemblyReference {
                    name: self.str(ASSEMBLY_REF, row, 6).to_string(),
                    version: (v(0), v(1), v(2), v(3)),
                    culture: self.str(ASSEMBLY_REF, row, 7).to_string(),
                    key: self.blob(self.get(ASSEMBLY_REF, row, 5)).data.to_vec(),
                }
            })
            .collect()
    }

    fn public_key(&'a self) -> &'a [u8] {
        if self.rows(ASSEMBLY) == 0 {
            return &[];
        }
        self.blob(self.get(ASSEMBLY, 1, 6)).data
    }

    fn module_name(&self) -> Option<&'a str> {
        (self.rows(0) > 0).then(|| self.str(0, 1, 1)).filter(|n| !n.is_empty())
    }

    /// Whether the assembly itself contains a top-level type.
    pub fn defines(&self, namespace: &str, name: &str, arity: usize) -> bool {
        let full = if arity == 0 { name.to_string() } else { format!("{name}`{arity}") };
        (1..=self.tables[TYPE_DEF].rows).any(|row| {
            // Only what callers can see; an assembly may carry its own internal stand-in for a type the framework lacks.
            self.str(TYPE_DEF, row, 1) == full && self.str(TYPE_DEF, row, 2) == namespace && self.get(TYPE_DEF, row, 0) & 7 == 1
        })
    }

    fn parse(arena: &'a Bump<'a>, world: &'a World<'a>, data: &'a [u8]) -> Result<Module<'a>> {
        let pe = u32_at(data, 0x3c) as usize;
        if data.get(pe..pe + 4) != Some(b"PE\0\0") {
            bail!("not a PE file");
        }
        let sections = u16_at(data, pe + 6) as usize;
        let optional_size = u16_at(data, pe + 20) as usize;
        let optional = pe + 24;
        let directories = optional + if u16_at(data, optional) == 0x20b { 112 } else { 96 };
        let cli_rva = u32_at(data, directories + 14 * 8);
        if cli_rva == 0 {
            bail!("no CLI header");
        }
        let to_offset = |rva: u32| -> usize {
            (0..sections)
                .map(|i| optional + optional_size + i * 40)
                .find_map(|s| {
                    let (size, addr, raw_size, raw) = (u32_at(data, s + 8), u32_at(data, s + 12), u32_at(data, s + 16), u32_at(data, s + 20));
                    (rva >= addr && rva < addr + size.max(raw_size)).then(|| (rva - addr + raw) as usize)
                })
                .unwrap_or(0)
        };
        let root = to_offset(u32_at(data, to_offset(cli_rva) + 8));
        if u32_at(data, root) != 0x424a_5342 {
            bail!("bad metadata signature");
        }
        let version_len = u32_at(data, root + 12) as usize;
        let streams = u16_at(data, root + 16 + version_len + 2);
        let mut at = root + 16 + version_len + 4;
        let (mut strings, mut blobs, mut tables_at) = ((0, 0), (0, 0), 0);
        for _ in 0..streams {
            let (offset, size) = (root + u32_at(data, at) as usize, u32_at(data, at + 4) as usize);
            let name_end = data[at + 8..].iter().position(|&b| b == 0).unwrap_or(0);
            match &data[at + 8..at + 8 + name_end] {
                b"#Strings" => strings = (offset, size),
                b"#Blob" => blobs = (offset, size),
                b"#~" | b"#-" => tables_at = offset,
                _ => {}
            }
            at += 8 + (name_end + 4) / 4 * 4;
        }
        let heap_sizes = data.get(tables_at + 6).copied().unwrap_or(0);
        let valid = u64::from(u32_at(data, tables_at + 8)) | u64::from(u32_at(data, tables_at + 12)) << 32;
        let mut tables = vec![TableInfo::default(); 64];
        let mut at = tables_at + 24;
        for (i, table) in tables.iter_mut().enumerate() {
            if valid >> i & 1 == 1 {
                table.rows = u32_at(data, at);
                at += 4;
            }
        }
        if heap_sizes & 0x40 != 0 {
            at += 4;
        }
        let rows: Vec<u32> = tables.iter().map(|t| t.rows).collect();
        for (i, schema) in SCHEMA.iter().enumerate() {
            let mut size = 0;
            for column in *schema {
                let width = match column {
                    U16 => 2,
                    U32 => 4,
                    Str => 2 + 2 * usize::from(heap_sizes & 1 != 0),
                    Guid => 2 + 2 * usize::from(heap_sizes & 2 != 0),
                    Blob => 2 + 2 * usize::from(heap_sizes & 4 != 0),
                    Table(t) => 2 + 2 * usize::from(rows[*t] > 0xffff),
                    Coded(bits, targets) => {
                        let max = targets.iter().filter(|t| **t != NO).map(|t| rows[*t]).max().unwrap_or(0);
                        2 + 2 * usize::from(max >= 1 << (16 - bits))
                    }
                };
                tables[i].columns.push((size, width));
                size += width;
            }
            tables[i].offset = at;
            tables[i].row_size = size;
            at += size * rows[i] as usize;
        }
        Ok(Module { data, strings, blobs, tables, arena, world, types: OnceLock::new(), refs: OnceLock::new(), params: OnceLock::new() })
    }

    /// Column value of a 1-based row.
    fn get(&self, table: usize, row: u32, column: usize) -> u32 {
        let t = &self.tables[table];
        if row == 0 || row > t.rows {
            return 0;
        }
        let (offset, width) = t.columns[column];
        let at = t.offset + (row as usize - 1) * t.row_size + offset;
        if width == 2 { u16_at(self.data, at) } else { u32_at(self.data, at) }
    }

    fn string_at(&self, offset: u32) -> &'a str {
        let start = self.strings.0 + offset as usize;
        let rest = self.data.get(start..self.strings.0 + self.strings.1).unwrap_or(&[]);
        let end = rest.iter().position(|&b| b == 0).unwrap_or(0);
        std::str::from_utf8(&rest[..end]).unwrap_or("")
    }

    fn str(&self, table: usize, row: u32, column: usize) -> &'a str {
        self.string_at(self.get(table, row, column))
    }

    fn blob(&self, offset: u32) -> Reader<'_> {
        let mut r = Reader { data: self.data, pos: self.blobs.0 + offset as usize };
        let len = r.compressed() as usize;
        Reader { data: self.data.get(r.pos..r.pos + len).unwrap_or(&[]), pos: 0 }
    }

    fn rows(&self, table: usize) -> u32 {
        self.tables[table].rows
    }

    /// Row range `[start, end)` a parent row owns through a list column.
    fn list(&self, table: usize, row: u32, column: usize, child: usize) -> std::ops::Range<u32> {
        let start = self.get(table, row, column);
        let end = if row < self.rows(table) { self.get(table, row + 1, column) } else { self.rows(child) + 1 };
        start..end.max(start)
    }

    /// Rows of a sorted table whose `column` equals `key`.
    fn equal_range(&self, table: usize, column: usize, key: u32) -> std::ops::Range<u32> {
        let bound = |pred: &dyn Fn(u32) -> bool| {
            let (mut lo, mut hi) = (1, self.rows(table) + 1);
            while lo < hi {
                let mid = (lo + hi) / 2;
                if pred(self.get(table, mid, column)) { lo = mid + 1 } else { hi = mid }
            }
            lo
        };
        bound(&|v| v < key)..bound(&|v| v <= key)
    }

    // ---- symbols ----

    /// Creates the type symbols of this module. Members stay lazy.
    pub(super) fn declare(&'a self, assembly: &'a Assembly<'a>, _world: &'a World<'a>) {
        let count = self.rows(TYPE_DEF);
        let mut container = vec![0u32; count as usize + 1];
        for row in 1..=self.rows(NESTED_CLASS) {
            container[self.get(NESTED_CLASS, row, 0) as usize] = self.get(NESTED_CLASS, row, 1);
        }
        let mut params: FxHashMap<u32, Vec<TypeParamRef<'a>>> = FxHashMap::default();
        for row in 1..=self.rows(GENERIC_PARAM) {
            let owner = self.get(GENERIC_PARAM, row, 2);
            let flags = self.get(GENERIC_PARAM, row, 1);
            let variance = match flags & 3 {
                1 => Flags::OUT,
                2 => Flags::IN,
                _ => Flags::default(),
            };
            params.entry(owner).or_default().push(self.arena.alloc(TypeParam {
                name: self.str(GENERIC_PARAM, row, 3),
                ordinal: self.get(GENERIC_PARAM, row, 0) as usize,
                of_method: owner & 1 == 1,
                variance,
                decl: None,
                constraints: OnceLock::new(),
            }));
        }
        let mut types: Vec<Option<TypeRef<'a>>> = vec![None; count as usize + 1];
        let mut nested: Vec<Vec<TypeRef<'a>>> = vec![Vec::new(); count as usize + 1];
        let mut top = Vec::new();
        // Containers always precede their nested types in practice; handle any order anyway.
        for row in 1..=count {
            self.declare_type(row, assembly, &container, &params, &mut types, &mut nested, &mut top);
        }
        for (row, children) in nested.into_iter().enumerate() {
            if let Some(t) = types[row] {
                let _ = t.nested.set(children);
            }
        }
        let _ = self.types.set(types);
        let _ = self.params.set(params);
        let _ = self.refs.set((0..=self.rows(TYPE_REF)).map(|_| OnceLock::new()).collect());
        let _ = assembly.types.set(top);
    }

    #[allow(clippy::too_many_arguments)]
    fn declare_type(
        &'a self,
        row: u32,
        assembly: &'a Assembly<'a>,
        container: &[u32],
        params: &FxHashMap<u32, Vec<TypeParamRef<'a>>>,
        types: &mut Vec<Option<TypeRef<'a>>>,
        nested: &mut Vec<Vec<TypeRef<'a>>>,
        top: &mut Vec<TypeRef<'a>>,
    ) -> Option<TypeRef<'a>> {
        if let Some(t) = types[row as usize] {
            return Some(t);
        }
        let outer = match container[row as usize] {
            0 => None,
            c => Some(self.declare_type(c, assembly, container, params, types, nested, top)?),
        };
        let bits = self.get(TYPE_DEF, row, 0);
        let raw_name = self.str(TYPE_DEF, row, 1);
        let (name, _) = raw_name.rsplit_once('`').unwrap_or((raw_name, ""));
        let namespace = outer.map_or(self.str(TYPE_DEF, row, 2), |o| o.namespace);
        let all_params = params.get(&(row << 1)).map_or(&[][..], Vec::as_slice);
        let inherited = outer.map_or(0, |o| o.all_type_params().len());
        let own = alloc_slice(self.arena, all_params.get(inherited..).unwrap_or(&[]));
        let access = match bits & 7 {
            1 | 2 => Access::Public,
            4 => Access::Protected,
            5 | 0 => Access::Internal,
            6 => Access::ProtectedAndInternal,
            7 => Access::ProtectedInternal,
            _ => Access::Private,
        };
        let special = if outer.is_none() { Special::lookup(namespace, name, own.len()) } else { Special::None };
        let base = self.coded_name(self.get(TYPE_DEF, row, 3));
        let kind = if bits & 0x20 != 0 {
            TypeKind::Interface
        } else {
            match base {
                ("System", "Enum") => TypeKind::Enum,
                ("System", "ValueType") if special != Special::Enum => TypeKind::Struct,
                ("System", "MulticastDelegate") => TypeKind::Delegate,
                _ => TypeKind::Class,
            }
        };
        let mut flags = Flags::default();
        match bits & 0x180 {
            0x180 if kind == TypeKind::Class => flags |= Flags::STATIC,
            _ => {
                if bits & 0x80 != 0 {
                    flags |= Flags::ABSTRACT;
                }
                if bits & 0x100 != 0 {
                    flags |= Flags::SEALED;
                }
            }
        }
        for attr in self.attribute_rows(TYPE_DEF, row) {
            match self.attribute_name(attr) {
                "IsReadOnlyAttribute" => flags |= Flags::READONLY,
                "IsByRefLikeAttribute" => flags |= Flags::REF_LIKE,
                "ExtensionAttribute" => flags |= Flags::EXTENSION,
                _ => {}
            }
        }
        let symbol: TypeRef<'a> = self.arena.alloc(TypeSymbol {
            name,
            namespace,
            arity: own.len(),
            kind,
            access,
            flags,
            special,
            container: outer,
            assembly,
            origin: Origin::Metadata(row),
            decls: OnceLock::new(),
            type_params: OnceLock::from(own),
            base: OnceLock::new(),
            interfaces: OnceLock::new(),
            members: OnceLock::new(),
            nested: OnceLock::new(),
            attributes: OnceLock::new(),
            all_interfaces: OnceLock::new(),
        });
        types[row as usize] = Some(symbol);
        match container[row as usize] {
            0 => top.push(symbol),
            c => nested[c as usize].push(symbol),
        }
        Some(symbol)
    }

    /// Fills in type parameter constraints; requires every module of the world to be declared.
    pub(super) fn resolve_constraints(&'a self) {
        let Some(params) = self.params.get() else { return };
        let mut seen: FxHashMap<u32, usize> = FxHashMap::default();
        for row in 1..=self.rows(GENERIC_PARAM) {
            let owner = self.get(GENERIC_PARAM, row, 2);
            let index = seen.entry(owner).or_default();
            let param = params[&owner][*index];
            *index += 1;
            let flags = self.get(GENERIC_PARAM, row, 1);
            let mut c = Constraints {
                class: flags & 4 != 0,
                value: flags & 8 != 0,
                new: flags & 0x10 != 0 && flags & 8 == 0,
                ref_struct: flags & 0x20 != 0,
                ..Constraints::default()
            };
            let context = self.context_of(owner);
            for r in self.equal_range(GENERIC_PARAM_CONSTRAINT, 0, row) {
                let t = self.coded_type(self.get(GENERIC_PARAM_CONSTRAINT, r, 1), &context);
                if t.special() != Special::ValueType {
                    c.types.push(t);
                }
            }
            // A parameter that agrees with its surroundings carries no attribute.
            let around = if owner & 1 == 0 {
                self.nullable_context(TYPE_DEF, owner >> 1)
            } else {
                self.nullable_context_own(METHOD, owner >> 1).unwrap_or_else(|| self.nullable_context(TYPE_DEF, self.owner_of(METHOD, 5, owner >> 1)))
            };
            let explicit = self.attribute_rows(GENERIC_PARAM, row).any(|a| self.attribute_name(a) == "NullableAttribute");
            if !explicit && !c.value {
                match around {
                    Ann::Nullable if c.class => c.class_nullable = true,
                    Ann::NotNull if !c.class => c.not_null = true,
                    _ => {}
                }
            }
            for attr in self.attribute_rows(GENERIC_PARAM, row) {
                match self.attribute_name(attr) {
                    "IsUnmanagedAttribute" => c.unmanaged = true,
                    "NullableAttribute" => match self.nullable_bytes(attr).first() {
                        Some(2) if c.class => c.class_nullable = true,
                        Some(1) if !c.class => c.not_null = true,
                        _ => {}
                    },
                    _ => {}
                }
            }
            let _ = param.constraints.set(c);
        }
    }

    fn context_of(&'a self, owner: u32) -> SigContext<'a> {
        let row = owner >> 1;
        if owner & 1 == 0 {
            return SigContext { types: self.type_scope(row), methods: &[] };
        }
        let type_row = self.owner_of(METHOD, 5, row);
        SigContext { types: self.type_scope(type_row), methods: self.params_of(owner) }
    }

    /// Type parameters visible in a type. Metadata repeats the parameters of containing types on
    /// nested ones; the container's own symbols are used so substitution sees a single identity.
    fn type_scope(&self, row: u32) -> &'a [TypeParamRef<'a>] {
        let symbol = self.types.get().and_then(|t| t.get(row as usize).copied().flatten());
        symbol.map_or(&[], |t| match t.container {
            Some(_) => alloc_slice(self.arena, &t.all_type_params()),
            None => t.type_params.get().copied().unwrap_or(&[]),
        })
    }

    /// The TypeDef row whose field/method list contains `row`.
    fn owner_of(&self, _table: usize, column: usize, row: u32) -> u32 {
        let (mut lo, mut hi) = (1, self.rows(TYPE_DEF) + 1);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.get(TYPE_DEF, mid, column) <= row { lo = mid + 1 } else { hi = mid }
        }
        lo - 1
    }

    fn params_of(&self, owner: u32) -> &[TypeParamRef<'a>] {
        self.params.get().and_then(|p| p.get(&owner)).map_or(&[], Vec::as_slice)
    }

    /// Namespace and name behind a `TypeDefOrRef` without resolving it.
    fn coded_name(&self, coded: u32) -> (&'a str, &'a str) {
        let row = coded >> 2;
        match coded & 3 {
            0 => (self.str(TYPE_DEF, row, 2), self.str(TYPE_DEF, row, 1)),
            1 => (self.str(TYPE_REF, row, 2), self.str(TYPE_REF, row, 1)),
            _ => ("", ""),
        }
    }

    fn resolve_ref(&'a self, row: u32) -> Option<TypeRef<'a>> {
        *self.refs.get()?.get(row as usize)?.get_or_init(|| {
            let scope = self.get(TYPE_REF, row, 0);
            let raw = self.str(TYPE_REF, row, 1);
            let (name, arity) = split_arity(raw);
            match scope & 3 {
                3 => {
                    let outer = self.resolve_ref(scope >> 2)?;
                    outer.nested().iter().copied().find(|t| t.name == name && t.arity == arity)
                }
                2 => {
                    let assembly = self.str(ASSEMBLY_REF, scope >> 2, 6);
                    self.world.resolve(assembly, self.str(TYPE_REF, row, 2), name, arity)
                }
                _ => self.world.resolve("", self.str(TYPE_REF, row, 2), name, arity),
            }
        })
    }

    fn coded_type(&'a self, coded: u32, context: &SigContext<'a>) -> Ty<'a> {
        let row = coded >> 2;
        let def = match coded & 3 {
            0 => self.types.get().and_then(|t| t.get(row as usize).copied().flatten()),
            1 => self.resolve_ref(row),
            _ => {
                let mut r = self.blob(self.get(TYPE_SPEC, row, 0));
                return self.sig_type(&mut r, context);
            }
        };
        def.map_or_else(|| Ty::error(self.world), |d| Ty::named(self.world, d, &[]))
    }

    fn special(&self, special: Special) -> Ty<'a> {
        self.world.special(special)
    }

    fn sig_type(&'a self, r: &mut Reader, context: &SigContext<'a>) -> Ty<'a> {
        use Special as S;
        let simple = |s| self.special(s);
        match r.u8() {
            0x01 => simple(S::Void),
            0x02 => simple(S::Boolean),
            0x03 => simple(S::Char),
            0x04 => simple(S::SByte),
            0x05 => simple(S::Byte),
            0x06 => simple(S::Int16),
            0x07 => simple(S::UInt16),
            0x08 => simple(S::Int32),
            0x09 => simple(S::UInt32),
            0x0a => simple(S::Int64),
            0x0b => simple(S::UInt64),
            0x0c => simple(S::Single),
            0x0d => simple(S::Double),
            0x0e => simple(S::String),
            0x18 => simple(S::IntPtr),
            0x19 => simple(S::UIntPtr),
            0x1c => simple(S::Object),
            0x0f => Ty::pointer(self.world, self.sig_type(r, context)),
            0x10 => self.sig_type(r, context),
            0x11 | 0x12 => {
                let coded = r.compressed();
                self.coded_type(coded, context)
            }
            0x13 => {
                let i = r.compressed() as usize;
                context.types.get(i).map_or_else(|| Ty::error(self.world), |p| Ty::param(self.world, p))
            }
            0x1e => {
                let i = r.compressed() as usize;
                context.methods.get(i).map_or_else(|| Ty::error(self.world), |p| Ty::param(self.world, p))
            }
            0x14 => {
                let element = self.sig_type(r, context);
                let rank = r.compressed();
                for _ in 0..2 {
                    for _ in 0..r.compressed() {
                        r.compressed();
                    }
                }
                Ty::array(self.world, element, rank as u8)
            }
            0x1d => Ty::array(self.world, self.sig_type(r, context), 1),
            0x15 => {
                r.u8();
                let coded = r.compressed();
                let def = self.coded_type(coded, context).def();
                let count = r.compressed();
                let args: Vec<Ty<'a>> = (0..count).map(|_| self.sig_type(r, context)).collect();
                def.map_or_else(|| Ty::error(self.world), |d| Ty::named(self.world, d, &args))
            }
            0x1b => {
                let (_, types) = self.method_sig(r, context);
                Ty::new(self.world, TyKind::FnPointer(alloc_slice(self.arena, &types.iter().map(|t| t.0).collect::<Vec<_>>())), Ann::Oblivious)
            }
            // Custom modifiers, pinned, sentinel.
            0x1f | 0x20 => {
                r.compressed();
                self.sig_type(r, context)
            }
            0x41 | 0x45 => self.sig_type(r, context),
            _ => Ty::error(self.world),
        }
    }

    /// `(type, by_ref, has_in_modifier)` for the return type followed by each parameter.
    fn method_sig(&'a self, r: &mut Reader, context: &SigContext<'a>) -> (bool, Vec<(Ty<'a>, bool, bool)>) {
        let header = r.u8();
        if header & 0x10 != 0 {
            r.compressed();
        }
        let count = r.compressed();
        let mut types = Vec::with_capacity(count as usize + 1);
        for _ in 0..=count {
            let (mut by_ref, mut modifier) = (false, false);
            loop {
                match r.data.get(r.pos) {
                    Some(0x1f | 0x20) => {
                        r.pos += 1;
                        let coded = r.compressed();
                        modifier |= matches!(self.coded_name(coded).1, "InAttribute" | "IsExternalInit");
                    }
                    Some(0x10) => {
                        r.pos += 1;
                        by_ref = true;
                    }
                    Some(0x41) => r.pos += 1,
                    _ => break,
                }
            }
            types.push((self.sig_type(r, context), by_ref, modifier));
        }
        (header & 0x20 != 0, types)
    }

    pub(super) fn base_type(&'a self, _symbol: TypeRef<'a>, row: u32) -> Option<Ty<'a>> {
        let coded = self.get(TYPE_DEF, row, 3);
        if coded >> 2 == 0 {
            return None;
        }
        Some(self.coded_type(coded, &SigContext { types: self.type_scope(row), methods: &[] }))
    }

    pub(super) fn interfaces(&'a self, _symbol: TypeRef<'a>, row: u32) -> &'a [Ty<'a>] {
        let context = SigContext { types: self.type_scope(row), methods: &[] };
        let list: Vec<Ty<'a>> =
            self.equal_range(INTERFACE_IMPL, 0, row).map(|r| self.coded_type(self.get(INTERFACE_IMPL, r, 1), &context)).filter(|t| !t.is_error()).collect();
        alloc_slice(self.arena, &list)
    }

    pub(super) fn members(&'a self, owner: TypeRef<'a>, row: u32) -> Vec<MemberRef<'a>> {
        let type_params = self.type_scope(row);
        let context = SigContext { types: type_params, methods: &[] };
        let type_ann = self.nullable_context(TYPE_DEF, row);
        let mut out: Vec<MemberRef<'a>> = Vec::new();

        // Explicit implementations, by method body row.
        let mut implements: FxHashMap<u32, Ty<'a>> = FxHashMap::default();
        for r in self.equal_range(METHOD_IMPL, 0, row) {
            let (body, declaration) = (self.get(METHOD_IMPL, r, 1), self.get(METHOD_IMPL, r, 2));
            if body & 1 == 0 && declaration & 1 == 1 {
                let parent = self.get(MEMBER_REF, declaration >> 1, 0);
                let coded = match parent & 7 {
                    0 => parent >> 3 << 2,
                    1 => parent >> 3 << 2 | 1,
                    _ => parent >> 3 << 2 | 2,
                };
                implements.insert(body >> 1, self.coded_type(coded, &context));
            } else if body & 1 == 0 {
                implements.insert(body >> 1, self.coded_type(self.owner_of(METHOD, 5, declaration >> 1) << 2, &context));
            }
        }

        for f in self.list(TYPE_DEF, row, 4, FIELD) {
            let bits = self.get(FIELD, f, 0);
            let name = self.str(FIELD, f, 1);
            let access = member_access(bits);
            if access <= Access::ProtectedAndInternal && name != "value__" && owner.kind != TypeKind::Struct {
                continue;
            }
            let mut r = self.blob(self.get(FIELD, f, 2));
            r.u8();
            let mut flags = Flags::default();
            while let Some(0x1f | 0x20) = r.data.get(r.pos) {
                r.pos += 1;
                let coded = r.compressed();
                if self.coded_name(coded).1 == "IsVolatile" {
                    flags |= Flags::VOLATILE;
                }
            }
            if r.data.get(r.pos) == Some(&0x10) {
                r.pos += 1;
                flags |= Flags::REF_RETURN;
            }
            let ty = self.annotate(self.sig_type(&mut r, &context), FIELD, f, type_ann);
            if bits & 0x10 != 0 {
                flags |= Flags::STATIC;
            }
            if bits & 0x20 != 0 {
                flags |= Flags::READONLY;
            }
            if bits & 0x40 != 0 {
                flags |= Flags::CONST;
            }
            let is_enum_member = owner.is_enum() && bits & 0x10 != 0;
            out.push(self.member(owner, name, if is_enum_member { MemberKind::EnumMember } else { MemberKind::Field }, access, flags, ty, f));
        }

        let methods = self.list(TYPE_DEF, row, 5, METHOD);
        let mut accessor_of: FxHashMap<u32, (u32, u32)> = FxHashMap::default();
        let mut semantics = |association: u32| {
            for r in self.equal_range(METHOD_SEMANTICS, 2, association) {
                accessor_of.insert(self.get(METHOD_SEMANTICS, r, 1), (self.get(METHOD_SEMANTICS, r, 0), association));
            }
        };
        let properties = self.equal_range(PROPERTY_MAP, 0, row).next().map_or(0..0, |r| self.list(PROPERTY_MAP, r, 1, PROPERTY));
        let events = self.equal_range(EVENT_MAP, 0, row).next().map_or(0..0, |r| self.list(EVENT_MAP, r, 1, EVENT));
        properties.clone().for_each(|p| semantics(p << 1 | 1));
        events.clone().for_each(|e| semantics(e << 1));

        let mut accessors: FxHashMap<u32, Vec<(u32, MemberRef<'a>)>> = FxHashMap::default();
        for m in methods {
            let Some(member) = self.method(owner, m, type_params, type_ann, &implements) else { continue };
            match accessor_of.get(&m) {
                Some((semantic, association)) => accessors.entry(*association).or_default().push((*semantic, member)),
                None => out.push(member),
            }
        }

        for (kind_bit, rows, table) in [(1, properties, PROPERTY), (0, events, EVENT)] {
            for p in rows {
                let Some(methods) = accessors.get(&(p << 1 | kind_bit)) else { continue };
                let Some(widest) = methods.iter().map(|(_, m)| *m).max_by_key(|m| m.access) else { continue };
                let find = |bit: u32| methods.iter().find(|(s, _)| *s == bit).map(|(_, m)| *m);
                let raw = self.str(table, p, 1);
                let name = raw.rsplit_once('.').map_or(raw, |(_, n)| n);
                if table == EVENT {
                    let ty = self.annotate(self.coded_type(self.get(EVENT, p, 2), &context), EVENT, p, type_ann);
                    out.push(self.build(owner, name, MemberKind::Event, widest, ty, &[], None, None, p));
                    continue;
                }
                let (getter, setter) = (find(2), find(1));
                let (ty, params) = match (getter, setter) {
                    (Some(g), _) => (g.ty, g.params),
                    (None, Some(s)) => (s.params.last().map_or_else(|| Ty::error(self.world), |p| p.ty), &s.params[..s.params.len().saturating_sub(1)]),
                    _ => continue,
                };
                let accessor = |m: MemberRef<'a>| Accessor {
                    access: m.access,
                    init: m.flags.has(Flags::REF_READONLY),
                    readonly: m.flags.has(Flags::READONLY),
                    decl: None,
                    method: Some(m),
                };
                let kind = if params.is_empty() { MemberKind::Property } else { MemberKind::Indexer };
                let name = if params.is_empty() { name } else { "this[]" };
                let ty = self.annotate(ty, PROPERTY, p, type_ann);
                out.push(self.build(owner, name, kind, widest, ty, params, getter.map(accessor), setter.map(accessor), p));
            }
        }
        out
    }

    fn member(&self, owner: TypeRef<'a>, name: &'a str, kind: MemberKind, access: Access, flags: Flags, ty: Ty<'a>, row: u32) -> MemberRef<'a> {
        let mut flags = flags;
        if kind == MemberKind::Field {
            for a in self.attribute_rows(FIELD, row) {
                match self.attribute_name(a) {
                    "RequiredMemberAttribute" => flags |= Flags::REQUIRED,
                    "DecimalConstantAttribute" => flags |= Flags::CONST,
                    _ => {}
                }
            }
        }
        self.arena.alloc(Member {
            name,
            kind,
            container: owner,
            access,
            flags,
            ty,
            params: &[],
            type_params: &[],
            getter: None,
            setter: None,
            explicit_interface: None,
            constant: OnceLock::new(),
            decl: None,
            row,
            attributes: OnceLock::new(),
            return_attributes: OnceLock::new(),
        })
    }

    fn build(
        &self,
        owner: TypeRef<'a>,
        name: &'a str,
        kind: MemberKind,
        from: MemberRef<'a>,
        ty: Ty<'a>,
        params: &'a [Param<'a>],
        getter: Option<Accessor<'a>>,
        setter: Option<Accessor<'a>>,
        row: u32,
    ) -> MemberRef<'a> {
        let mut flags = Flags(from.flags.0 & !(Flags::SPECIAL_NAME.0 | Flags::REF_READONLY.0 | Flags::READONLY.0));
        if kind == MemberKind::Property {
            for a in self.attribute_rows(PROPERTY, row) {
                if self.attribute_name(a) == "RequiredMemberAttribute" {
                    flags |= Flags::REQUIRED;
                }
            }
        }
        self.arena.alloc(Member {
            name,
            kind,
            container: owner,
            access: from.access,
            flags,
            ty,
            params,
            type_params: &[],
            getter,
            setter,
            explicit_interface: from.explicit_interface,
            constant: OnceLock::new(),
            decl: None,
            row,
            attributes: OnceLock::new(),
            return_attributes: OnceLock::new(),
        })
    }

    fn method(
        &'a self,
        owner: TypeRef<'a>,
        row: u32,
        type_params: &'a [TypeParamRef<'a>],
        type_ann: Ann,
        implements: &FxHashMap<u32, Ty<'a>>,
    ) -> Option<MemberRef<'a>> {
        let bits = self.get(METHOD, row, 2);
        let raw = self.str(METHOD, row, 3);
        let access = member_access(bits);
        let explicit_interface = implements.get(&row).copied().filter(|t| t.is_interface() && raw.contains('.'));
        if access <= Access::ProtectedAndInternal && explicit_interface.is_none() && raw != ".cctor" {
            return None;
        }
        let name = if explicit_interface.is_some() { raw.rsplit_once('.').map_or(raw, |(_, n)| n) } else { raw };
        let own_params = alloc_slice(self.arena, self.params_of(row << 1 | 1));
        let context = SigContext { types: type_params, methods: own_params };
        let ann = match self.nullable_context_own(METHOD, row) {
            Some(a) => a,
            None => type_ann,
        };
        let (_, sig) = self.method_sig(&mut self.blob(self.get(METHOD, row, 4)), &context);
        let mut flags = Flags::default();
        for (bit, flag) in [(0x10, Flags::STATIC), (0x20, Flags::SEALED), (0x400, Flags::ABSTRACT), (0x800, Flags::SPECIAL_NAME)] {
            if bits & bit != 0 {
                flags |= flag;
            }
        }
        if bits & 0x40 != 0 {
            // Non-newslot virtual is an override; sealed newslot virtual is just an interface implementation.
            if bits & 0x100 == 0 {
                flags |= Flags::OVERRIDE;
            } else if bits & 0x20 == 0 && bits & 0x400 == 0 {
                flags |= Flags::VIRTUAL;
            } else if bits & 0x20 != 0 {
                flags = Flags(flags.0 & !Flags::SEALED.0);
            }
        }
        if bits & 0x2000 != 0 {
            flags |= Flags::EXTERN;
        }
        let mut required_ok = false;
        for a in self.attribute_rows(METHOD, row) {
            match self.attribute_name(a) {
                "ExtensionAttribute" => flags |= Flags::EXTENSION,
                "IsReadOnlyAttribute" => flags |= Flags::READONLY,
                "SetsRequiredMembersAttribute" => required_ok = true,
                _ => {}
            }
        }
        let _ = required_ok;
        let mut params: Vec<Param<'a>> = sig[1..]
            .iter()
            .map(|(ty, by_ref, _)| Param {
                name: "",
                ty: *ty,
                flags: if *by_ref { Flags::REF } else { Flags::default() },
                default: None,
                decl: None,
                attributes: &[],
            })
            .collect();
        let mut return_ty = sig[0].0;
        let mut return_annotated = false;
        for p in self.list(METHOD, row, 5, PARAM) {
            let sequence = self.get(PARAM, p, 1) as usize;
            if sequence == 0 {
                return_ty = self.annotate(return_ty, PARAM, p, ann);
                return_annotated = true;
                continue;
            }
            let Some(param) = params.get_mut(sequence - 1) else { continue };
            let bits = self.get(PARAM, p, 0);
            param.name = self.str(PARAM, p, 2);
            param.ty = self.annotate(param.ty, PARAM, p, ann);
            if param.flags.has(Flags::REF) {
                if bits & 2 != 0 && bits & 1 == 0 {
                    param.flags = Flags::OUT;
                } else if bits & 1 != 0 && self.attribute_rows(PARAM, p).any(|a| self.attribute_name(a) == "IsReadOnlyAttribute") {
                    param.flags = Flags::IN;
                } else if self.attribute_rows(PARAM, p).any(|a| self.attribute_name(a) == "RequiresLocationAttribute") {
                    param.flags = Flags::REF_READONLY;
                }
            }
            if bits & 0x10 != 0 {
                param.flags |= Flags::OPTIONAL;
            }
            if bits & 0x1000 != 0 {
                param.default = self.constant_of(p << 2 | 1);
            }
            let mut interesting = Vec::new();
            for a in self.attribute_rows(PARAM, p) {
                match self.attribute_name(a) {
                    "ParamArrayAttribute" | "ParamCollectionAttribute" => param.flags |= Flags::PARAMS,
                    "ScopedRefAttribute" => param.flags |= Flags::SCOPED,
                    "NullableAttribute" | "IsReadOnlyAttribute" | "RequiresLocationAttribute" => {}
                    _ => interesting.extend(self.attribute(a)),
                }
            }
            param.attributes = alloc_slice(self.arena, &interesting);
        }
        if !return_annotated {
            return_ty = apply_nullable(self.world, return_ty, &mut std::iter::repeat(ann_byte(ann)));
        }
        if sig[0].1 {
            flags |= Flags::REF_RETURN;
        }
        if sig[0].2 {
            // `init` accessor or readonly ref return.
            flags |= Flags::REF_READONLY;
        }
        if flags.has(Flags::EXTENSION) {
            if let Some(p) = params.first_mut() {
                p.flags |= Flags::THIS;
            }
        }
        let kind = match name {
            ".ctor" => MemberKind::Constructor,
            ".cctor" => MemberKind::StaticConstructor,
            "Finalize" if params.is_empty() && flags.any(Flags::OVERRIDE) => MemberKind::Destructor,
            "op_Implicit" => {
                flags |= Flags::IMPLICIT;
                MemberKind::Conversion
            }
            "op_Explicit" | "op_CheckedExplicit" => {
                flags |= Flags::EXPLICIT;
                MemberKind::Conversion
            }
            n if n.starts_with("op_") && flags.has(Flags::SPECIAL_NAME) => MemberKind::Operator,
            _ => MemberKind::Method,
        };
        Some(self.arena.alloc(Member {
            name,
            kind,
            container: owner,
            access: if explicit_interface.is_some() { Access::Private } else { access },
            flags,
            ty: return_ty,
            params: alloc_slice(self.arena, &params),
            type_params: own_params,
            getter: None,
            setter: None,
            explicit_interface,
            constant: OnceLock::new(),
            decl: None,
            row,
            attributes: OnceLock::new(),
            return_attributes: OnceLock::new(),
        }))
    }

    // ---- constants and attributes ----

    fn constant_of(&self, parent: u32) -> Option<Const> {
        let row = self.equal_range(CONSTANT, 1, parent).next()?;
        let kind = self.get(CONSTANT, row, 0) as u8;
        let mut r = self.blob(self.get(CONSTANT, row, 2));
        if kind == 0x0e {
            let units: Vec<u16> = r.data.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            return Some(Const::Str(String::from_utf16_lossy(&units)));
        }
        if kind == 0x12 {
            return Some(Const::Null);
        }
        read_primitive(&mut r, kind)
    }

    pub(super) fn field_constant(&self, member: &Member<'a>) -> Option<Const> {
        if !matches!(member.kind, MemberKind::Field | MemberKind::EnumMember) {
            return None;
        }
        self.constant_of(member.row << 2)
    }

    fn attribute_rows(&self, table: usize, row: u32) -> std::ops::Range<u32> {
        let Coded(bits, targets) = HAS_CUSTOM_ATTRIBUTE else { return 0..0 };
        let tag = targets.iter().position(|t| *t == table).unwrap_or(0) as u32;
        self.equal_range(CUSTOM_ATTRIBUTE, 0, row << bits | tag)
    }

    /// Unqualified attribute class name.
    fn attribute_name(&self, row: u32) -> &'a str {
        let coded = self.get(CUSTOM_ATTRIBUTE, row, 1);
        match coded & 7 {
            2 => self.str(TYPE_DEF, self.owner_of(METHOD, 5, coded >> 3), 1),
            3 => {
                let parent = self.get(MEMBER_REF, coded >> 3, 0);
                match parent & 7 {
                    0 => self.str(TYPE_DEF, parent >> 3, 1),
                    1 => self.str(TYPE_REF, parent >> 3, 1),
                    _ => "",
                }
            }
            _ => "",
        }
    }

    fn attribute(&'a self, row: u32) -> Option<Attr<'a>> {
        let coded = self.get(CUSTOM_ATTRIBUTE, row, 1);
        let empty = SigContext { types: &[], methods: &[] };
        let (ty, signature) = match coded & 7 {
            2 => (self.coded_type(self.owner_of(METHOD, 5, coded >> 3) << 2, &empty), self.get(METHOD, coded >> 3, 4)),
            3 => {
                let parent = self.get(MEMBER_REF, coded >> 3, 0);
                let ty = match parent & 7 {
                    0 => self.coded_type(parent >> 3 << 2, &empty),
                    1 => self.coded_type(parent >> 3 << 2 | 1, &empty),
                    4 => self.coded_type(parent >> 3 << 2 | 2, &empty),
                    _ => return None,
                };
                (ty, self.get(MEMBER_REF, coded >> 3, 2))
            }
            _ => return None,
        };
        let context = SigContext { types: &[], methods: &[] };
        let (_, sig) = self.method_sig(&mut self.blob(signature), &context);
        let mut r = self.blob(self.get(CUSTOM_ATTRIBUTE, row, 2));
        r.pos = 2;
        let mut args = Vec::new();
        for (t, _, _) in &sig[1..] {
            let Some(v) = self.attribute_value(&mut r, *t) else {
                return Some(Attr { ty, constructor: None, args, named: vec![], decl: None });
            };
            args.push(v);
        }
        let mut named = Vec::new();
        let count = u32::from(r.u8()) | u32::from(r.u8()) << 8;
        for _ in 0..count {
            if r.done() {
                break;
            }
            r.u8();
            let kind = read_field_type(&mut r);
            let Some(name) = r.string() else { break };
            let Some(value) = self.tagged_value(&mut r, &kind) else { break };
            named.push((name, value));
        }
        Some(Attr { ty, constructor: None, args, named, decl: None })
    }

    fn attribute_value(&'a self, r: &mut Reader<'a>, ty: Ty<'a>) -> Option<AttrValue<'a>> {
        use Special as S;
        if let TyKind::Array(e, _) = ty.kind {
            let count = u32_at(r.bytes(4), 0);
            if count == u32::MAX {
                return Some(AttrValue::Const(Const::Null));
            }
            return (0..count).map(|_| self.attribute_value(r, e)).collect::<Option<Vec<_>>>().map(AttrValue::Array);
        }
        let special = match ty.def() {
            Some(d) if d.is_enum() => d.enum_underlying(),
            Some(d) => d.special,
            None => return None,
        };
        let kind = match special {
            S::Boolean => 0x02,
            S::Char => 0x03,
            S::SByte => 0x04,
            S::Byte => 0x05,
            S::Int16 => 0x06,
            S::UInt16 => 0x07,
            S::Int32 => 0x08,
            S::UInt32 => 0x09,
            S::Int64 => 0x0a,
            S::UInt64 => 0x0b,
            S::Single => 0x0c,
            S::Double => 0x0d,
            S::String => return Some(AttrValue::Const(r.string().map_or(Const::Null, |s| Const::Str(s.to_string())))),
            S::Type => return Some(self.type_value(r.string())),
            S::Object => {
                let kind = read_field_type(r);
                return self.tagged_value(r, &kind);
            }
            _ => return None,
        };
        read_primitive(r, kind).map(AttrValue::Const)
    }

    fn type_value(&self, name: Option<&'a str>) -> AttrValue<'a> {
        let resolved = name.and_then(|n| {
            let full = n.split(',').next().unwrap_or(n).trim();
            let (ns, name) = full.rsplit_once('.').unwrap_or(("", full));
            let (name, arity) = split_arity(name);
            self.world.resolve("", ns, name, arity)
        });
        AttrValue::Type(resolved.map_or_else(|| Ty::error(self.world), |d| Ty::named(self.world, d, &[])))
    }

    fn tagged_value(&'a self, r: &mut Reader<'a>, kind: &FieldType<'a>) -> Option<AttrValue<'a>> {
        match kind {
            FieldType::Primitive(0x0e) => Some(AttrValue::Const(r.string().map_or(Const::Null, |s| Const::Str(s.to_string())))),
            FieldType::Primitive(k) => read_primitive(r, *k).map(AttrValue::Const),
            FieldType::Type => Some(self.type_value(r.string())),
            FieldType::Boxed => {
                let inner = read_field_type(r);
                self.tagged_value(r, &inner)
            }
            FieldType::Enum(name) => {
                let AttrValue::Type(ty) = self.type_value(Some(*name)) else { return None };
                match ty.def() {
                    Some(_) => self.attribute_value(r, ty),
                    None => read_primitive(r, 0x08).map(AttrValue::Const),
                }
            }
            FieldType::Array(element) => {
                let count = u32_at(r.bytes(4), 0);
                if count == u32::MAX {
                    return Some(AttrValue::Const(Const::Null));
                }
                (0..count).map(|_| self.tagged_value(r, element)).collect::<Option<Vec<_>>>().map(AttrValue::Array)
            }
        }
    }

    pub(super) fn type_attributes(&'a self, row: u32) -> Vec<Attr<'a>> {
        self.attribute_rows(TYPE_DEF, row).filter_map(|a| self.attribute(a)).collect()
    }

    pub(super) fn member_attributes(&'a self, member: &Member<'a>) -> Vec<Attr<'a>> {
        let table = match member.kind {
            MemberKind::Field | MemberKind::EnumMember => FIELD,
            MemberKind::Property | MemberKind::Indexer => PROPERTY,
            MemberKind::Event => EVENT,
            _ => METHOD,
        };
        self.attribute_rows(table, member.row).filter_map(|a| self.attribute(a)).collect()
    }

    pub(super) fn return_attributes(&'a self, member: &Member<'a>) -> Vec<Attr<'a>> {
        if !member.is_invocable() {
            return Vec::new();
        }
        self.list(METHOD, member.row, 5, PARAM)
            .filter(|p| self.get(PARAM, *p, 1) == 0)
            .flat_map(|p| self.attribute_rows(PARAM, p))
            .filter_map(|a| self.attribute(a))
            .collect()
    }

    pub(super) fn assembly_attributes(&'a self) -> Vec<Attr<'a>> {
        if self.rows(ASSEMBLY) > 0 {
            return self.attribute_rows(ASSEMBLY, 1).filter_map(|a| self.attribute(a)).collect();
        }
        // A netmodule stores assembly-level attributes on dummy TypeRefs named AssemblyAttributesGoHere*.
        let mut out = Vec::new();
        for row in 1..=self.rows(TYPE_REF) {
            if self.str(TYPE_REF, row, 2) == "System.Runtime.CompilerServices" && self.str(TYPE_REF, row, 1).starts_with("AssemblyAttributesGoHere") {
                out.extend(self.attribute_rows(TYPE_REF, row).filter_map(|a| self.attribute(a)));
            }
        }
        out
    }

    /// Names of friend assemblies.
    pub(super) fn friends(&'a self) -> Vec<String> {
        self.attribute_rows(ASSEMBLY, 1)
            .filter(|a| self.attribute_name(*a) == "InternalsVisibleToAttribute")
            .filter_map(|a| {
                let mut r = self.blob(self.get(CUSTOM_ATTRIBUTE, a, 2));
                r.pos = 2;
                r.string().map(|s| s.split(',').next().unwrap_or(s).trim().to_string())
            })
            .collect()
    }

    // ---- nullable annotations ----

    fn nullable_bytes(&self, attribute: u32) -> Vec<u8> {
        let r = self.blob(self.get(CUSTOM_ATTRIBUTE, attribute, 2));
        match r.data.len() {
            // Prolog, single byte, no named arguments.
            5 => vec![r.data[2]],
            n if n >= 8 => r.data[6..n - 2].to_vec(),
            _ => vec![],
        }
    }

    fn nullable_context_own(&self, table: usize, row: u32) -> Option<Ann> {
        self.attribute_rows(table, row)
            .find(|a| self.attribute_name(*a) == "NullableContextAttribute")
            .and_then(|a| self.nullable_bytes(a).first().map(|b| byte_ann(*b)))
    }

    fn nullable_context(&self, table: usize, row: u32) -> Ann {
        let mut row = row;
        loop {
            if let Some(a) = self.nullable_context_own(table, row) {
                return a;
            }
            match self.equal_range(NESTED_CLASS, 0, row).next() {
                Some(r) => row = self.get(NESTED_CLASS, r, 1),
                None => return Ann::Oblivious,
            }
        }
    }

    fn annotate(&self, ty: Ty<'a>, table: usize, row: u32, context: Ann) -> Ty<'a> {
        let bytes = self.attribute_rows(table, row).find(|a| self.attribute_name(*a) == "NullableAttribute").map(|a| self.nullable_bytes(a));
        match bytes {
            Some(b) if b.len() == 1 => apply_nullable(self.world, ty, &mut std::iter::repeat(b[0])),
            Some(b) => apply_nullable(self.world, ty, &mut b.into_iter()),
            None if context == Ann::Oblivious => ty,
            None => apply_nullable(self.world, ty, &mut std::iter::repeat(ann_byte(context))),
        }
    }
}

struct SigContext<'a> {
    types: &'a [TypeParamRef<'a>],
    methods: &'a [TypeParamRef<'a>],
}

enum FieldType<'a> {
    Primitive(u8),
    Type,
    Boxed,
    Enum(&'a str),
    Array(Box<FieldType<'a>>),
}

fn read_field_type<'a>(r: &mut Reader<'a>) -> FieldType<'a> {
    match r.u8() {
        0x50 => FieldType::Type,
        0x51 => FieldType::Boxed,
        0x55 => FieldType::Enum(r.string().unwrap_or("")),
        0x1d => FieldType::Array(Box::new(read_field_type(r))),
        k => FieldType::Primitive(k),
    }
}

fn read_primitive(r: &mut Reader, kind: u8) -> Option<Const> {
    let le = |b: &[u8]| b.iter().rev().fold(0u64, |a, b| a << 8 | u64::from(*b));
    Some(match kind {
        0x02 => Const::Bool(r.u8() != 0),
        0x03 | 0x07 => Const::Int(i128::from(le(r.bytes(2)))),
        0x04 => Const::Int(i128::from(r.u8() as i8)),
        0x05 => Const::Int(i128::from(r.u8())),
        0x06 => Const::Int(i128::from(le(r.bytes(2)) as i16)),
        0x08 => Const::Int(i128::from(le(r.bytes(4)) as i32)),
        0x09 => Const::Int(i128::from(le(r.bytes(4)))),
        0x0a => Const::Int(i128::from(le(r.bytes(8)) as i64)),
        0x0b => Const::Int(i128::from(le(r.bytes(8)))),
        0x0c => Const::Float(f64::from(f32::from_bits(le(r.bytes(4)) as u32))),
        0x0d => Const::Float(f64::from_bits(le(r.bytes(8)))),
        _ => return None,
    })
}

fn member_access(bits: u32) -> Access {
    match bits & 7 {
        2 => Access::ProtectedAndInternal,
        3 => Access::Internal,
        4 => Access::Protected,
        5 => Access::ProtectedInternal,
        6 => Access::Public,
        _ => Access::Private,
    }
}

fn split_arity(raw: &str) -> (&str, usize) {
    raw.rsplit_once('`').map_or((raw, 0), |(n, a)| (n, a.parse().unwrap_or(0)))
}

fn byte_ann(b: u8) -> Ann {
    match b {
        1 => Ann::NotNull,
        2 => Ann::Nullable,
        _ => Ann::Oblivious,
    }
}

fn ann_byte(a: Ann) -> u8 {
    a as u8
}

/// Applies `NullableAttribute` bytes in the preorder Roslyn emits them.
fn apply_nullable<'a>(world: &'a World<'a>, ty: Ty<'a>, bytes: &mut dyn Iterator<Item = u8>) -> Ty<'a> {
    let list = |items: &'a [Ty<'a>], bytes: &mut dyn Iterator<Item = u8>| -> &'a [Ty<'a>] {
        alloc_slice(world.arena, &items.iter().map(|t| apply_nullable(world, *t, bytes)).collect::<Vec<_>>())
    };
    match ty.kind {
        TyKind::Named(d, args) => {
            // Non-generic value types take no byte.
            if d.is_value_type() && args.is_empty() {
                return ty;
            }
            let own = byte_ann(bytes.next().unwrap_or(0));
            let ann = if d.is_value_type() { Ann::Oblivious } else { own };
            Ty::new(world, TyKind::Named(d, list(args, bytes)), ann)
        }
        TyKind::Array(e, r) => {
            let ann = byte_ann(bytes.next().unwrap_or(0));
            Ty::new(world, TyKind::Array(apply_nullable(world, e, bytes), r), ann)
        }
        TyKind::Param(_) => ty.with_ann(world, byte_ann(bytes.next().unwrap_or(0))),
        TyKind::Pointer(e) => Ty::pointer(world, apply_nullable(world, e, bytes)),
        TyKind::Tuple(e, n) => {
            bytes.next();
            Ty::new(world, TyKind::Tuple(list(e, bytes), n), ty.ann)
        }
        _ => ty,
    }
}
