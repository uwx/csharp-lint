//! Types, members, parameters and attributes, whether they come from source or metadata.
//! Everything is arena-allocated and shared by reference; laziness lives in `OnceLock`s.

use super::metadata::Module;
use super::ty::{Ann, Ty, TyKind};
use super::world::Project;
use crate::arena::Bump;
use crate::syntax::Node;
use rustc_hash::FxHashMap;
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;

pub type TypeRef<'a> = &'a TypeSymbol<'a>;
pub type MemberRef<'a> = &'a Member<'a>;
pub type TypeParamRef<'a> = &'a TypeParam<'a>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Special {
    None,
    Object,
    Void,
    Boolean,
    Char,
    SByte,
    Byte,
    Int16,
    UInt16,
    Int32,
    UInt32,
    Int64,
    UInt64,
    Decimal,
    Single,
    Double,
    String,
    IntPtr,
    UIntPtr,
    ValueType,
    Enum,
    Delegate,
    MulticastDelegate,
    Array,
    Nullable,
    Exception,
    Attribute,
    Type,
    Range,
    Index,
    IDisposable,
    IAsyncDisposable,
    IEnumerable,
    IEnumerableT,
    Task,
    TaskT,
    ValueTask,
    ValueTaskT,
    Span,
    ReadOnlySpan,
}

impl Special {
    pub fn lookup(namespace: &str, name: &str, arity: usize) -> Special {
        use Special as S;
        match (namespace, name, arity) {
            ("System", _, 0) => match name {
                "Object" => S::Object,
                "Void" => S::Void,
                "Boolean" => S::Boolean,
                "Char" => S::Char,
                "SByte" => S::SByte,
                "Byte" => S::Byte,
                "Int16" => S::Int16,
                "UInt16" => S::UInt16,
                "Int32" => S::Int32,
                "UInt32" => S::UInt32,
                "Int64" => S::Int64,
                "UInt64" => S::UInt64,
                "Decimal" => S::Decimal,
                "Single" => S::Single,
                "Double" => S::Double,
                "String" => S::String,
                "IntPtr" => S::IntPtr,
                "UIntPtr" => S::UIntPtr,
                "ValueType" => S::ValueType,
                "Enum" => S::Enum,
                "Delegate" => S::Delegate,
                "MulticastDelegate" => S::MulticastDelegate,
                "Array" => S::Array,
                "Exception" => S::Exception,
                "Attribute" => S::Attribute,
                "Type" => S::Type,
                "Range" => S::Range,
                "Index" => S::Index,
                "IDisposable" => S::IDisposable,
                "IAsyncDisposable" => S::IAsyncDisposable,
                _ => S::None,
            },
            ("System", "Nullable", 1) => S::Nullable,
            ("System", "Span", 1) => S::Span,
            ("System", "ReadOnlySpan", 1) => S::ReadOnlySpan,
            ("System.Collections", "IEnumerable", 0) => S::IEnumerable,
            ("System.Collections.Generic", "IEnumerable", 1) => S::IEnumerableT,
            ("System.Threading.Tasks", "Task", 0) => S::Task,
            ("System.Threading.Tasks", "Task", 1) => S::TaskT,
            ("System.Threading.Tasks", "ValueTask", 0) => S::ValueTask,
            ("System.Threading.Tasks", "ValueTask", 1) => S::ValueTaskT,
            _ => S::None,
        }
    }

    pub fn keyword(self) -> Option<&'static str> {
        use Special as S;
        Some(match self {
            S::Object => "object",
            S::Void => "void",
            S::Boolean => "bool",
            S::Char => "char",
            S::SByte => "sbyte",
            S::Byte => "byte",
            S::Int16 => "short",
            S::UInt16 => "ushort",
            S::Int32 => "int",
            S::UInt32 => "uint",
            S::Int64 => "long",
            S::UInt64 => "ulong",
            S::Decimal => "decimal",
            S::Single => "float",
            S::Double => "double",
            S::String => "string",
            S::IntPtr => "nint",
            S::UIntPtr => "nuint",
            _ => return None,
        })
    }

    pub fn from_keyword(keyword: &str) -> Special {
        use Special as S;
        [
            S::Object,
            S::Void,
            S::Boolean,
            S::Char,
            S::SByte,
            S::Byte,
            S::Int16,
            S::UInt16,
            S::Int32,
            S::UInt32,
            S::Int64,
            S::UInt64,
            S::Decimal,
            S::Single,
            S::Double,
            S::String,
            S::IntPtr,
            S::UIntPtr,
        ]
        .into_iter()
        .find(|s| s.keyword() == Some(keyword))
        .unwrap_or(S::None)
    }

    pub fn is_integral(self) -> bool {
        use Special as S;
        matches!(self, S::SByte | S::Byte | S::Int16 | S::UInt16 | S::Int32 | S::UInt32 | S::Int64 | S::UInt64 | S::Char | S::IntPtr | S::UIntPtr)
    }

    pub fn is_numeric(self) -> bool {
        self.is_integral() || matches!(self, Special::Decimal | Special::Single | Special::Double)
    }

    /// Inclusive value range of an integral type.
    pub fn range(self) -> Option<(i128, i128)> {
        use Special as S;
        Some(match self {
            S::SByte => (i8::MIN.into(), i8::MAX.into()),
            S::Byte => (0, u8::MAX.into()),
            S::Int16 => (i16::MIN.into(), i16::MAX.into()),
            S::UInt16 | S::Char => (0, u16::MAX.into()),
            S::Int32 | S::IntPtr => (i32::MIN.into(), i32::MAX.into()),
            S::UInt32 | S::UIntPtr => (0, u32::MAX.into()),
            S::Int64 => (i64::MIN.into(), i64::MAX.into()),
            S::UInt64 => (0, u64::MAX.into()),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeKind {
    Class,
    Struct,
    Interface,
    Enum,
    Delegate,
}

/// Ordered from least to most accessible (`ProtectedAndInternal` sits below both of its parts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Access {
    Private,
    ProtectedAndInternal,
    Internal,
    Protected,
    ProtectedInternal,
    Public,
}

impl Access {
    pub fn text(self) -> &'static str {
        match self {
            Access::Private => "private",
            Access::ProtectedAndInternal => "private protected",
            Access::Internal => "internal",
            Access::Protected => "protected",
            Access::ProtectedInternal => "protected internal",
            Access::Public => "public",
        }
    }

    /// Reachable from other assemblies when the containing type is.
    pub fn is_external(self) -> bool {
        matches!(self, Access::Public | Access::Protected | Access::ProtectedInternal)
    }
}

/// Bit set shared by types, members and parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub u64);

macro_rules! flags {
    ($($name:ident = $bit:expr;)*) => {
        impl Flags { $(pub const $name: Flags = Flags(1 << $bit);)* }
    };
}
flags! {
    ABSTRACT = 0; STATIC = 1; SEALED = 2; VIRTUAL = 3; OVERRIDE = 4; READONLY = 5; EXTERN = 6; ASYNC = 7;
    EXTENSION = 8; PARTIAL = 9; NEW = 10; CONST = 11; VOLATILE = 12; REQUIRED = 13; RECORD = 14; REF_LIKE = 15;
    SPECIAL_NAME = 16; REF_RETURN = 17; ITERATOR = 18; UNSAFE = 19; FILE = 20; IMPLICIT = 21; EXPLICIT = 22;
    HAS_BODY = 23; AUTO = 24; PRIMARY = 25; IN = 26; OUT = 27; REF = 28; PARAMS = 29; OPTIONAL = 30; THIS = 31;
    SCOPED = 32; SYNTHESIZED = 33; RECEIVER_STATIC = 34; REF_READONLY = 35; FIXED = 36;
}

impl Flags {
    pub fn has(self, other: Flags) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn any(self, other: Flags) -> bool {
        self.0 & other.0 != 0
    }
}
impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, other: Flags) -> Flags {
        Flags(self.0 | other.0)
    }
}
impl std::ops::BitOrAssign for Flags {
    fn bitor_assign(&mut self, other: Flags) {
        self.0 |= other.0;
    }
}

/// An assembly reference from an AssemblyRef row.
#[derive(Clone, Debug)]
pub struct AssemblyReference {
    pub name: String,
    pub version: (u16, u16, u16, u16),
    pub culture: String,
    /// Public key or token, as stored in metadata.
    pub key: Vec<u8>,
}

/// An assembly: a referenced module or a source project.
pub struct Assembly<'a> {
    pub arena: &'a Bump<'a>,
    pub world: &'a super::world::World<'a>,
    pub name: String,
    pub version: (u16, u16, u16, u16),
    pub module: Option<Module<'a>>,
    /// Assemblies that may see internals.
    pub friends: OnceLock<Vec<String>>,
    pub types: OnceLock<Vec<TypeRef<'a>>>,
    pub project: OnceLock<&'a Project<'a>>,
    pub(super) attributes: OnceLock<Vec<Attr<'a>>>,
}

impl<'a> Assembly<'a> {
    /// `[assembly: …]`
    pub fn attributes(&'a self) -> &'a [Attr<'a>] {
        match &self.module {
            Some(m) => self.attributes.get_or_init(|| m.assembly_attributes()),
            None => self.attributes.get().map_or(&[], Vec::as_slice),
        }
    }

    pub fn is_source(&self) -> bool {
        self.module.is_none()
    }

    pub fn grants_internals_to(&self, other: &Assembly<'a>) -> bool {
        std::ptr::eq(self, other) || self.friends.get().is_some_and(|f| f.iter().any(|n| n.eq_ignore_ascii_case(&other.name)))
    }
}

#[derive(Clone, Copy)]
pub enum Origin {
    Metadata(u32),
    Source,
}

pub struct TypeSymbol<'a> {
    pub name: &'a str,
    /// Dotted namespace; empty for the global namespace.
    pub namespace: &'a str,
    /// Number of own type parameters.
    pub arity: usize,
    pub kind: TypeKind,
    pub access: Access,
    pub flags: Flags,
    pub special: Special,
    pub container: Option<TypeRef<'a>>,
    pub assembly: &'a Assembly<'a>,
    pub origin: Origin,
    /// Source declarations (several for partial types).
    pub decls: OnceLock<Vec<Node<'a>>>,
    /// Own type parameters.
    pub type_params: OnceLock<&'a [TypeParamRef<'a>]>,
    pub(super) base: OnceLock<Option<Ty<'a>>>,
    pub(super) interfaces: OnceLock<&'a [Ty<'a>]>,
    pub(super) members: OnceLock<MemberTable<'a>>,
    pub(super) nested: OnceLock<Vec<TypeRef<'a>>>,
    pub(super) attributes: OnceLock<Vec<Attr<'a>>>,
    pub(super) all_interfaces: OnceLock<Vec<Ty<'a>>>,
}

impl PartialEq for TypeSymbol<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for TypeSymbol<'_> {}
impl Hash for TypeSymbol<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}
impl std::fmt::Debug for TypeSymbol<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.full_name())
    }
}

#[derive(Default)]
pub struct MemberTable<'a> {
    pub all: Vec<MemberRef<'a>>,
    by_name: FxHashMap<&'a str, Vec<MemberRef<'a>>>,
}

impl<'a> MemberTable<'a> {
    pub fn new(all: Vec<MemberRef<'a>>) -> Self {
        let mut by_name: FxHashMap<&'a str, Vec<MemberRef<'a>>> = FxHashMap::default();
        for m in &all {
            by_name.entry(m.name).or_default().push(m);
        }
        Self { all, by_name }
    }
    pub fn named(&self, name: &str) -> &[MemberRef<'a>] {
        self.by_name.get(name).map_or(&[], Vec::as_slice)
    }
}

impl<'a> TypeSymbol<'a> {
    pub fn is_enum(&self) -> bool {
        self.kind == TypeKind::Enum
    }
    pub fn is_delegate(&self) -> bool {
        self.kind == TypeKind::Delegate
    }
    pub fn is_interface(&self) -> bool {
        self.kind == TypeKind::Interface
    }
    pub fn is_class(&self) -> bool {
        self.kind == TypeKind::Class
    }
    pub fn is_struct(&self) -> bool {
        self.kind == TypeKind::Struct
    }
    pub fn is_value_type(&self) -> bool {
        matches!(self.kind, TypeKind::Struct | TypeKind::Enum)
    }
    pub fn is_static(&self) -> bool {
        self.flags.has(Flags::STATIC)
    }
    pub fn is_abstract(&self) -> bool {
        self.flags.has(Flags::ABSTRACT)
    }
    pub fn is_sealed(&self) -> bool {
        self.flags.has(Flags::SEALED) || self.is_value_type() || self.is_delegate()
    }
    pub fn is_record(&self) -> bool {
        self.flags.has(Flags::RECORD)
    }
    pub fn is_source(&self) -> bool {
        matches!(self.origin, Origin::Source)
    }

    pub fn full_name(&self) -> String {
        let mut name = match (self.container, self.namespace) {
            (Some(c), _) => format!("{}.{}", c.full_name(), self.name),
            (None, "") => self.name.to_string(),
            (None, ns) => format!("{ns}.{}", self.name),
        };
        if self.arity > 0 {
            name.push_str(&format!("`{}", self.arity));
        }
        name
    }

    pub fn is_named(&self, namespace: &str, name: &str) -> bool {
        self.name == name && self.namespace == namespace && self.container.is_none()
    }

    /// Type parameters including those of containing types, outermost first.
    pub fn all_type_params(&self) -> Vec<TypeParamRef<'a>> {
        let mut params = self.container.map(|c| c.all_type_params()).unwrap_or_default();
        params.extend(self.type_params.get().copied().unwrap_or(&[]));
        params
    }

    /// The type as seen from inside its own declaration.
    pub fn self_ty(&'a self) -> Ty<'a> {
        let args: Vec<Ty<'a>> = self.all_type_params().into_iter().map(|p| Ty::param(self.assembly.world, p)).collect();
        Ty::named(self.assembly.world, self, &args)
    }

    pub fn base(&'a self) -> Option<Ty<'a>> {
        match self.origin {
            Origin::Metadata(row) => *self.base.get_or_init(|| self.module().and_then(|m| m.base_type(self, row))),
            Origin::Source => self.base.get().copied().flatten(),
        }
    }

    pub fn interfaces(&'a self) -> &'a [Ty<'a>] {
        match self.origin {
            Origin::Metadata(row) => self.interfaces.get_or_init(|| self.module().map_or(&[], |m| m.interfaces(self, row))),
            Origin::Source => self.interfaces.get().copied().unwrap_or(&[]),
        }
    }

    pub fn members(&'a self) -> &'a MemberTable<'a> {
        match self.origin {
            Origin::Metadata(row) => self.members.get_or_init(|| MemberTable::new(self.module().map_or(vec![], |m| m.members(self, row)))),
            Origin::Source => self.members.get().unwrap_or_else(|| self.assembly.arena.alloc(MemberTable { all: Vec::new(), by_name: FxHashMap::default() })),
        }
    }

    pub fn nested(&'a self) -> &'a [TypeRef<'a>] {
        self.nested.get().map_or(&[], Vec::as_slice)
    }

    pub fn attributes(&'a self) -> &'a [Attr<'a>] {
        match self.origin {
            Origin::Metadata(row) => self.attributes.get_or_init(|| self.module().map_or(vec![], |m| m.type_attributes(row))),
            Origin::Source => self.attributes.get().map_or(&[], Vec::as_slice),
        }
    }

    pub fn attribute(&'a self, name: &str) -> Option<&'a Attr<'a>> {
        self.attributes().iter().find(|a| a.is(name))
    }

    fn module(&self) -> Option<&'a Module<'a>> {
        self.assembly.module.as_ref()
    }

    /// Accessibility combined with that of all containing types.
    pub fn effective_access(&self) -> Access {
        self.container.map_or(self.access, |c| self.access.min(c.effective_access()))
    }

    /// Visible outside its assembly.
    pub fn is_externally_visible(&self) -> bool {
        self.access.is_external() && self.container.is_none_or(|c| c.is_externally_visible())
    }

    /// The `Invoke` method of a delegate.
    pub fn invoke(&'a self) -> Option<MemberRef<'a>> {
        self.is_delegate().then(|| self.members().named("Invoke").first().copied()).flatten()
    }

    pub fn enum_underlying(&'a self) -> Special {
        self.members().named("value__").first().map(|m| m.ty.special()).filter(|s| *s != Special::None).unwrap_or(Special::Int32)
    }
}

pub struct TypeParam<'a> {
    pub name: &'a str,
    pub ordinal: usize,
    /// Declared by a method rather than a type.
    pub of_method: bool,
    pub variance: Flags,
    pub decl: Option<Node<'a>>,
    pub constraints: OnceLock<Constraints<'a>>,
}

#[derive(Default, Clone, Debug)]
pub struct Constraints<'a> {
    pub class: bool,
    /// `class?`.
    pub class_nullable: bool,
    pub value: bool,
    pub not_null: bool,
    pub unmanaged: bool,
    pub new: bool,
    pub ref_struct: bool,
    pub types: Vec<Ty<'a>>,
}

impl PartialEq for TypeParam<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for TypeParam<'_> {}
impl Hash for TypeParam<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}

impl std::fmt::Debug for TypeParam<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

impl<'a> TypeParam<'a> {
    pub fn constraints(&self) -> &Constraints<'a> {
        self.constraints.get_or_init(Constraints::default)
    }
    pub fn is_value_type(&self) -> bool {
        let Some(c) = self.constraints.get() else { return false };
        c.value || c.unmanaged
    }
    pub fn is_reference_type(&self) -> bool {
        let Some(c) = self.constraints.get() else { return false };
        c.class
            || c.types.iter().any(|t| match t.kind {
                TyKind::Named(d, _) => d.is_class() && !matches!(d.special, Special::Object | Special::ValueType | Special::Enum),
                TyKind::Param(p) => !std::ptr::eq(p, self) && p.is_reference_type(),
                _ => false,
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberKind {
    Field,
    EnumMember,
    Property,
    Indexer,
    Event,
    Method,
    Constructor,
    StaticConstructor,
    Destructor,
    Operator,
    Conversion,
}

#[derive(Clone, Debug)]
pub struct Param<'a> {
    pub name: &'a str,
    pub ty: Ty<'a>,
    pub flags: Flags,
    pub default: Option<Const>,
    pub decl: Option<Node<'a>>,
    pub attributes: &'a [Attr<'a>],
}

impl<'a> Param<'a> {
    pub fn is_params(&self) -> bool {
        self.flags.has(Flags::PARAMS)
    }
    pub fn is_optional(&self) -> bool {
        self.flags.has(Flags::OPTIONAL)
    }
    /// `ref`, `out`, `in` or `ref readonly`.
    pub fn by_ref(&self) -> bool {
        self.flags.any(Flags::REF | Flags::OUT | Flags::IN | Flags::REF_READONLY)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Accessor<'a> {
    pub access: Access,
    pub init: bool,
    pub readonly: bool,
    pub decl: Option<Node<'a>>,
    /// The method behind an accessor from metadata.
    pub method: Option<MemberRef<'a>>,
}

pub struct Member<'a> {
    pub name: &'a str,
    pub kind: MemberKind,
    pub container: TypeRef<'a>,
    pub access: Access,
    pub flags: Flags,
    /// Field, property or event type; method return type; `void` for constructors.
    pub ty: Ty<'a>,
    pub params: &'a [Param<'a>],
    pub type_params: &'a [TypeParamRef<'a>],
    pub getter: Option<Accessor<'a>>,
    pub setter: Option<Accessor<'a>>,
    pub explicit_interface: Option<Ty<'a>>,
    pub constant: OnceLock<Option<Const>>,
    pub decl: Option<Node<'a>>,
    /// Metadata token parent used to decode attributes.
    pub(super) row: u32,
    pub(super) attributes: OnceLock<Vec<Attr<'a>>>,
    pub(super) return_attributes: OnceLock<Vec<Attr<'a>>>,
}

impl PartialEq for Member<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for Member<'_> {}
impl Hash for Member<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}
impl std::fmt::Debug for Member<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}.{}", self.container, self.name)
    }
}

impl<'a> Member<'a> {
    pub fn is_static(&self) -> bool {
        self.flags.any(Flags::STATIC | Flags::CONST)
    }
    pub fn is_const(&self) -> bool {
        self.flags.has(Flags::CONST)
    }
    pub fn is_extension(&self) -> bool {
        self.flags.has(Flags::EXTENSION)
    }
    pub fn is_abstract(&self) -> bool {
        self.flags.has(Flags::ABSTRACT)
    }
    pub fn is_override(&self) -> bool {
        self.flags.has(Flags::OVERRIDE)
    }
    /// Can be overridden: virtual, abstract or a non-sealed override.
    pub fn is_overridable(&self) -> bool {
        self.flags.any(Flags::VIRTUAL | Flags::ABSTRACT | Flags::OVERRIDE) && !self.flags.has(Flags::SEALED)
    }
    pub fn is_source(&self) -> bool {
        self.container.is_source()
    }
    pub fn is_field(&self) -> bool {
        self.kind == MemberKind::Field
    }
    pub fn is_property(&self) -> bool {
        self.kind == MemberKind::Property
    }
    pub fn is_method(&self) -> bool {
        self.kind == MemberKind::Method
    }
    pub fn is_event(&self) -> bool {
        self.kind == MemberKind::Event
    }
    /// Anything with a parameter list and a body.
    pub fn is_invocable(&self) -> bool {
        matches!(self.kind, MemberKind::Method | MemberKind::Constructor | MemberKind::Operator | MemberKind::Conversion | MemberKind::Destructor)
    }
    pub fn is_externally_visible(&self) -> bool {
        self.access.is_external() && self.container.is_externally_visible()
    }

    /// `is("System.Linq", "Enumerable", "Count")`.
    pub fn is(&self, namespace: &str, type_name: &str, name: &str) -> bool {
        self.name == name && self.container.name == type_name && self.container.namespace == namespace
    }

    pub fn attributes(&'a self) -> &'a [Attr<'a>] {
        match self.container.origin {
            Origin::Metadata(_) => self.attributes.get_or_init(|| self.container.module().map_or(vec![], |m| m.member_attributes(self))),
            Origin::Source => self.attributes.get().map_or(&[], Vec::as_slice),
        }
    }

    pub fn attribute(&'a self, name: &str) -> Option<&'a Attr<'a>> {
        self.attributes().iter().find(|a| a.is(name))
    }

    pub fn return_attributes(&'a self) -> &'a [Attr<'a>] {
        match self.container.origin {
            Origin::Metadata(_) => self.return_attributes.get_or_init(|| self.container.module().map_or(vec![], |m| m.return_attributes(self))),
            Origin::Source => self.return_attributes.get().map_or(&[], Vec::as_slice),
        }
    }

    pub fn constant(&'a self) -> Option<&'a Const> {
        match self.container.origin {
            Origin::Metadata(_) => self.constant.get_or_init(|| self.container.module().and_then(|m| m.field_constant(self))).as_ref(),
            Origin::Source => {
                if self.constant.get().is_none() {
                    if let Some(project) = self.container.assembly.project.get() {
                        super::constant::on_demand(project, self);
                    }
                }
                self.constant.get().and_then(Option::as_ref)
            }
        }
    }

    /// The parameter an argument at `index` binds to, expanding `params`.
    pub fn param_for(&'a self, index: usize) -> Option<&'a Param<'a>> {
        self.params.get(index).or_else(|| self.params.last().filter(|p| p.is_params()))
    }

    pub fn return_ann(&self) -> Ann {
        self.ty.ann
    }

    /// `Type.Member<'a>(params)` for messages.
    pub fn display(&self) -> String {
        let params: Vec<String> = self.params.iter().map(|p| p.ty.display()).collect();
        let name = if self.kind == MemberKind::Constructor { self.container.name } else { self.name };
        match self.kind {
            MemberKind::Method | MemberKind::Constructor | MemberKind::Operator | MemberKind::Conversion => {
                format!("{}.{name}({})", self.container.name, params.join(", "))
            }
            MemberKind::Indexer => format!("{}.this[{}]", self.container.name, params.join(", ")),
            _ => format!("{}.{name}", self.container.name),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Const {
    Null,
    Bool(bool),
    /// Every integral type, `char` and enums.
    Int(i128),
    Float(f64),
    /// Source digits, normalized only by equality of parsed value.
    Decimal(String),
    Str(String),
}

impl Const {
    pub fn as_int(&self) -> Option<i128> {
        match self {
            Const::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Const::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Const::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn is_zero(&self) -> bool {
        match self {
            Const::Int(v) => *v == 0,
            Const::Float(v) => *v == 0.0,
            Const::Decimal(d) => d.parse::<f64>().is_ok_and(|v| v == 0.0),
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub enum AttrValue<'a> {
    Const(Const),
    Type(Ty<'a>),
    Array(Vec<AttrValue<'a>>),
}

/// An applied attribute.
#[derive(Clone, Debug)]
pub struct Attr<'a> {
    pub ty: Ty<'a>,
    pub constructor: Option<MemberRef<'a>>,
    pub args: Vec<AttrValue<'a>>,
    pub named: Vec<(&'a str, AttrValue<'a>)>,
    pub decl: Option<Node<'a>>,
}

impl<'a> Attr<'a> {
    /// Matches by attribute class name, with or without namespace.
    pub fn is(&self, name: &str) -> bool {
        self.ty.def().is_some_and(|d| match name.rsplit_once('.') {
            Some((ns, n)) => d.name == n && d.namespace == ns,
            None => d.name == name,
        })
    }
    pub fn const_arg(&self, index: usize) -> Option<&Const> {
        match self.args.get(index) {
            Some(AttrValue::Const(c)) => Some(c),
            _ => None,
        }
    }
    pub fn named_arg(&self, name: &str) -> Option<&AttrValue<'a>> {
        self.named.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }
}
