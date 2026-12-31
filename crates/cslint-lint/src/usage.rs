//! Solution-wide index of how source members and types are used.

use crate::semantic::bind::{GUESS, Model, Sym};
use crate::semantic::symbol::{Flags, MemberKind, MemberRef, TypeRef};
use crate::semantic::ty::Ty;
use crate::syntax::{Field, Kind, Node};
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Clone, Copy, Default, Debug)]
pub struct MemberUse {
    pub reads: u32,
    pub writes: u32,
    /// Writes outside constructors and initializers of the declaring type.
    pub late_writes: u32,
    /// Uses outside the declaring type and the types nested in it.
    pub outside: u32,
    pub outside_reads: u32,
    pub outside_writes: u32,
    /// The part of `outside` that would still compile if the member were `protected`.
    pub derived: u32,
    /// Calls whose result is consumed.
    pub results: u32,
    /// Passed by `ref`, or its address was taken.
    pub by_ref: bool,
    /// Writes from outside that an `init` accessor allows: object initializers and derived constructors.
    pub initializer_writes: u32,
    /// Reached through a value, `x.F`, which static members and constants do not allow.
    pub through_instance: bool,
    /// The collection held by this member has been modified or handed to code that might.
    pub updated: u32,
    /// Statements that only put something into the collection, or only take something out.
    pub filled: u32,
    pub drained: u32,
    /// The part of `reads` and `writes` that goes through `base`.
    pub base_reads: u32,
    pub base_writes: u32,
    /// The part of `reads` that only enumerates the value.
    pub sequences: u32,
    /// Calls whose tuple is taken apart right away, and the components that are kept, as bits.
    pub deconstructed: u32,
    pub components: u64,
    /// Calls that discard an `out` argument, and calls that keep one.
    pub out_discarded: u32,
    pub out_used: u32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct TypeUse {
    /// Mentions outside its own declaration.
    pub mentions: u32,
    pub created: u32,
    pub derived: u32,
    /// Used as a type argument, in `typeof`, or in another way that may create it through reflection.
    pub reflective: u32,
    /// Handed to code outside the solution as a type argument, `Deserialize<T>()` or `DbSet<T>`,
    /// which may set and read its properties.
    pub bound: bool,
    /// Reachable from a Razor page model, so markup may read its properties.
    pub rendered: bool,
    /// A record whose values are compared or deconstructed, which reads every positional property.
    pub by_value: bool,
    /// Constrains a type parameter, or is tested together with an interface it does not implement;
    /// neither compiles for a sealed class.
    pub needs_unsealed: bool,
    /// Named<'a> as a type: a variable, parameter, type argument or base, not only as `Type.Member<'a>`.
    pub as_type: bool,
}

#[derive(Default)]
pub struct Usage<'a> {
    members: FxHashMap<MemberRef<'a>, MemberUse>,
    types: FxHashMap<TypeRef<'a>, TypeUse>,
    /// Interface member to its source implementations.
    implementations: FxHashMap<MemberRef<'a>, Vec<MemberRef<'a>>>,
    /// Names that did not resolve with certainty; they could mean any member called that.
    unresolved: FxHashSet<&'a str>,
    /// Types in signatures other assemblies can see, by assembly.
    exposed: std::sync::OnceLock<FxHashSet<TypeRef<'a>>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
    ReadWrite,
    Ref,
}

/// Whether the collection at `value` is only enumerated, as an `IEnumerable<T>` would allow.
pub fn sequence_use<'a>(model: &Model<'a>, value: Node<'a>) -> bool {
    let mut value = value.outer_paren();
    while let Some(p) = value.parent().filter(|p| p.is(Kind::PostfixUnaryExpression) && p.op() == "!") {
        value = p.outer_paren();
    }
    let Some(parent) = value.parent() else { return false };
    let sequence = |t: Ty<'a>| t.strip_nullable().is_named("System.Collections.Generic", "IEnumerable", 1);
    let member = match parent.kind() {
        Kind::MemberAccessExpression if parent.expr() == Some(value) => parent.name(),
        Kind::ConditionalAccessExpression if parent.expr() == Some(value) => {
            parent.descendants().find(|n| n.is(Kind::MemberBindingExpression)).and_then(Node::name)
        }
        // `List<T>` has a faster enumerator of its own.
        Kind::ForeachStatement => {
            let t = model.ty(value);
            return parent.expr() == Some(value) && (t.is_interface() || t.element().is_some());
        }
        Kind::FromClause => return true,
        Kind::CastExpression => return sequence(model.ty(parent)),
        Kind::Argument | Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::VariableDeclarator => {
            return parent.modifiers().next().is_none() && sequence(model.converted(value));
        }
        Kind::AssignmentExpression => return parent.right() == Some(value) && sequence(model.converted(value)),
        _ => None,
    };
    let Some(m) = member.and_then(|n| model.member(n)).filter(|m| m.is_method()) else { return false };
    m.is_static() && m.params.first().is_some_and(|p| sequence(p.ty)) || m.name == "GetEnumerator" && model.ty(value).element().is_some()
}

/// Like [`sequence_use`], also through one variable declared with `var`.
fn sequence_use_through<'a>(model: &Model<'a>, value: Node<'a>) -> bool {
    if sequence_use(model, value) {
        return true;
    }
    let Some(local) = value.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(|p| model.declared(p)) else { return false };
    let mut uses =
        model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && local.decl.name() != Some(*n)).map(|(n, _)| n).peekable();
    uses.peek().is_some() && uses.all(|n| sequence_use(model, n))
}

/// The whole access expression a name node belongs to: `a.b` for the `b` in it.
pub fn access_expression<'a>(name: Node<'a>) -> Node<'a> {
    match name.parent() {
        Some(p) if p.is_any(&[Kind::MemberAccessExpression, Kind::MemberBindingExpression, Kind::AliasQualifiedName]) && p.name() == Some(name) => p,
        _ => name,
    }
}

/// How the value named by an expression is accessed.
pub fn access_of<'a>(expression: Node<'a>) -> Access {
    let mut node = expression;
    while let Some(p) = node.parent().filter(|p| p.is(Kind::ParenthesizedExpression)) {
        node = p;
    }
    let Some(parent) = node.parent() else { return Access::Read };
    match parent.kind() {
        Kind::AssignmentExpression if node.field() == Field::Left => {
            if parent.op() == "=" {
                Access::Write
            } else {
                Access::ReadWrite
            }
        }
        Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression => match parent.op() {
            "++" | "--" => Access::ReadWrite,
            "&" => Access::Ref,
            _ => Access::Read,
        },
        Kind::RefExpression => Access::Ref,
        Kind::Argument => {
            if parent.has_modifier("out") {
                Access::Write
            } else if parent.has_modifier("ref") {
                Access::Ref
            } else if parent.parent().is_some_and(|t| t.is(Kind::TupleExpression) && access_of(t) == Access::Write) {
                Access::Write
            } else {
                Access::Read
            }
        }
        _ => Access::Read,
    }
}

fn encloses<'a>(outer: TypeRef<'a>, mut inner: Option<TypeRef<'a>>) -> bool {
    while let Some(t) = inner {
        if t == outer {
            return true;
        }
        inner = t.container;
    }
    false
}

fn derives<'a>(ty: TypeRef<'a>, base: TypeRef<'a>) -> bool {
    let mut current = Some(ty);
    for _ in 0..64 {
        let Some(t) = current else { return false };
        if t == base {
            return true;
        }
        current = t.base().and_then(Ty::def);
    }
    false
}

/// Whether `ty`, a base class or one of their interfaces names `interface`.
fn lists_interface<'a>(ty: TypeRef<'a>, interface: TypeRef<'a>) -> bool {
    let mut queue = vec![ty];
    let mut seen = Vec::new();
    while let Some(t) = queue.pop() {
        if t == interface {
            return true;
        }
        if !seen.contains(&t) {
            seen.push(t);
            queue.extend(t.interfaces().iter().filter_map(|i| i.def()));
            queue.extend(t.base().and_then(Ty::def));
        }
    }
    false
}

impl<'a> Usage<'a> {
    pub fn member(&self, m: MemberRef<'a>) -> MemberUse {
        self.members.get(&m).copied().unwrap_or_default()
    }

    pub fn ty(&self, t: TypeRef<'a>) -> TypeUse {
        self.types.get(&t).copied().unwrap_or_default()
    }

    /// Whether anything used here is declared in one of the files, given by key.
    pub(crate) fn touches(&self, files: &FxHashSet<usize>) -> bool {
        let within = |n: &Node<'a>| files.contains(&crate::file_key(n.file()));
        self.members.keys().any(|m| m.decl.as_ref().is_some_and(within)) || self.types.keys().any(|t| t.decls.get().is_some_and(|d| d.iter().any(within)))
    }

    pub fn may_mean(&self, name: &str) -> bool {
        self.unresolved.contains(name)
    }

    pub fn implementations(&self, m: MemberRef<'a>) -> &[MemberRef<'a>] {
        self.implementations.get(&m).map_or(&[], Vec::as_slice)
    }

    /// Whoever fills in an object also fills in the objects its properties hold.
    pub fn spread_bindings(&mut self) {
        self.spread(|u| &mut u.bound);
        self.spread(|u| &mut u.rendered);
    }

    fn spread(&mut self, flag: fn(&mut TypeUse) -> &mut bool) {
        let mut queue: Vec<TypeRef<'a>> = self.types.iter_mut().filter_map(|(t, u)| flag(u).then_some(*t)).collect();
        while let Some(t) = queue.pop() {
            for m in t.members().all.iter().filter(|m| m.is_property()) {
                let mut inner = vec![m.ty];
                while let Some(ty) = inner.pop() {
                    inner.extend(ty.element());
                    inner.extend(ty.args().iter().copied());
                    if let Some(d) = ty.def().filter(|d| d.is_source()) {
                        if !std::mem::replace(flag(self.types.entry(d).or_default()), true) {
                            queue.push(d);
                        }
                    }
                }
            }
        }
    }

    pub fn merge(mut self, other: &Usage<'a>) -> Usage<'a> {
        for (&k, v) in &other.members {
            let u = self.members.entry(k).or_default();
            u.reads += v.reads;
            u.writes += v.writes;
            u.late_writes += v.late_writes;
            u.outside += v.outside;
            u.outside_reads += v.outside_reads;
            u.outside_writes += v.outside_writes;
            u.derived += v.derived;
            u.results += v.results;
            u.by_ref |= v.by_ref;
            u.initializer_writes += v.initializer_writes;
            u.through_instance |= v.through_instance;
            u.updated += v.updated;
            u.filled += v.filled;
            u.drained += v.drained;
            u.base_reads += v.base_reads;
            u.base_writes += v.base_writes;
            u.sequences += v.sequences;
            u.deconstructed += v.deconstructed;
            u.components |= v.components;
            u.out_discarded += v.out_discarded;
            u.out_used += v.out_used;
        }
        for (&k, v) in &other.types {
            let u = self.types.entry(k).or_default();
            u.mentions += v.mentions;
            u.created += v.created;
            u.derived += v.derived;
            u.reflective += v.reflective;
            u.bound |= v.bound;
            u.rendered |= v.rendered;
            u.as_type |= v.as_type;
            u.needs_unsealed |= v.needs_unsealed;
            u.by_value |= v.by_value;
        }
        self.unresolved.extend(&other.unresolved);
        for (&k, v) in &other.implementations {
            self.implementations.entry(k).or_default().extend(v);
        }
        self
    }

    /// Whether a signature that other assemblies can see mentions the type.
    pub fn exposed(&self, t: TypeRef<'a>) -> bool {
        let exposed = self.exposed.get_or_init(|| {
            let mut found = FxHashSet::default();
            for t in t.assembly.types.get().into_iter().flatten().filter(|t| t.is_externally_visible()) {
                let own = t.base().into_iter().chain(t.interfaces().iter().copied());
                // The type of an enum member is the enum.
                let members = t.members().all.iter().filter(|m| m.is_externally_visible() && !t.is_enum());
                let methods = t.members().all.iter().filter(|m| m.is_externally_visible());
                let parameters = t.type_params.get().into_iter().flat_map(|p| p.iter()).chain(methods.flat_map(|m| m.type_params.iter()));
                let limits: Vec<Ty<'a>> = parameters.flat_map(|p| p.constraints().types.iter().copied()).collect();
                let mut queue: Vec<Ty<'a>> =
                    limits.into_iter().chain(own.chain(members.flat_map(|m| std::iter::once(m.ty).chain(m.params.iter().map(|p| p.ty))))).collect();
                while let Some(ty) = queue.pop() {
                    queue.extend(ty.element());
                    queue.extend(ty.args().iter().copied());
                    found.extend(std::iter::successors(ty.def(), |d| d.container));
                }
            }
            found
        });
        exposed.contains(&t)
    }

    pub fn collect(model: &Model<'a>) -> Usage<'a> {
        let mut usage = Usage::default();
        for (node, info) in model.nodes() {
            let creation = node.is_any(&[
                Kind::ObjectCreationExpression,
                Kind::ImplicitObjectCreationExpression,
                Kind::ConstructorInitializer,
                Kind::PrimaryConstructorBaseType,
                Kind::Attribute,
            ]);
            let named = node.is_any(&[Kind::Identifier, Kind::GenericName]) || creation;
            let operator = node.is_any(&[
                Kind::ElementAccessExpression,
                Kind::ElementBindingExpression,
                Kind::BinaryExpression,
                Kind::PrefixUnaryExpression,
                Kind::PostfixUnaryExpression,
                Kind::CastExpression,
                Kind::AssignmentExpression,
            ]);
            if named && !creation && (info.sym == Sym::None && info.ty.is_error() || info.flags & GUESS != 0) {
                usage.unresolved.insert(crate::semantic::world::name_and_arity(node).0);
            }
            let whole = match node.kind() {
                Kind::BinaryExpression if matches!(node.op(), "==" | "!=") => node.left(),
                Kind::AssignmentExpression if node.left().is_some_and(|l| l.is(Kind::TupleExpression) || l.text().starts_with("var (")) => node.right(),
                _ => None,
            };
            if let Some(t) = whole.and_then(|w| model.ty(w).def()).filter(|t| t.is_source() && t.is_record()) {
                let null = node.right().is_some_and(|r| r.is(Kind::NullLiteral));
                usage.types.entry(t).or_default().by_value |= !null;
            }
            match info.sym {
                Sym::Member(m) if (named || operator) && m.is_source() => usage.member_use(model, node, m, creation),
                Sym::Type(t) if t.is_source() && node.is_any(&[Kind::Identifier, Kind::GenericName]) => usage.type_use(model, node, t),
                _ => {}
            }
            if creation {
                if let Some(t) = info.ty.def().filter(|t| t.is_source()) {
                    usage.types.entry(t).or_default().created += 1;
                }
            }
        }
        for each in model.file.root().walk().filter(|n| n.is(Kind::ForeachStatement)) {
            // `foreach` calls the enumerator pattern without naming it.
            let Some(e) = each.expr() else { continue };
            let names = if each.has(Kind::KwAwait) { ["GetAsyncEnumerator", "MoveNextAsync"] } else { ["GetEnumerator", "MoveNext"] };
            let Some(get) = model.project.lookup(model.ty(e), names[0]).into_iter().find(|f| f.member.params.is_empty()) else { continue };
            usage.pattern_use(model, each, get.member);
            for name in [names[1], "Current"] {
                if let Some(f) = model.project.lookup(get.member.ty, name).into_iter().find(|f| f.member.params.is_empty()) {
                    usage.pattern_use(model, each, f.member);
                }
            }
        }
        for (_, t) in model.declared_types() {
            let shown = ["DebuggerDisplayAttribute"].iter().filter_map(|a| t.attribute(a)).flat_map(|a| &a.args);
            for arg in shown {
                let crate::semantic::symbol::AttrValue::Const(crate::semantic::symbol::Const::Str(text)) = arg else { continue };
                for hole in text.split('{').skip(1).filter_map(|h| h.split('}').next()) {
                    for word in hole.split(|c: char| !c.is_alphanumeric() && c != '_') {
                        t.members().named(word).iter().for_each(|m| usage.members.entry(m).or_default().reads += 1);
                    }
                }
            }
        }
        for (_, t) in model.declared_types() {
            if model.project.base_chain(t.self_ty()).filter_map(Ty::def).any(|b| b.name == "PageModel") {
                usage.types.entry(t).or_default().rendered = true;
            }
        }
        // Constructors without an initializer call the parameterless base constructor.
        for (_, t) in model.declared_types() {
            for m in &t.members().all {
                // Members of partial types are visited once, from the file that declares them.
                if m.decl.is_some_and(|d| std::ptr::eq(d.file(), model.file)) {
                    for base in model.project.implemented(m).into_iter().filter(|b| b.member.is_source()) {
                        usage.implementations.entry(base.member).or_default().push(m);
                    }
                }
            }
            let Some(base) = t.base().and_then(Ty::def).filter(|b| b.is_source()) else { continue };
            if let Some(c) = base.members().named(".ctor").iter().find(|c| c.params.iter().all(|p| p.is_optional())) {
                let u = usage.members.entry(c).or_default();
                u.reads += 1;
                u.outside += 1;
                u.derived += 1;
            }
        }
        usage
    }

    fn pattern_use(&mut self, model: &Model<'a>, node: Node<'a>, m: MemberRef<'a>) {
        if m.is_source() {
            let outside = u32::from(!encloses(m.container, model.enclosing_type(node)));
            let u = self.members.entry(m).or_default();
            u.reads += 1;
            u.results += 1;
            u.outside += outside;
            u.outside_reads += outside;
        }
    }

    fn type_use(&mut self, model: &Model<'a>, node: Node<'a>, t: TypeRef<'a>) {
        let own = t.decls.get().is_some_and(|d| d.iter().any(|d| d.contains(node)));
        let u = self.types.entry(t).or_default();
        if !own {
            u.mentions += 1;
        }
        let whole = access_expression(node);
        u.as_type |= !own && !whole.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(whole));
        let context = || node.ancestors().take_while(|a| !a.is(Kind::TypeArgumentList));
        u.needs_unsealed |= context().take(4).any(|a| match a.kind() {
            Kind::TypeConstraint | Kind::AndPattern => true,
            Kind::CastExpression | Kind::AsExpression | Kind::IsExpression | Kind::IsPatternExpression => {
                a.expr().is_some_and(|e| !e.contains(node) && model.ty(e).def().is_some_and(|i| i.is_interface() && !lists_interface(t, i)))
            }
            _ => false,
        });
        for a in node.ancestors().take(6) {
            match a.kind() {
                Kind::BaseList if model.type_at(a.parent().unwrap_or(a)).is_some() => u.derived += 1,
                Kind::TypeArgumentList | Kind::TypeofExpression => {
                    u.reflective += 1;
                    // `[JsonSerializable(typeof(T))]`
                    u.bound |= a.is(Kind::TypeofExpression) && a.ancestor(Kind::Attribute).is_some();
                    let generic = a.parent().filter(|_| a.is(Kind::TypeArgumentList));
                    u.bound |= generic.is_some_and(|g| match model.sym(g) {
                        Sym::Member(m) => !m.is_source() && m.kind == MemberKind::Method && m.container.namespace != "System.Linq",
                        Sym::Type(t) => t.name == "DbSet" && !t.is_source(),
                        _ => false,
                    });
                }
                _ if a.kind().is_type() => continue,
                _ => {}
            }
            break;
        }
    }

    fn member_use(&mut self, model: &Model<'a>, node: Node<'a>, m: MemberRef<'a>, creation: bool) {
        // A recursive call does not keep a method alive.
        let inside_itself = m.decl.is_some_and(|d| d.contains(node)) && m.kind == MemberKind::Method;
        if inside_itself {
            let expression = access_expression(node);
            let discarded = expression.parent().is_some_and(|c| c.is(Kind::InvocationExpression) && c.parent_kind() == Kind::ExpressionStatement);
            self.members.entry(m).or_default().results += u32::from(!discarded);
            return;
        }
        let expression = access_expression(node);
        let access = if creation { Access::Read } else { access_of(expression) };
        let from = model.enclosing_type(node);
        let u = self.members.entry(m).or_default();
        // `field += 1;` keeps what it reads to itself, while a property would run its getter.
        let statement = expression.outer_paren().parent().is_some_and(|p| p.parent_kind() == Kind::ExpressionStatement);
        let accumulates = access == Access::ReadWrite && m.is_field() && statement;
        if access != Access::Write && !accumulates {
            u.reads += 1;
        }
        if access != Access::Read {
            u.writes += 1;
            if !early_write(model, expression, m) {
                u.late_writes += 1;
            }
        }
        if expression.is(Kind::MemberAccessExpression) && expression.expr().is_some_and(|e| e.is(Kind::Base)) {
            u.base_reads += u32::from(access != Access::Write);
            u.base_writes += u32::from(access != Access::Read);
        }
        u.by_ref |= access == Access::Ref;
        let value = if m.kind == MemberKind::Method { expression.parent().filter(|p| p.is(Kind::InvocationExpression)) } else { Some(expression) };
        if access == Access::Read && value.is_some_and(|v| sequence_use_through(model, v)) {
            u.sequences += 1;
        }
        if collection_update(expression) {
            u.updated += 1;
        }
        match collection_statement(expression) {
            Some(true) => u.filled += 1,
            Some(false) => u.drained += 1,
            None => {}
        }
        let initializer = expression
            .parent()
            .is_some_and(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(expression) && p.parent_kind() == Kind::InitializerExpression);
        let function = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration());
        let derived_constructor = function.is_some_and(|f| f.is(Kind::ConstructorDeclaration))
            && from.is_some_and(|f| f != m.container && derives(f, m.container))
            && (expression.is(Kind::Identifier) || expression.expr().is_some_and(|e| e.is_any(&[Kind::This, Kind::Base])));
        u.initializer_writes += u32::from((initializer || derived_constructor) && access == Access::Write);
        u.through_instance |= match expression.kind() {
            Kind::MemberAccessExpression => !expression.expr().is_some_and(|r| matches!(model.sym(r), Sym::Type(_) | Sym::Namespace(_))),
            Kind::MemberBindingExpression => true,
            // Object initializers and property patterns name the member on a value as well.
            _ => expression.parent().is_some_and(|p| {
                p.is(Kind::Subpattern)
                    || p.parent_kind() == Kind::Subpattern
                    || p.is(Kind::AssignmentExpression) && p.parent_kind() == Kind::InitializerExpression
            }),
        };
        if !encloses(m.container, from) {
            u.outside += 1;
            u.outside_reads += u32::from(access != Access::Write);
            u.outside_writes += u32::from(access != Access::Read);
            if from.is_some_and(|f| derives(f, m.container) && protected_access(model, node, expression, m, f)) {
                u.derived += 1;
            }
        }
        if m.kind == MemberKind::Method {
            let call = expression.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(expression));
            let mut outer = call.unwrap_or(expression);
            while let Some(p) = outer.parent().filter(|p| p.is_any(&[Kind::ConditionalAccessExpression, Kind::AwaitExpression, Kind::ParenthesizedExpression]))
            {
                outer = p;
            }
            if call.is_none() || outer.parent_kind() != Kind::ExpressionStatement {
                u.results += 1;
            }
            if let Some(kept) = call.and_then(kept_components) {
                u.deconstructed += 1;
                u.components |= kept;
            }
            if let Some(call) = call {
                for (i, arg) in call.args().enumerate() {
                    let Some(param) = m.param_for(i) else { continue };
                    if !param.flags.has(Flags::OUT) {
                        continue;
                    }
                    let discard = arg.has_modifier("out") && arg.expr().is_some_and(|e| e.unparen().text() == "_");
                    if discard {
                        u.out_discarded += 1;
                    } else {
                        u.out_used += 1;
                    }
                }
            }
        }
    }
}

/// C# allows protected access only through `this`, `base` or a receiver of the accessing type.
fn protected_access<'a>(model: &Model<'a>, node: Node<'a>, expression: Node<'a>, m: MemberRef<'a>, from: TypeRef<'a>) -> bool {
    if m.kind == MemberKind::Constructor {
        return node.is_any(&[Kind::ConstructorInitializer, Kind::PrimaryConstructorBaseType]);
    }
    if m.is_static() {
        return true;
    }
    let receiver = match expression.kind() {
        Kind::MemberAccessExpression => expression.expr(),
        Kind::MemberBindingExpression => expression.ancestor(Kind::ConditionalAccessExpression).and_then(Node::expr),
        // Object initializers name members of the created type.
        _ => match expression.parent().and_then(Node::parent).filter(|p| p.is(Kind::InitializerExpression)) {
            Some(initializer) => return model.ty(initializer).def().is_some_and(|t| derives(t, from)),
            None => return true,
        },
    };
    receiver.is_some_and(|r| r.is_any(&[Kind::This, Kind::Base]) || model.ty(r).def().is_some_and(|t| derives(t, from)))
}

/// A write a `readonly` field allows: directly in a constructor of the same type, on `this`.
fn early_write<'a>(model: &Model<'a>, expression: Node<'a>, m: MemberRef<'a>) -> bool {
    if expression.is(Kind::MemberAccessExpression) && !expression.expr().is_some_and(|e| e.is(Kind::This) || model.is_type_name(e)) {
        return false;
    }
    if expression.parent().and_then(Node::parent).is_some_and(|p| p.is(Kind::InitializerExpression)) {
        return false;
    }
    let owner = expression.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration());
    let constructor = owner.filter(|o| o.is(Kind::ConstructorDeclaration)).and_then(|o| model.member_at(o));
    constructor.is_some_and(|c| c.container == m.container && c.flags.has(Flags::STATIC) == m.is_static())
}

/// `list.Add(x);` is `true`, `list.Clear();` is `false`, and anything that looks at the content is `None`.
fn collection_statement<'a>(expression: Node<'a>) -> Option<bool> {
    let parent = expression.parent()?;
    match parent.kind() {
        Kind::MemberAccessExpression => {
            parent.parent().filter(|c| c.is(Kind::InvocationExpression) && c.parent_kind() == Kind::ExpressionStatement)?;
            match parent.name()?.text() {
                "Add" | "AddRange" | "Insert" | "InsertRange" | "Push" | "Enqueue" | "TryAdd" | "AddFirst" | "AddLast" => Some(true),
                "Clear" | "Remove" | "RemoveAt" | "RemoveAll" | "RemoveRange" => Some(false),
                _ => None,
            }
        }
        Kind::ElementAccessExpression => {
            let statement = parent.parent().is_some_and(|a| a.is(Kind::AssignmentExpression) && a.op() == "=" && a.parent_kind() == Kind::ExpressionStatement);
            (statement && access_of(parent) == Access::Write).then_some(true)
        }
        _ => None,
    }
}

/// Whether an expression that names a collection changes it or hands it to code that could.
/// The components, as bits, that `var (a, _) = call` keeps.
fn kept_components<'a>(call: Node<'a>) -> Option<u64> {
    let left = call.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.right() == Some(call))?.left()?;
    let text = left.text();
    let inner = text.strip_prefix("var").unwrap_or(text).trim_start().strip_prefix('(')?.strip_suffix(')')?;
    if inner.contains(['(', '[', '<', '/', '"']) {
        return None;
    }
    let kept = |part: &str| !matches!(part.trim(), "_" | "var _");
    Some(inner.split(',').enumerate().filter(|(i, part)| *i < 64 && kept(part)).fold(0, |bits, (i, _)| bits | 1 << i))
}

pub fn collection_update<'a>(expression: Node<'a>) -> bool {
    const MUTATORS: &[&str] = &[
        "Add",
        "AddRange",
        "AddFirst",
        "AddLast",
        "Append",
        "Clear",
        "Remove",
        "RemoveAt",
        "RemoveAll",
        "RemoveRange",
        "RemoveWhere",
        "RemoveFirst",
        "RemoveLast",
        "Insert",
        "InsertRange",
        "Push",
        "PushRange",
        "Enqueue",
        "TryAdd",
        "TryRemove",
        "TryUpdate",
        "GetOrAdd",
        "AddOrUpdate",
        "UnionWith",
        "IntersectWith",
        "ExceptWith",
        "SymmetricExceptWith",
        "Sort",
        "Reverse",
    ];
    let Some(parent) = expression.parent() else { return false };
    match parent.kind() {
        Kind::MemberAccessExpression => parent.name().is_some_and(|n| MUTATORS.contains(&n.text())),
        Kind::ConditionalAccessExpression => {
            parent.descendants().any(|n| n.is(Kind::MemberBindingExpression) && n.name().is_some_and(|n| MUTATORS.contains(&n.text())))
        }
        Kind::ElementAccessExpression => access_of(parent) != Access::Read,
        Kind::ForeachStatement | Kind::IsPatternExpression | Kind::IsExpression | Kind::ParenthesizedExpression => false,
        Kind::BinaryExpression => parent.op() == "??",
        // Arguments, assignments, `return`, initializers: someone else holds it from here on.
        _ => true,
    }
}
