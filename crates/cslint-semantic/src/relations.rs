//! Relations between types: inheritance, substitution, member lookup and conversions.

use super::constant;
use super::symbol::*;
use super::ty::{Ann, Ty, TyKind};
use super::world::{Project, World};

/// Replaces the type parameters of `def` (and its containers) with `args`.
pub fn substitute<'a>(world: &'a World<'a>, ty: Ty<'a>, def: TypeRef<'a>, args: &[Ty<'a>]) -> Ty<'a> {
    if args.is_empty() {
        return ty;
    }
    ty.substitute(world, &|p| type_argument(p, def, args))
}

fn type_argument<'a>(param: TypeParamRef<'a>, def: TypeRef<'a>, args: &[Ty<'a>]) -> Option<Ty<'a>> {
    let own = def.type_params.get().copied().unwrap_or(&[]);
    let split = args.len().checked_sub(own.len())?;
    if let Some(i) = own.iter().position(|p| *p == param) {
        return args.get(split + i).copied();
    }
    type_argument(param, def.container?, &args[..split])
}

/// A member together with the constructed type it was found in.
#[derive(Clone, Copy, Debug)]
pub struct Found<'a> {
    pub member: MemberRef<'a>,
    pub owner: Ty<'a>,
}

impl<'a> Found<'a> {
    pub fn map(self, ty: Ty<'a>) -> Ty<'a> {
        match self.owner.kind {
            TyKind::Named(d, args) => substitute(self.member.container.assembly.world, ty, d, args),
            _ => ty,
        }
    }
    pub fn ty(self) -> Ty<'a> {
        self.map(self.member.ty)
    }
}

impl<'a> Project<'a> {
    /// The class or struct a type behaves as for member lookup.
    pub fn underlying(&self, ty: Ty<'a>) -> Ty<'a> {
        match ty.kind {
            TyKind::Array(..) => self.special(Special::Array),
            TyKind::Dynamic => self.special(Special::Object),
            TyKind::Tuple(elements, _) => self.value_tuple(elements),
            _ => ty,
        }
    }

    pub fn value_tuple(&self, elements: &[Ty<'a>]) -> Ty<'a> {
        if elements.len() > 7 {
            let rest = self.value_tuple(&elements[7..]);
            let mut args = elements[..7].to_vec();
            args.push(rest);
            return self.world.find("System", "ValueTuple", 8).map_or_else(|| Ty::error(self.world), |d| Ty::named(self.world, d, &args));
        }
        self.world.find("System", "ValueTuple", elements.len()).map_or_else(|| Ty::error(self.world), |d| Ty::named(self.world, d, elements))
    }

    pub fn base_of(&self, ty: Ty<'a>) -> Option<Ty<'a>> {
        match ty.kind {
            TyKind::Named(d, args) => d.base().map(|b| substitute(self.world, b, d, args)),
            TyKind::Array(..) => Some(self.special(Special::Array)),
            TyKind::Tuple(..) => Some(self.special(Special::ValueType)),
            _ => None,
        }
    }

    /// The type and its base classes, most derived first.
    pub fn base_chain(&self, ty: Ty<'a>) -> impl Iterator<Item = Ty<'a>> {
        std::iter::successors(Some(ty), |t| self.base_of(*t)).take(64)
    }

    /// Every implemented interface, inherited ones included.
    pub fn all_interfaces(&self, ty: Ty<'a>) -> Vec<Ty<'a>> {
        match ty.kind {
            TyKind::Named(d, args) => interfaces_of(d).iter().map(|i| substitute(self.world, *i, d, args)).collect(),
            TyKind::Array(e, 1) => {
                let mut out = interfaces_of(match self.special(Special::Array).def() {
                    Some(d) => d,
                    None => return Vec::new(),
                })
                .to_vec();
                for name in ["IList", "ICollection", "IEnumerable", "IReadOnlyList", "IReadOnlyCollection"] {
                    out.extend(self.world.find("System.Collections.Generic", name, 1).map(|d| Ty::named(self.world, d, &[e])));
                }
                out
            }
            TyKind::Array(..) => self.special(Special::Array).def().map(|d| interfaces_of(d).to_vec()).unwrap_or_default(),
            TyKind::Tuple(..) => self.all_interfaces(self.underlying(ty)),
            TyKind::Param(p) => {
                let mut out = Vec::new();
                for c in &p.constraints().types {
                    if c.is_interface() {
                        out.push(*c);
                    }
                    out.extend(self.all_interfaces(*c));
                }
                out
            }
            _ => Vec::new(),
        }
    }

    /// `ty` itself, a base class or an interface constructed from `def`.
    pub fn as_instance_of(&self, ty: Ty<'a>, def: TypeRef<'a>) -> Option<Ty<'a>> {
        if def.is_interface() {
            if ty.def() == Some(def) {
                return Some(ty);
            }
            return self.all_interfaces(ty).into_iter().find(|i| i.def() == Some(def));
        }
        if let TyKind::Param(p) = ty.kind {
            return p.constraints().types.iter().find_map(|c| self.as_instance_of(*c, def));
        }
        self.base_chain(ty).find(|t| t.def() == Some(def))
    }

    pub fn implements(&self, ty: Ty<'a>, namespace: &str, name: &str, arity: usize) -> Option<Ty<'a>> {
        self.world.find(namespace, name, arity).and_then(|d| self.as_instance_of(ty, d))
    }

    pub fn is_disposable(&self, ty: Ty<'a>) -> bool {
        self.implements(ty, "System", "IDisposable", 0).is_some()
    }

    /// Whether `ty` is `base` or derives from it.
    pub fn derives_from(&self, ty: Ty<'a>, base: Ty<'a>) -> bool {
        if base.is_object() {
            return true;
        }
        if base.is_interface() {
            return ty.same(base) || self.all_interfaces(ty).iter().any(|i| i.same(base));
        }
        if let TyKind::Param(p) = ty.kind {
            return ty.same(base) || p.constraints().types.iter().any(|c| self.derives_from(*c, base));
        }
        self.base_chain(ty).any(|t| t.same(base))
    }

    pub fn is_exception(&self, ty: Ty<'a>) -> bool {
        self.derives_from(ty, self.special(Special::Exception))
    }

    /// Members<'a> called `name`, most derived first; members hidden or overridden by a found one are dropped.
    pub fn lookup(&self, ty: Ty<'a>, name: &str) -> Vec<Found<'a>> {
        let mut out: Vec<Found<'a>> = Vec::new();
        self.lookup_into(ty, name, &mut out, 0);
        out
    }

    fn lookup_into(&self, ty: Ty<'a>, name: &str, out: &mut Vec<Found<'a>>, depth: usize) {
        if depth > 32 {
            return;
        }
        match ty.kind {
            TyKind::Param(p) => {
                for c in &p.constraints().types {
                    self.lookup_into(*c, name, out, depth + 1);
                }
                if out.is_empty() {
                    let root = if p.is_value_type() { Special::ValueType } else { Special::Object };
                    self.lookup_into(self.special(root), name, out, depth + 1);
                }
                return;
            }
            TyKind::Error | TyKind::Null | TyKind::Default | TyKind::Pointer(_) | TyKind::FnPointer(_) => return,
            _ => {}
        }
        let start = self.underlying(ty);
        for t in self.base_chain(start) {
            self.collect(t, name, out);
            // A non-method hides everything below it.
            if out.first().is_some_and(|f| !f.member.is_method()) {
                return;
            }
        }
        if start.is_interface() {
            for i in self.all_interfaces(start) {
                self.collect(i, name, out);
            }
            if out.is_empty() {
                self.collect(self.special(Special::Object), name, out);
            }
        }
    }

    fn collect(&self, owner: Ty<'a>, name: &str, out: &mut Vec<Found<'a>>) {
        let Some(def) = owner.def() else { return };
        for member in def.members().named(name) {
            if member.explicit_interface.is_some() || member.kind == MemberKind::Constructor || member.is_extension() && !member.is_static() {
                continue;
            }
            let found = Found { member, owner };
            let hidden = out.iter().any(|o| {
                (o.member.is_method() && member.is_method() || o.member.kind == MemberKind::Indexer && member.kind == MemberKind::Indexer)
                    && o.member.type_params.len() == member.type_params.len()
                    && same_params(self.world, *o, found)
            });
            if !hidden {
                out.push(found);
            }
        }
    }

    pub fn constructors(&self, ty: Ty<'a>) -> Vec<Found<'a>> {
        let owner = self.underlying(ty);
        owner.def().map_or(vec![], |d| d.members().named(".ctor").iter().map(|member| Found { member, owner }).collect())
    }

    /// The member `member` overrides or, failing that, `None`.
    pub fn overridden(&self, member: MemberRef<'a>) -> Option<Found<'a>> {
        if !member.is_override() {
            return None;
        }
        let me = Found { member, owner: member.container.self_ty() };
        self.base_chain(member.container.self_ty()).skip(1).find_map(|t| {
            let def = t.def()?;
            def.members()
                .named(member.name)
                .iter()
                .map(|m| Found { member: m, owner: t })
                .find(|f| f.member.kind == member.kind && f.member.type_params.len() == member.type_params.len() && same_params(self.world, *f, me))
        })
    }

    /// Interface members implemented by `member`, explicitly or by name and signature.
    pub fn implemented(&self, member: MemberRef<'a>) -> Vec<Found<'a>> {
        let owner = member.container.self_ty();
        if member.container.is_interface() || member.kind == MemberKind::Constructor {
            return Vec::new();
        }
        let me = Found { member, owner };
        let interfaces = match member.explicit_interface {
            Some(i) => vec![i],
            None if member.access == Access::Public => self.all_interfaces(owner),
            None => return Vec::new(),
        };
        interfaces
            .into_iter()
            .filter_map(|i| {
                i.def()?.members().named(member.name).iter().map(|m| Found { member: m, owner: i }).find(|f| {
                    f.member.kind == member.kind
                        && f.member.is_static() == member.is_static()
                        && f.member.type_params.len() == member.type_params.len()
                        && same_params(self.world, *f, me)
                        && same_return(self.world, *f, me)
                })
            })
            .collect()
    }

    /// Whether the signature is dictated by a base member or interface.
    pub fn is_contract(&self, member: MemberRef<'a>) -> bool {
        member.is_override() || member.explicit_interface.is_some() || !self.implemented(member).is_empty()
    }

    // ---- conversions ----

    /// Classifies the implicit conversion from a type (with optional constant value) to another.
    pub fn implicit(&self, from: Ty<'a>, constant: Option<&Const>, to: Ty<'a>) -> Option<Conversion> {
        use Conversion as C;
        if from.has_error() || to.has_error() {
            return Some(C::Unknown);
        }
        if from.same(to) {
            return Some(C::Identity);
        }
        if to.is_dynamic() || from.is_dynamic() {
            return Some(C::Dynamic);
        }
        match from.kind {
            TyKind::Null => return to.can_be_null().then_some(C::Null),
            TyKind::Default => return Some(C::Null),
            _ => {}
        }
        if let Some(c) = self.standard(from, constant, to) {
            return Some(c);
        }
        self.user_defined(from, constant, to, false).map(|_| C::User)
    }

    fn standard(&self, from: Ty<'a>, constant: Option<&Const>, to: Ty<'a>) -> Option<Conversion> {
        use Conversion as C;
        if let Some(inner) = to.nullable_underlying() {
            let source = from.nullable_underlying().unwrap_or(from);
            return match self.standard_same(source, constant, inner)? {
                C::Identity | C::Numeric | C::Constant | C::Tuple => Some(C::Nullable),
                _ => None,
            };
        }
        self.standard_same(from, constant, to)
    }

    fn standard_same(&self, from: Ty<'a>, constant: Option<&Const>, to: Ty<'a>) -> Option<Conversion> {
        use Conversion as C;
        if from.same(to) {
            return Some(C::Identity);
        }
        let (f, t) = (from.special(), to.special());
        if numeric_widening(f, t) {
            return Some(C::Numeric);
        }
        if let Some(Const::Int(v)) = constant {
            if matches!(f, Special::Int32 | Special::Int64) {
                let target = if to.is_enum() && *v == 0 && f == Special::Int32 { return Some(C::Constant) } else { t };
                let fits = target.range().is_some_and(|(lo, hi)| *v >= lo && *v <= hi) && target != Special::Char;
                if fits && (f == Special::Int32 || target == Special::UInt64) {
                    return Some(C::Constant);
                }
            }
        }
        if let (TyKind::Tuple(a, _), TyKind::Tuple(b, _)) = (from.kind, to.kind) {
            let ok = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.implicit(*x, None, *y).is_some());
            return ok.then_some(C::Tuple);
        }
        if from.is_reference_type() || from.is_type_param() {
            if to.is_object() && !from.is_value_type() {
                return Some(if from.is_type_param() && !from.is_reference_type() { C::Boxing } else { C::Reference });
            }
            if let (TyKind::Array(a, r), TyKind::Array(b, s)) = (from.kind, to.kind) {
                return (r == s && a.is_reference_type() && self.implicit_reference(a, b)).then_some(C::Reference);
            }
            if self.implicit_reference(from, to) {
                return Some(if from.is_type_param() && !from.is_reference_type() { C::Boxing } else { C::Reference });
            }
        }
        if from.is_value_type() && !matches!(from.kind, TyKind::Pointer(_) | TyKind::FnPointer(_)) {
            let source = from.strip_nullable();
            if to.is_object() || to.is(Special::ValueType) || to.is(Special::Enum) && source.is_enum() {
                return Some(C::Boxing);
            }
            if to.is_interface() && self.implicit_reference(source, to) {
                return Some(C::Boxing);
            }
        }
        if let (TyKind::Pointer(_), TyKind::Pointer(b)) = (from.kind, to.kind) {
            return b.is_void().then_some(C::Pointer);
        }
        if let Some(e) = from.element().or_else(|| from.is(Special::Span).then(|| from.args()[0])) {
            if t == Special::ReadOnlySpan && (e.same(to.args()[0]) || self.implicit_reference(e, to.args()[0]))
                || t == Special::Span && from.element().is_some() && e.same(to.args()[0])
            {
                return Some(C::Span);
            }
        }
        if f == Special::String && t == Special::ReadOnlySpan && to.args()[0].is(Special::Char) {
            return Some(C::Span);
        }
        None
    }

    /// Identity, inheritance, interface implementation and variance.
    pub fn implicit_reference(&self, from: Ty<'a>, to: Ty<'a>) -> bool {
        if from.same(to) || to.is_object() {
            return true;
        }
        let TyKind::Named(def, to_args) = to.kind else {
            return match (from.kind, to.kind) {
                (TyKind::Param(p), TyKind::Param(_)) => p.constraints().types.iter().any(|c| c.same(to)),
                (TyKind::Array(a, r), TyKind::Array(b, s)) => r == s && a.is_reference_type() && self.implicit_reference(a, b),
                _ => false,
            };
        };
        let candidates: Vec<Ty<'a>> = if def.is_interface() {
            let mut all = self.all_interfaces(from);
            if from.is_interface() {
                all.push(from);
            }
            all
        } else if let TyKind::Param(p) = from.kind {
            return p.constraints().types.iter().any(|c| self.implicit_reference(*c, to));
        } else {
            self.base_chain(from).collect()
        };
        candidates.into_iter().filter(|c| c.def() == Some(def)).any(|c| {
            if c.same(to) {
                return true;
            }
            if !(def.is_interface() || def.is_delegate()) || to_args.is_empty() {
                return false;
            }
            let params = def.all_type_params();
            c.args().iter().zip(to_args).zip(params).all(|((a, b), p)| {
                a.same(*b)
                    || p.variance.has(Flags::OUT) && a.is_reference_type() && self.implicit_reference(*a, *b)
                    || p.variance.has(Flags::IN) && b.is_reference_type() && self.implicit_reference(*b, *a)
            })
        })
    }

    pub fn user_defined(&self, from: Ty<'a>, constant: Option<&Const>, to: Ty<'a>, explicit: bool) -> Option<MemberRef<'a>> {
        let (source, target) = (from.strip_nullable(), to.strip_nullable());
        if source.is_interface() || target.is_interface() && !explicit {
            return None;
        }
        let mut best: Option<MemberRef<'a>> = None;
        for holder in self.base_chain(source).chain(self.base_chain(target)) {
            let Some(def) = holder.def() else { continue };
            let names: &[&str] = if explicit { &["op_Implicit", "op_Explicit"] } else { &["op_Implicit"] };
            for member in names.iter().flat_map(|n| def.members().named(n)) {
                let found = Found { member, owner: holder };
                let Some(param) = member.params.first().map(|p| found.map(p.ty)) else { continue };
                let result = found.ty();
                let accepts = param.same(source)
                    || param.same(from)
                    || self.standard(source, constant, param).is_some()
                    || explicit && self.standard(param, None, source).is_some();
                let produces = result.same(target)
                    || result.same(to)
                    || self.standard(result, None, target).is_some()
                    || explicit && self.standard(target, None, result).is_some();
                if accepts && produces {
                    let exact = param.same(source) && result.same(target);
                    if exact {
                        return Some(member);
                    }
                    best = best.or(Some(member));
                }
            }
        }
        best
    }

    /// Whether a cast from `from` to `to` can compile.
    pub fn explicit(&self, from: Ty<'a>, constant: Option<&Const>, to: Ty<'a>) -> bool {
        if self.implicit(from, constant, to).is_some() {
            return true;
        }
        let (f, t) = (from.strip_nullable(), to.strip_nullable());
        let numeric = |t: Ty<'a>| t.is_numeric() || t.is_enum();
        if numeric(f) && numeric(t) || matches!((f.kind, t.kind), (TyKind::Pointer(_), _) | (_, TyKind::Pointer(_))) {
            return true;
        }
        if from.is_reference_type() && to.is_reference_type() {
            let sealed = |t: Ty<'a>| t.def().is_some_and(|d| d.is_sealed()) || t.element().is_some();
            return self.implicit_reference(to, from)
                || from.is_interface() && !sealed(to)
                || to.is_interface() && !sealed(from)
                || from.is_interface() && self.implicit_reference(to, from)
                || from.element().is_some() && to.element().is_some();
        }
        if from.is_type_param() || to.is_type_param() {
            return true;
        }
        if to.is_value_type() && (from.is_object() || from.is(Special::ValueType) || from.is(Special::Enum) || from.is_interface()) {
            return from.is_object() || self.implicit(t, None, from).is_some();
        }
        self.user_defined(from, constant, to, true).is_some()
    }
}

fn interfaces_of<'a>(def: TypeRef<'a>) -> &'a [Ty<'a>] {
    // Bases of source types are set before anyone asks, so caching is safe.
    def.all_interfaces.get_or_init(|| {
        let mut out: Vec<Ty<'a>> = Vec::new();
        let mut add = |t: Ty<'a>| {
            if !out.contains(&t) {
                out.push(t);
            }
        };
        for direct in def.interfaces() {
            add(*direct);
            if let TyKind::Named(d, args) = direct.kind {
                if d != def {
                    interfaces_of(d).iter().for_each(|i| add(substitute(def.assembly.world, *i, d, args)));
                }
            }
        }
        if let Some(TyKind::Named(b, args)) = def.base().map(|b| b.kind) {
            if b != def {
                interfaces_of(b).iter().for_each(|i| add(substitute(b.assembly.world, *i, b, args)));
            }
        }
        out
    })
}

/// Equal parameter types and ref kinds, method type parameters matched by position.
pub fn same_params<'a>(world: &'a World<'a>, a: Found<'a>, b: Found<'a>) -> bool {
    a.member.params.len() == b.member.params.len()
        && a.member.params.iter().zip(b.member.params).all(|(p, q)| {
            let by_position = |t: Ty<'a>| {
                t.substitute(world, &|tp| {
                    let i = b.member.type_params.iter().position(|x| *x == tp)?;
                    a.member.type_params.get(i).map(|x| Ty::param(a.member.container.assembly.world, x))
                })
            };
            p.by_ref() == q.by_ref() && a.map(p.ty).same(by_position(b.map(q.ty)))
        })
}

fn same_return<'a>(world: &'a World<'a>, a: Found<'a>, b: Found<'a>) -> bool {
    let by_position = |t: Ty<'a>| {
        t.substitute(world, &|tp| {
            let i = b.member.type_params.iter().position(|x| *x == tp)?;
            a.member.type_params.get(i).map(|x| Ty::param(a.member.container.assembly.world, x))
        })
    };
    a.ty().same(by_position(b.ty()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conversion {
    /// An operand failed to bind.
    Unknown,
    Identity,
    Numeric,
    Constant,
    Null,
    Nullable,
    Reference,
    Boxing,
    Tuple,
    Span,
    Pointer,
    Dynamic,
    User,
    Lambda,
    MethodGroup,
    /// `new()`, collection expressions and other target-typed forms.
    Target,
}

pub fn numeric_widening(from: Special, to: Special) -> bool {
    use Special as S;
    let targets: &[Special] = match from {
        S::SByte => &[S::Int16, S::Int32, S::Int64, S::IntPtr, S::Single, S::Double, S::Decimal],
        S::Byte => &[S::Int16, S::UInt16, S::Int32, S::UInt32, S::Int64, S::UInt64, S::IntPtr, S::UIntPtr, S::Single, S::Double, S::Decimal],
        S::Int16 => &[S::Int32, S::Int64, S::IntPtr, S::Single, S::Double, S::Decimal],
        S::UInt16 => &[S::Int32, S::UInt32, S::Int64, S::UInt64, S::IntPtr, S::UIntPtr, S::Single, S::Double, S::Decimal],
        S::Char => &[S::UInt16, S::Int32, S::UInt32, S::Int64, S::UInt64, S::IntPtr, S::UIntPtr, S::Single, S::Double, S::Decimal],
        S::Int32 => &[S::Int64, S::IntPtr, S::Single, S::Double, S::Decimal],
        S::UInt32 => &[S::Int64, S::UInt64, S::UIntPtr, S::Single, S::Double, S::Decimal],
        S::IntPtr => &[S::Int64, S::Single, S::Double, S::Decimal],
        S::UIntPtr => &[S::UInt64, S::Single, S::Double, S::Decimal],
        S::Int64 | S::UInt64 => &[S::Single, S::Double, S::Decimal],
        S::Single => &[S::Double],
        _ => &[],
    };
    targets.contains(&to)
}

/// Constant as seen after an implicit conversion.
pub fn converted_constant<'a>(value: &Const, to: Ty<'a>) -> Option<Const> {
    let target = to.strip_nullable();
    let special = match target.def() {
        Some(d) if d.is_enum() => d.enum_underlying(),
        Some(d) => d.special,
        None => return None,
    };
    constant::convert(value, special)
}

/// Annotation-aware helper: `T?` for reference types, `Nullable<T>` for value types.
pub fn lift_null<'a>(project: &Project<'a>, ty: Ty<'a>) -> Ty<'a> {
    if ty.is_value_type() && ty.nullable_underlying().is_none() && !ty.is_void() {
        project.world.nullable(ty)
    } else {
        ty.with_ann(project.world, Ann::Nullable)
    }
}
