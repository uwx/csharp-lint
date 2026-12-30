//! Binds the bodies of a file: every expression gets a type, symbol and constant.
//!
//! Binding never fails. Anything unresolvable (usually output of source generators) gets an error
//! type that converts to everything, so rules stay quiet instead of guessing.

mod expr;
mod overload;

use super::constant;
use super::declare;
use super::relations::Found;
use super::symbol::*;
use super::ty::{Ann, Ty, TyKind};
use super::world::{Env, Named, Project, identifier};
use crate::syntax::{Field, Kind, Node, SourceFile};
use rustc_hash::FxHashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalKind {
    Local,
    Const,
    Parameter,
    LambdaParameter,
    Foreach,
    Using,
    Catch,
    Pattern,
    Out,
    /// Query range variable.
    Range,
    /// Implicit `value` of a setter.
    Value,
    /// The C# 14 `field` keyword.
    BackingField,
    Deconstruction,
    Fixed,
}

pub struct Local<'a> {
    pub name: &'a str,
    pub kind: LocalKind,
    pub ty: Ty<'a>,
    /// Declaring node: declarator, parameter, pattern, designation identifier, ...
    pub decl: Node<'a>,
    pub flags: Flags,
    pub constant: Option<Const>,
}

pub type LocalRef<'a> = &'a Local<'a>;

impl PartialEq for Local<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for Local<'_> {}
impl Hash for Local<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}
impl std::fmt::Debug for Local<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

impl<'a> Local<'a> {
    pub fn is_parameter(&self) -> bool {
        matches!(self.kind, LocalKind::Parameter | LocalKind::LambdaParameter | LocalKind::Value)
    }
    /// Function<'a>-like node or block that owns the variable.
    pub fn function(&self) -> Option<Node<'a>> {
        self.decl.ancestors().find(|n| {
            matches!(
                n.kind(),
                Kind::LambdaExpression | Kind::AnonymousMethodExpression | Kind::LocalFunctionStatement | Kind::AccessorDeclaration | Kind::GlobalStatement
            ) || n.kind().is_member_declaration()
                || n.kind().is_type_declaration()
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sym<'a> {
    None,
    Local(LocalRef<'a>),
    Member(MemberRef<'a>),
    Type(TypeRef<'a>),
    Param(TypeParamRef<'a>),
    Namespace(&'a str),
}

impl<'a> Sym<'a> {
    pub fn is_some(self) -> bool {
        self != Sym::None
    }
    pub fn member(self) -> Option<MemberRef<'a>> {
        match self {
            Sym::Member(m) => Some(m),
            _ => None,
        }
    }
    pub fn local(self) -> Option<LocalRef<'a>> {
        match self {
            Sym::Local(l) => Some(l),
            _ => None,
        }
    }
}

/// The best candidate was chosen although no overload applied.
pub const GUESS: u8 = 1;
/// Extension method called with instance syntax.
pub const REDUCED: u8 = 2;
/// `params` expanded form.
pub const EXPANDED: u8 = 4;
/// The expression names a type, not a value.
pub const TYPE_NAME: u8 = 8;
pub const METHOD_GROUP: u8 = 16;

#[derive(Clone, Copy, Debug)]
pub struct Info<'a> {
    pub ty: Ty<'a>,
    /// Type the expression is converted to by its context; equals `ty` when unconverted.
    pub target: Ty<'a>,
    pub sym: Sym<'a>,
    pub constant: Option<&'a Const>,
    /// Constructed type the member was found in.
    pub owner: Ty<'a>,
    /// Type arguments of a generic method call, explicit or inferred.
    pub type_args: &'a [Ty<'a>],
    pub flags: u8,
}

/// Binding results of one file.
pub struct Model<'a> {
    pub project: &'a Project<'a>,
    pub file: &'a SourceFile,
    index: Vec<u32>,
    infos: Vec<Info<'a>>,
    locals: FxHashMap<u32, LocalRef<'a>>,
    /// Type or member owning each bound body; used to find the enclosing symbol of a node.
    members: FxHashMap<u32, MemberRef<'a>>,
    types: FxHashMap<u32, TypeRef<'a>>,
}

impl<'a> Model<'a> {
    pub fn info(&self, node: Node<'a>) -> Option<&Info<'a>> {
        let i = *self.index.get(node.id() as usize)?;
        (i != 0).then(|| &self.infos[i as usize - 1])
    }

    /// Natural type of an expression, or the type denoted by type syntax.
    pub fn ty(&self, node: Node<'a>) -> Ty<'a> {
        self.info(node).map_or_else(|| Ty::error(self.project.world), |i| i.ty)
    }

    /// Type after the implicit conversion applied by the context.
    pub fn converted(&self, node: Node<'a>) -> Ty<'a> {
        self.info(node).map_or_else(|| Ty::error(self.project.world), |i| i.target)
    }

    pub fn sym(&self, node: Node<'a>) -> Sym<'a> {
        match self.info(node) {
            Some(i) if i.sym != Sym::None => i.sym,
            _ => match node.kind() {
                Kind::ParenthesizedExpression => node.expr().map_or(Sym::None, |e| self.sym(e)),
                Kind::ConditionalAccessExpression => node.child(Field::Value).map_or(Sym::None, |e| self.sym(e)),
                Kind::PostfixUnaryExpression if node.op() == "!" => node.expr().map_or(Sym::None, |e| self.sym(e)),
                _ => Sym::None,
            },
        }
    }

    pub fn member(&self, node: Node<'a>) -> Option<MemberRef<'a>> {
        self.sym(node).member()
    }

    /// The resolved method of an invocation; `None` for guesses.
    pub fn call(&self, node: Node<'a>) -> Option<MemberRef<'a>> {
        let info = self.info(node)?;
        if info.flags & GUESS != 0 { None } else { info.sym.member() }
    }

    /// How many of the parameters of `m` come before the first argument: one where the receiver of an extension fills it.
    pub fn receiver_parameters(&self, call: Node<'a>, m: MemberRef<'a>) -> usize {
        let Some(callee) = call.expr().filter(|_| m.is_extension()) else { return 0 };
        let receiver = if callee.is(Kind::MemberAccessExpression) { callee.expr() } else { return usize::from(callee.is(Kind::MemberBindingExpression)) };
        // `Vector.F()` of `extension(Vector) { static … }` against `Extensions.F(vector)`.
        usize::from(
            receiver.is_some_and(|r| !self.is_type_name(r) || m.flags.has(Flags::RECEIVER_STATIC) && !matches!(self.sym(r), Sym::Type(t) if t == m.container)),
        )
    }

    pub fn local(&self, node: Node<'a>) -> Option<LocalRef<'a>> {
        self.sym(node).local()
    }

    pub fn constant(&self, node: Node<'a>) -> Option<&'a Const> {
        self.info(node)?.constant
    }

    pub fn flags(&self, node: Node<'a>) -> u8 {
        self.info(node).map_or(0, |i| i.flags)
    }

    /// The expression names a type (`Console` in `Console.Out`).
    pub fn is_type_name(&self, node: Node<'a>) -> bool {
        node.is(Kind::PredefinedType) || self.flags(node) & TYPE_NAME != 0
    }

    /// Variable declared at a declaration node.
    pub fn declared(&self, node: Node<'a>) -> Option<LocalRef<'a>> {
        self.locals.get(&node.id()).copied()
    }

    pub fn locals(&self) -> impl Iterator<Item = LocalRef<'a>> {
        self.locals.values().copied()
    }

    pub fn member_at(&self, decl: Node<'a>) -> Option<MemberRef<'a>> {
        self.members.get(&decl.id()).copied()
    }

    pub fn type_at(&self, decl: Node<'a>) -> Option<TypeRef<'a>> {
        self.types.get(&decl.id()).copied()
    }

    /// Type declarations of this file.
    pub fn declared_types(&self) -> impl Iterator<Item = (Node<'a>, TypeRef<'a>)> {
        self.types.iter().map(|(id, t)| (self.file.node(*id), *t))
    }

    /// Innermost member or local function containing `node`.
    pub fn enclosing_member(&self, node: Node<'a>) -> Option<MemberRef<'a>> {
        std::iter::once(node).chain(node.ancestors()).find_map(|n| self.member_at(n))
    }

    pub fn enclosing_type(&self, node: Node<'a>) -> Option<TypeRef<'a>> {
        node.ancestors().find_map(|n| self.type_at(n))
    }

    /// Every bound node with its info, in source order.
    pub fn nodes(&self) -> impl Iterator<Item = (Node<'a>, &Info<'a>)> {
        self.index.iter().enumerate().filter(|(_, i)| **i != 0).map(|(id, i)| (self.file.node(id as u32), &self.infos[*i as usize - 1]))
    }

    pub fn nullable_at(&self, node: Node<'a>) -> crate::project::Nullable {
        self.project.nullable_at(self.file, node.start())
    }
}

#[derive(Clone, Copy)]
enum Entry<'a> {
    Local(LocalRef<'a>),
    Function(MemberRef<'a>),
}

#[derive(Default)]
struct Function<'a> {
    /// Declared return type after unwrapping `async`; `None` while inferring a lambda.
    result: Option<Ty<'a>>,
    /// Every returned expression.
    returns: Vec<Node<'a>>,
    yields: Option<Ty<'a>>,
}

struct LambdaResult<'a> {
    /// Best common type of returned values; `None` when nothing is returned.
    ty: Option<Ty<'a>>,
    returns: Vec<Node<'a>>,
    /// An expression body that is also valid as a statement.
    statement_like: bool,
}

pub(super) struct Binder<'a> {
    project: &'a Project<'a>,
    file: &'a SourceFile,
    env_scope: usize,
    enclosing: Option<TypeRef<'a>>,
    member: Option<MemberRef<'a>>,
    generics: Vec<TypeParamRef<'a>>,
    scope: Vec<Entry<'a>>,
    functions: Vec<Function<'a>>,
    index: Vec<u32>,
    infos: Vec<Info<'a>>,
    locals: FxHashMap<u32, LocalRef<'a>>,
    members: FxHashMap<u32, MemberRef<'a>>,
    types: FxHashMap<u32, TypeRef<'a>>,
    lambdas: FxHashMap<(u32, Vec<Ty<'a>>), Rc<LambdaResult<'a>>>,
    /// Parameter types the infos inside a lambda currently reflect.
    lambda_state: FxHashMap<u32, Vec<Ty<'a>>>,
    /// Receiver type for `.x` in a conditional access chain.
    conditional: Vec<Ty<'a>>,
}

/// Binds one file. All projects must be declared.
pub fn bind<'a>(project: &'a Project<'a>, file: &'a SourceFile) -> Model<'a> {
    let mut binder = Binder {
        project,
        file,
        env_scope: 0,
        enclosing: None,
        member: None,
        generics: Vec::new(),
        scope: Vec::new(),
        functions: Vec::new(),
        index: vec![0; file.node_count()],
        infos: Vec::with_capacity(file.node_count() / 3),
        locals: FxHashMap::default(),
        members: FxHashMap::default(),
        types: FxHashMap::default(),
        lambdas: FxHashMap::default(),
        lambda_state: FxHashMap::default(),
        conditional: Vec::new(),
    };
    binder.file();
    Model { project, file, index: binder.index, infos: binder.infos, locals: binder.locals, members: binder.members, types: binder.types }
}

impl<'a> Binder<'a> {
    fn env(&self) -> Env<'a, '_> {
        Env { project: self.project, scope: self.env_scope, enclosing: self.enclosing, method_params: &self.generics, shallow: false }
    }

    fn special(&self, s: Special) -> Ty<'a> {
        self.project.special(s)
    }

    // ---- recording ----

    fn slot(&mut self, node: Node<'a>) -> &mut Info<'a> {
        let i = self.index[node.id() as usize];
        if i != 0 {
            return &mut self.infos[i as usize - 1];
        }
        self.infos.push(Info {
            ty: Ty::error(self.project.world),
            target: Ty::error(self.project.world),
            sym: Sym::None,
            constant: None,
            owner: Ty::error(self.project.world),
            type_args: &[],
            flags: 0,
        });
        self.index[node.id() as usize] = self.infos.len() as u32;
        let last = self.infos.len() - 1;
        &mut self.infos[last]
    }

    fn info(&self, node: Node<'a>) -> Option<&Info<'a>> {
        let i = self.index[node.id() as usize];
        (i != 0).then(|| &self.infos[i as usize - 1])
    }

    fn set(&mut self, node: Node<'a>, ty: Ty<'a>, sym: Sym<'a>) -> Ty<'a> {
        let owner = Ty::error(self.project.world);
        let info = self.slot(node);
        *info = Info { ty, target: ty, sym, constant: None, owner, type_args: &[], flags: 0 };
        ty
    }

    fn set_constant(&mut self, node: Node<'a>, value: Option<Const>) {
        if let Some(value) = value {
            self.slot(node).constant = Some(self.project.world.arena.alloc(value));
        }
    }

    fn known_ty(&self, node: Node<'a>) -> Ty<'a> {
        self.info(node).map_or_else(|| Ty::error(self.project.world), |i| i.ty)
    }

    /// Resolves type syntax and records the symbol of every name in it.
    fn type_syntax(&mut self, node: Node<'a>) -> Ty<'a> {
        let ty = self.env().ty(node);
        self.set(node, ty, Sym::None);
        self.record_type_names(node);
        ty
    }

    fn record_type_names(&mut self, node: Node<'a>) {
        match node.kind() {
            Kind::Identifier | Kind::GenericName | Kind::QualifiedName | Kind::AliasQualifiedName => {
                let named = self.env().name(node);
                let ty = self.env().ty(node);
                let sym = match named {
                    Some(Named::Type(t)) => Sym::Type(t),
                    Some(Named::Alias(t)) => t.def().map_or(Sym::None, Sym::Type),
                    Some(Named::Param(p)) => Sym::Param(p),
                    Some(Named::Namespace(n)) => Sym::Namespace(n),
                    None => Sym::None,
                };
                self.set(node, ty, sym);
                if let Some(name) = node.name() {
                    if !node.is(Kind::GenericName) {
                        self.set(name, ty, sym);
                    }
                }
                if let Some(q) = node.child(Field::Qualifier) {
                    self.record_type_names(q);
                }
                let generic = if node.is(Kind::GenericName) { Some(node) } else { node.name().filter(|n| n.is(Kind::GenericName)) };
                for arg in generic.and_then(|g| g.find(Kind::TypeArgumentList)).into_iter().flat_map(Node::named) {
                    self.type_syntax(arg);
                }
            }
            Kind::ArrayRankSpecifier => {
                for e in node.named() {
                    self.value(e);
                }
            }
            Kind::PredefinedType | Kind::ImplicitType => {}
            _ => {
                for child in node.named() {
                    if child.kind().is_type() && child.field() != Field::Name {
                        self.type_syntax(child);
                    } else if !child.is(Kind::Identifier) {
                        self.record_type_names(child);
                    }
                }
            }
        }
    }

    // ---- scopes ----

    fn declare(&mut self, name: &'a str, kind: LocalKind, ty: Ty<'a>, decl: Node<'a>) -> LocalRef<'a> {
        self.declare_with(name, kind, ty, decl, Flags::default(), None)
    }

    fn declare_with(&mut self, name: &'a str, kind: LocalKind, ty: Ty<'a>, decl: Node<'a>, flags: Flags, constant: Option<Const>) -> LocalRef<'a> {
        let local: LocalRef<'a> = self.project.world.arena.alloc(Local { name, kind, ty, decl, flags, constant });
        self.locals.insert(decl.id(), local);
        self.scope.push(Entry::Local(local));
        local
    }

    fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let depth = self.scope.len();
        let result = f(self);
        self.scope.truncate(depth);
        result
    }

    fn find_local(&self, name: &str) -> Option<Entry<'a>> {
        self.scope.iter().rev().copied().find(|e| match e {
            Entry::Local(l) => l.name == name,
            Entry::Function(f) => f.name == name,
        })
    }

    // ---- file and declarations ----

    fn file(&mut self) {
        let root = self.file.root();
        for scope in 0..self.project.scopes_of(self.file).len() {
            self.env_scope = scope;
            let node = self.project.scopes_of(self.file)[scope].node;
            let holder = if node.is(Kind::NamespaceDeclaration) { node.body().unwrap_or(node) } else { node };
            for u in holder.find_all(Kind::UsingDirective) {
                self.using_directive(u, scope);
            }
            for list in holder.find_all(Kind::AttributeList) {
                self.attribute_list(list);
            }
        }
        for t in self.project.types.get().into_iter().flatten().copied() {
            for decl in t.decls.get().into_iter().flatten() {
                if std::ptr::eq(decl.file(), self.file) {
                    self.types.insert(decl.id(), t);
                    if !decl.is(Kind::CompilationUnit) {
                        self.type_declaration(t, *decl);
                    }
                }
            }
        }
        if root.has(Kind::GlobalStatement) {
            self.env_scope = 0;
            self.enclosing = self.types.get(&0).copied();
            self.generics.clear();
            self.scope.clear();
            let string = self.special(Special::String);
            let args = Ty::array(self.project.world, string, 1);
            self.declare("args", LocalKind::Parameter, args, root);
            self.functions.push(Function { result: Some(self.special(Special::Int32)), ..Function::default() });
            let statements: Vec<Node<'a>> = root.find_all(Kind::GlobalStatement).filter_map(Node::first_named).collect();
            self.statements(&statements);
            self.functions.pop();
        }
    }

    fn using_directive(&mut self, node: Node<'a>, scope: usize) {
        let target =
            self.project.scopes_of(self.file).get(scope).and_then(|s| s.usings.get()).and_then(|u| u.iter().find(|u| u.node == Some(node))).map(|u| u.target);
        let Some(ty) = node.ty() else { return };
        match target {
            Some(super::world::UsingTarget::Namespace(n)) => {
                self.set(ty, Ty::error(self.project.world), Sym::Namespace(n));
            }
            _ => {
                // Do not mark sibling usings: directives cannot see each other.
                let env = Env { enclosing: None, method_params: &[], ..self.env() };
                let resolved = env.ty(ty);
                if let Some(d) = resolved.def() {
                    self.set(ty, resolved, Sym::Type(d));
                }
            }
        }
    }

    fn attribute_list(&mut self, list: Node<'a>) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            let ty = declare::attribute_type(&self.env(), name);
            self.record_type_names(name);
            if let Some(d) = ty.def() {
                self.set(name, ty, Sym::Type(d));
                let simple = if name.is_any(&[Kind::QualifiedName, Kind::AliasQualifiedName]) { name.name().unwrap_or(name) } else { name };
                self.set(simple, ty, Sym::Type(d));
            }
            let args: Vec<Node<'a>> = a.args().collect();
            let mut positional = Vec::new();
            for arg in &args {
                let Some(e) = arg.expr() else { continue };
                match arg.name().filter(|_| arg.has(Kind::Eq)) {
                    Some(n) => {
                        let found = self.project.lookup(ty, identifier(n)).into_iter().next();
                        let target = found.map_or_else(|| Ty::error(self.project.world), Found::ty);
                        if let Some(f) = found {
                            self.set(n, target, Sym::Member(f.member));
                        }
                        self.value(e);
                        self.coerce(e, target);
                    }
                    None => positional.push(*arg),
                }
            }
            let bound = self.arguments(positional.into_iter());
            let constructors = self.project.constructors(ty);
            let resolved = self.resolve(&constructors, &bound, &[]);
            self.set(a, ty, Sym::None);
            if let Some(r) = resolved {
                self.commit_call(a, &r, &bound, ty);
            }
        }
    }

    fn attributes(&mut self, node: Node<'a>) {
        for list in node.find_all(Kind::AttributeList).collect::<Vec<_>>() {
            self.attribute_list(list);
        }
    }

    fn type_declaration(&mut self, symbol: TypeRef<'a>, decl: Node<'a>) {
        self.env_scope = self.project.scope_at(decl);
        self.enclosing = Some(symbol);
        self.member = None;
        self.generics.clear();
        self.scope.clear();
        self.attributes(decl);
        self.type_parameters(decl);
        if let Some(ty) = decl.ty() {
            // Delegate return type.
            self.type_syntax(ty);
        }
        let primary = symbol.members().all.iter().find(|m| m.flags.has(Flags::PRIMARY) && m.kind == MemberKind::Constructor).copied();
        if decl.child(Field::Parameters).is_some() {
            if let Some(m) = primary.filter(|m| m.decl == Some(decl)) {
                self.members.insert(decl.child(Field::Parameters).map_or(0, Node::id), m);
            }
            self.parameters(decl, LocalKind::Parameter);
        } else if let Some(d) = primary.and_then(|p| p.decl) {
            // Another part of a partial type declares the primary constructor.
            for p in primary.into_iter().flat_map(|m| m.params) {
                self.declare_foreign(p, d);
            }
        }
        for base in decl.find(Kind::BaseList).into_iter().flat_map(Node::named) {
            if base.is(Kind::PrimaryConstructorBaseType) {
                let ty = base.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                self.creation_call(base, ty);
            } else {
                self.type_syntax(base);
            }
        }
        if decl.is(Kind::DelegateDeclaration) {
            return;
        }
        let by_decl: FxHashMap<u32, MemberRef<'a>> = symbol
            .members()
            .all
            .iter()
            .filter(|m| m.decl.is_some_and(|d| std::ptr::eq(d.file(), self.file)))
            .filter_map(|m| Some((m.decl?.id(), *m)))
            .collect();
        let depth = self.scope.len();
        for m in decl.body().into_iter().flat_map(Node::named).collect::<Vec<_>>() {
            if m.is(Kind::ExtensionDeclaration) {
                self.extension_block(m, &by_decl);
                continue;
            }
            if m.kind().is_type_declaration() {
                continue;
            }
            self.member_declaration(m, &by_decl);
            self.scope.truncate(depth);
            self.generics.clear();
        }
    }

    fn declare_foreign(&mut self, param: &Param<'a>, _decl: Node<'a>) {
        if let Some(d) = param.decl {
            let local: LocalRef<'a> = self.project.world.arena.alloc(Local {
                name: param.name,
                kind: LocalKind::Parameter,
                ty: param.ty,
                decl: d,
                flags: param.flags,
                constant: None,
            });
            self.scope.push(Entry::Local(local));
        }
    }

    fn extension_block(&mut self, node: Node<'a>, by_decl: &FxHashMap<u32, MemberRef<'a>>) {
        self.attributes(node);
        let depth = self.scope.len();
        let generics: Vec<TypeParamRef<'a>> = node
            .body()
            .into_iter()
            .flat_map(Node::named)
            .find_map(|m| by_decl.get(&m.id()))
            .map(|m| m.type_params.iter().copied().filter(|p| p.decl.is_some_and(|d| d.parent().and_then(Node::parent) == Some(node))).collect())
            .unwrap_or_default();
        self.generics = generics.clone();
        self.type_parameters(node);
        self.parameters(node, LocalKind::Parameter);
        let inner = self.scope.len();
        for m in node.body().into_iter().flat_map(Node::named).collect::<Vec<_>>() {
            self.member_declaration(m, by_decl);
            self.scope.truncate(inner);
            self.generics.clone_from(&generics);
        }
        self.scope.truncate(depth);
        self.generics.clear();
    }

    /// Attributes and constraints of the type parameters.
    fn type_parameters(&mut self, node: Node<'a>) {
        for p in node.child(Field::TypeParameters).into_iter().flat_map(|l| l.find_all(Kind::TypeParameter)) {
            self.attributes(p);
        }
        for c in node.find_all(Kind::TypeParameterConstraintsClause).collect::<Vec<_>>() {
            if let Some(n) = c.name() {
                if let Some(Named::Param(p)) = self.env().simple(self.file, identifier(n), 0) {
                    self.set(n, Ty::param(self.project.world, p), Sym::Param(p));
                }
            }
            for t in c.find_all(Kind::TypeConstraint).filter_map(Node::ty) {
                if !matches!(t.text(), "unmanaged" | "notnull") {
                    self.type_syntax(t);
                }
            }
        }
    }

    fn parameters(&mut self, node: Node<'a>, kind: LocalKind) {
        for p in node.params().collect::<Vec<_>>() {
            self.attributes(p);
            let ty = p.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
            if let Some(v) = p.child(Field::Value) {
                self.value(v);
                self.coerce(v, ty);
            }
            let flags = p.modifiers().fold(Flags::default(), |f, m| {
                f | match m.text() {
                    "ref" => Flags::REF,
                    "out" => Flags::OUT,
                    "in" => Flags::IN,
                    "params" => Flags::PARAMS,
                    "this" => Flags::THIS,
                    "readonly" => Flags::REF_READONLY,
                    _ => Flags::default(),
                }
            });
            if let Some(n) = p.name() {
                self.declare_with(identifier(n), kind, ty, p, flags, None);
            }
        }
    }

    fn member_declaration(&mut self, node: Node<'a>, by_decl: &FxHashMap<u32, MemberRef<'a>>) {
        let member = by_decl.get(&node.id()).copied();
        self.member = member;
        if let Some(m) = member {
            self.members.insert(node.id(), m);
            self.generics.extend(m.type_params.iter().filter(|p| !self.generics.contains(p)).copied().collect::<Vec<_>>());
        }
        self.attributes(node);
        if let Some(e) = node.find(Kind::ExplicitInterfaceSpecifier).and_then(Node::name) {
            self.type_syntax(e);
        }
        match node.kind() {
            Kind::FieldDeclaration | Kind::EventFieldDeclaration => {
                let Some(v) = node.find(Kind::VariableDeclaration) else { return };
                let ty = v.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                for d in v.find_all(Kind::VariableDeclarator).collect::<Vec<_>>() {
                    if let Some(m) = by_decl.get(&d.id()) {
                        self.members.insert(d.id(), m);
                        self.member = Some(m);
                    }
                    for a in d.args().filter_map(Node::expr).collect::<Vec<_>>() {
                        self.value(a);
                    }
                    if let Some(value) = d.child(Field::Value) {
                        self.initializer_value(value, ty);
                    }
                }
            }
            Kind::EnumMemberDeclaration => {
                if let Some(v) = node.child(Field::Value) {
                    self.value(v);
                    let int = self.enclosing.map_or(Special::Int32, |e| e.enum_underlying());
                    self.coerce(v, self.special(int));
                }
            }
            Kind::PropertyDeclaration | Kind::IndexerDeclaration | Kind::EventDeclaration => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                self.parameters(node, LocalKind::Parameter);
                if node.is(Kind::PropertyDeclaration) && self.project.info.lang_version.at_least(14) {
                    let flags = Flags::SYNTHESIZED;
                    let local: LocalRef<'a> =
                        self.project.world.arena.alloc(Local { name: "field", kind: LocalKind::BackingField, ty, decl: node, flags, constant: None });
                    self.scope.push(Entry::Local(local));
                }
                if let Some(v) = node.child(Field::Value) {
                    self.initializer_value(v, ty);
                }
                self.function_body(node.body(), Some(ty), false);
                for a in node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect::<Vec<_>>() {
                    self.attributes(a);
                    let getter = a.name().is_some_and(|n| n.is(Kind::KwGet));
                    let depth = self.scope.len();
                    if !getter {
                        self.declare_with("value", LocalKind::Value, ty, a, Flags::SYNTHESIZED, None);
                    }
                    let result = if getter { ty } else { self.special(Special::Void) };
                    self.function_body(a.body(), Some(result), false);
                    self.scope.truncate(depth);
                }
            }
            Kind::MethodDeclaration
            | Kind::OperatorDeclaration
            | Kind::ConversionOperatorDeclaration
            | Kind::ConstructorDeclaration
            | Kind::DestructorDeclaration => {
                let ty = match node.ty() {
                    Some(t) => self.type_syntax(t),
                    None => self.special(Special::Void),
                };
                self.type_parameters(node);
                self.parameters(node, LocalKind::Parameter);
                if let Some(init) = node.child(Field::Initializer) {
                    let own = self.enclosing.map_or_else(|| Ty::error(self.project.world), |t| t.self_ty());
                    let target = if init.has(Kind::This) { own } else { self.project.base_of(own).unwrap_or_else(|| Ty::error(self.project.world)) };
                    self.creation_call(init, target);
                }
                self.function_body(node.body(), Some(ty), node.has_modifier("async"));
            }
            _ => {}
        }
    }

    fn initializer_value(&mut self, value: Node<'a>, ty: Ty<'a>) {
        if value.is(Kind::InitializerExpression) {
            self.array_initializer(value, ty);
        } else {
            self.value(value);
            self.coerce(value, ty);
        }
    }

    /// Return type of the body after removing the async or iterator wrapper.
    fn body_result(&self, ty: Ty<'a>, is_async: bool) -> Ty<'a> {
        if !is_async {
            return ty;
        }
        match ty.special() {
            Special::Task | Special::ValueTask | Special::Void => self.special(Special::Void),
            Special::TaskT | Special::ValueTaskT => ty.args()[0],
            _ => ty.args().first().copied().unwrap_or_else(|| Ty::error(self.project.world)),
        }
    }

    fn function_body(&mut self, body: Option<Node<'a>>, declared: Option<Ty<'a>>, is_async: bool) {
        let Some(body) = body else { return };
        let result = declared.map(|t| self.body_result(t, is_async));
        let yields = declared.and_then(|t| t.args().first().copied());
        self.functions.push(Function { result, returns: Vec::new(), yields });
        match body.kind() {
            Kind::Block => self.statement(body),
            Kind::ArrowExpressionClause => {
                if let Some(e) = body.expr() {
                    self.value(e);
                    if let Some(r) = result.filter(|r| !r.is_void()) {
                        self.coerce(e, r);
                    }
                }
            }
            _ => {}
        }
        self.functions.pop();
    }

    // ---- statements ----

    fn statements(&mut self, statements: &[Node<'a>]) {
        for s in statements {
            if s.is(Kind::LocalFunctionStatement) {
                self.declare_function(*s);
            }
        }
        for s in statements {
            self.statement(*s);
        }
    }

    fn declare_function(&mut self, node: Node<'a>) {
        let mut generics = self.generics.clone();
        let own: Vec<TypeParamRef<'a>> = node
            .child(Field::TypeParameters)
            .into_iter()
            .flat_map(|l| l.find_all(Kind::TypeParameter))
            .enumerate()
            .map(|(i, p)| declare::type_param(self.project.world.arena, p, i, true))
            .collect();
        generics.extend(&own);
        let env = Env { method_params: &generics, ..self.env() };
        declare::set_constraints(&env, node, &own, true);
        let params = declare::params(&env, node);
        let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| env.ty(t));
        let mut flags = declare::modifier_flags(node) | Flags::HAS_BODY;
        if node.body().is_some_and(|b| b.walk_same_function().any(|n| n.is(Kind::YieldStatement))) {
            flags |= Flags::ITERATOR;
        }
        let Some(container) = self.enclosing.or_else(|| self.special(Special::Object).def()) else { return };
        let attributes = declare::attributes(&env, node, None);
        let member: MemberRef<'a> = self.project.world.arena.alloc(Member {
            name: node.name().map_or("", identifier),
            kind: MemberKind::Method,
            container,
            access: Access::Private,
            flags,
            ty,
            params,
            type_params: super::ty::alloc_slice(self.project.world.arena, &own),
            getter: None,
            setter: None,
            explicit_interface: None,
            constant: OnceLock::new(),
            decl: Some(node),
            row: 0,
            attributes: OnceLock::from(attributes),
            return_attributes: OnceLock::new(),
        });
        self.members.insert(node.id(), member);
        self.scope.push(Entry::Function(member));
    }

    fn statement(&mut self, node: Node<'a>) {
        match node.kind() {
            Kind::Block => self.scoped(|b| b.statements(&node.named().collect::<Vec<_>>())),
            Kind::LocalDeclarationStatement => {
                if let Some(v) = node.find(Kind::VariableDeclaration) {
                    let kind = if node.has(Kind::KwUsing) {
                        LocalKind::Using
                    } else if node.has_modifier("const") {
                        LocalKind::Const
                    } else {
                        LocalKind::Local
                    };
                    self.variable_declaration(v, kind);
                }
            }
            Kind::LocalFunctionStatement => {
                let Some(member) = self.members.get(&node.id()).copied() else { return };
                let generics = self.generics.len();
                self.generics.extend(member.type_params);
                self.attributes(node);
                let depth = self.scope.len();
                if let Some(t) = node.ty() {
                    self.type_syntax(t);
                }
                self.type_parameters(node);
                self.parameters(node, LocalKind::Parameter);
                self.function_body(node.body(), Some(member.ty), member.flags.has(Flags::ASYNC));
                self.scope.truncate(depth);
                self.generics.truncate(generics);
            }
            Kind::ExpressionStatement => {
                if let Some(e) = node.expr() {
                    self.value(e);
                }
            }
            Kind::IfStatement => {
                self.condition(node);
                for f in [Field::Consequence, Field::Alternative] {
                    if let Some(s) = node.child(f) {
                        let s = if s.is(Kind::ElseClause) { s.body() } else { Some(s) };
                        if let Some(s) = s {
                            self.scoped(|b| b.statement(s));
                        }
                    }
                }
            }
            Kind::WhileStatement => self.scoped(|b| {
                b.condition(node);
                b.body(node);
            }),
            Kind::DoStatement => {
                self.body(node);
                self.scoped(|b| b.condition(node));
            }
            Kind::ForStatement => self.scoped(|b| {
                if let Some(v) = node.find(Kind::VariableDeclaration) {
                    b.variable_declaration(v, LocalKind::Local);
                }
                for e in node.children().filter(|c| c.field() == Field::Initializer).collect::<Vec<_>>() {
                    b.value(e);
                }
                b.condition(node);
                b.body(node);
                for e in node.children().filter(|c| c.field() == Field::Update).collect::<Vec<_>>() {
                    b.value(e);
                }
            }),
            Kind::ForeachStatement => self.foreach(node),
            Kind::SwitchStatement => self.switch_statement(node),
            Kind::ReturnStatement => {
                let Some(e) = node.expr() else { return };
                self.value(e);
                let result = self.functions.last_mut().and_then(|f| {
                    f.returns.push(e);
                    f.result
                });
                if let Some(r) = result.filter(|r| !r.is_void()) {
                    self.coerce(e, r);
                }
            }
            Kind::YieldStatement => {
                if let Some(e) = node.expr() {
                    self.value(e);
                    if let Some(t) = self.functions.last().and_then(|f| f.yields) {
                        self.coerce(e, t);
                    }
                }
            }
            Kind::ThrowStatement => {
                if let Some(e) = node.expr() {
                    self.value(e);
                    let exception = self.special(Special::Exception);
                    self.coerce(e, exception);
                }
            }
            Kind::TryStatement => {
                self.body(node);
                for c in node.find_all(Kind::CatchClause).collect::<Vec<_>>() {
                    self.scoped(|b| {
                        if let Some(d) = c.find(Kind::CatchDeclaration) {
                            let ty = d.ty().map_or_else(|| Ty::error(self.project.world), |t| b.type_syntax(t));
                            if let Some(n) = d.name() {
                                b.declare(identifier(n), LocalKind::Catch, ty, d);
                            }
                        }
                        if let Some(f) = c.find(Kind::CatchFilterClause) {
                            b.condition(f);
                        }
                        b.body(c);
                    });
                }
                if let Some(f) = node.find(Kind::FinallyClause) {
                    self.body(f);
                }
            }
            Kind::UsingStatement | Kind::FixedStatement | Kind::LockStatement => self.scoped(|b| {
                if let Some(v) = node.find(Kind::VariableDeclaration) {
                    b.variable_declaration(v, if node.is(Kind::FixedStatement) { LocalKind::Fixed } else { LocalKind::Using });
                }
                if let Some(e) = node.expr() {
                    b.value(e);
                }
                b.body(node);
            }),
            Kind::GotoStatement => {
                if let Some(e) = node.expr() {
                    self.value(e);
                }
            }
            Kind::CheckedStatement | Kind::UnsafeStatement | Kind::LabeledStatement => self.body(node),
            Kind::GlobalStatement => {
                if let Some(s) = node.first_named() {
                    self.statement(s);
                }
            }
            _ => {}
        }
    }

    fn body(&mut self, node: Node<'a>) {
        if let Some(b) = node.body() {
            self.scoped(|s| s.statement(b));
        }
    }

    fn condition(&mut self, node: Node<'a>) {
        if let Some(c) = node.condition() {
            self.value(c);
            let bool_ty = self.special(Special::Boolean);
            self.coerce(c, bool_ty);
        }
    }

    fn variable_declaration(&mut self, node: Node<'a>, kind: LocalKind) {
        let Some(ty_node) = node.ty() else { return };
        let implicit = ty_node.is(Kind::ImplicitType) || ty_node.is(Kind::RefType) && ty_node.ty().is_some_and(|t| t.is(Kind::ImplicitType));
        let declared = if implicit { None } else { Some(self.type_syntax(ty_node)) };
        let by_ref = if ty_node.is(Kind::RefType) { Flags::REF } else { Flags::default() };
        for d in node.find_all(Kind::VariableDeclarator).collect::<Vec<_>>() {
            for a in d.args().filter_map(Node::expr).collect::<Vec<_>>() {
                self.value(a);
            }
            let value = d.child(Field::Value);
            let ty = match (declared, value) {
                (Some(t), Some(v)) => {
                    self.initializer_value(v, t);
                    t
                }
                (Some(t), None) => t,
                (None, Some(v)) => {
                    let mut t = self.value(v);
                    if t.is_typeless() {
                        t = self.natural_delegate(v).unwrap_or_else(|| Ty::error(self.project.world));
                        self.coerce(v, t);
                    }
                    let inferred = self.inferred_local(t);
                    if implicit {
                        self.set(ty_node, inferred, inferred.def().map_or(Sym::None, Sym::Type));
                    }
                    inferred
                }
                (None, None) => Ty::error(self.project.world),
            };
            let constant = if kind == LocalKind::Const {
                value.and_then(|v| self.info(v)?.constant).and_then(|c| super::relations::converted_constant(c, ty).or(Some(c.clone())))
            } else {
                None
            };
            if let Some(n) = d.name() {
                self.declare_with(identifier(n), kind, ty, d, by_ref, constant);
            }
        }
    }

    /// Type of a tuple or anonymous-type element; unlike a `var` local it keeps the value's nullability.
    fn inferred_part(&self, ty: Ty<'a>) -> Ty<'a> {
        let inferred = self.inferred_local(ty);
        if ty.is_known() && ty.ann == Ann::NotNull { inferred.with_ann(self.project.world, Ann::NotNull) } else { inferred }
    }

    /// `var` over a reference type is annotated nullable, as in Roslyn.
    fn inferred_local(&self, ty: Ty<'a>) -> Ty<'a> {
        match ty.kind {
            TyKind::Null | TyKind::Default | TyKind::Typeless => Ty::error(self.project.world),
            _ if ty.ann == Ann::NotNull => ty.with_ann(self.project.world, Ann::Nullable),
            _ => ty,
        }
    }

    fn foreach(&mut self, node: Node<'a>) {
        self.scoped(|b| {
            let Some(source) = node.expr() else { return };
            let collection = b.value(source);
            let is_async = node.has(Kind::KwAwait);
            let element = b.element_type(collection, is_async);
            if let Some(ty_node) = node.ty() {
                let inner = if ty_node.is_any(&[Kind::RefType, Kind::ScopedType]) { ty_node.ty().unwrap_or(ty_node) } else { ty_node };
                let ty = if inner.is(Kind::ImplicitType) {
                    b.set(inner, element, element.def().map_or(Sym::None, Sym::Type));
                    if inner != ty_node {
                        b.set(ty_node, element, Sym::None);
                    }
                    element
                } else {
                    b.type_syntax(ty_node)
                };
                if let Some(n) = node.name() {
                    b.declare(identifier(n), LocalKind::Foreach, ty, node);
                }
            } else if let Some(left) = node.left() {
                b.deconstruct(left, element);
            }
            b.set(node, element, Sym::None);
            b.body(node);
        });
    }

    /// Element type of a collection as `foreach` sees it.
    fn element_type(&self, ty: Ty<'a>, is_async: bool) -> Ty<'a> {
        match ty.kind {
            TyKind::Error => return Ty::error(self.project.world),
            TyKind::Array(e, _) => return e,
            TyKind::Dynamic => return ty,
            _ => {}
        }
        if ty.is_string() {
            return self.special(Special::Char);
        }
        let (enumerator, current) = if is_async { ("GetAsyncEnumerator", "Current") } else { ("GetEnumerator", "Current") };
        let instance = self
            .project
            .lookup(ty, enumerator)
            .into_iter()
            .find(|f| f.member.is_method() && !f.member.is_static() && f.member.params.iter().all(|p| p.is_optional()));
        // A non-generic GetEnumerator found through IEnumerable loses to the generic interface.
        if let Some(e) = instance.map(Found::ty) {
            if let Some(c) = self.project.lookup(e, current).into_iter().find(|f| f.member.is_property()) {
                if !(c.ty().is_object() && ty.is_interface()) {
                    return c.ty();
                }
            }
        }
        let interface = if is_async { "IAsyncEnumerable" } else { "IEnumerable" };
        if let Some(i) = self.project.implements(ty, "System.Collections.Generic", interface, 1) {
            return i.args()[0];
        }
        for m in self.extension_candidates(enumerator) {
            if let Some(p) = m.params.first() {
                if let Some(args) = self.infer_receiver(m, p.ty, ty) {
                    let e = m.ty.substitute(self.project.world, &|p| m.type_params.iter().position(|q| *q == p).and_then(|i| args.get(i).copied()));
                    if let Some(c) = self.project.lookup(e, current).into_iter().find(|f| f.member.is_property()) {
                        return c.ty();
                    }
                }
            }
        }
        if !is_async && self.project.implements(ty, "System.Collections", "IEnumerable", 0).is_some() {
            return self.special(Special::Object);
        }
        Ty::error(self.project.world)
    }

    fn switch_statement(&mut self, node: Node<'a>) {
        self.scoped(|b| {
            let input = node.expr().map_or_else(|| Ty::error(self.project.world), |e| b.value(e));
            // All sections share one scope for locals, but pattern variables belong to their section.
            let sections: Vec<Node<'a>> = node.find_all(Kind::SwitchSection).collect();
            for s in sections.iter().flat_map(|s| s.named()).filter(|s| s.is(Kind::LocalFunctionStatement)) {
                b.declare_function(s);
            }
            for section in sections {
                for label in section.find_all(Kind::CaseLabel).collect::<Vec<_>>() {
                    if let Some(p) = label.child(Field::Pattern) {
                        b.pattern(p, input);
                    }
                    if let Some(w) = label.find(Kind::WhenClause) {
                        b.condition(w);
                    }
                }
                for s in section.named().filter(|s| s.kind().is_statement()).collect::<Vec<_>>() {
                    b.statement(s);
                }
            }
        });
    }

    // ---- patterns and designations ----

    /// Declares the variables of `var (a, b)`, `(int a, var b)`, `x` against a source type.
    fn deconstruct(&mut self, node: Node<'a>, source: Ty<'a>) {
        match node.kind() {
            Kind::DeclarationExpression => {
                let declared = match node.ty() {
                    Some(t) if t.is(Kind::ImplicitType) => {
                        self.set(t, source, source.def().map_or(Sym::None, Sym::Type));
                        source
                    }
                    Some(t) => self.type_syntax(t),
                    None => source,
                };
                self.set(node, declared, Sym::None);
                if let Some(n) = node.name() {
                    let ty = if node.ty().is_some_and(|t| t.is(Kind::ImplicitType)) { self.inferred_local(declared) } else { declared };
                    self.declare(identifier(n), LocalKind::Deconstruction, ty, node);
                } else if let Some(d) = node.child(Field::Designation) {
                    self.designation(d, declared, LocalKind::Deconstruction);
                }
            }
            Kind::TupleExpression => {
                let parts: Vec<Node<'a>> = node.find_all(Kind::Argument).filter_map(Node::expr).collect();
                let types = self.deconstructed(source, parts.len());
                for (part, ty) in parts.iter().zip(types) {
                    self.deconstruct(*part, ty);
                }
                self.set(node, source, Sym::None);
            }
            Kind::Identifier if node.text() == "_" && self.find_local("_").is_none() && self.find_member("_").is_none() => {
                self.set(node, source, Sym::None);
            }
            _ => {
                self.value(node);
            }
        }
    }

    fn designation(&mut self, node: Node<'a>, source: Ty<'a>, kind: LocalKind) {
        if !node.is(Kind::ParenthesizedDesignation) {
            return;
        }
        let parts: Vec<Node<'a>> = node.named().collect();
        let types = self.deconstructed(source, parts.len());
        for (part, ty) in parts.iter().zip(types) {
            match part.kind() {
                Kind::Identifier => {
                    let ty = self.inferred_local(ty);
                    self.declare(identifier(*part), kind, ty, *part);
                }
                _ => self.designation(*part, ty, kind),
            }
        }
    }

    /// Component types when a value is deconstructed into `count` parts.
    fn deconstructed(&self, ty: Ty<'a>, count: usize) -> Vec<Ty<'a>> {
        if let TyKind::Tuple(elements, _) = ty.kind {
            if elements.len() == count {
                return elements.to_vec();
            }
        }
        let matches = |m: &MemberRef<'a>, skip: usize| m.params.len() == count + skip && m.params[skip..].iter().all(|p| p.flags.has(Flags::OUT));
        if let Some(f) = self.project.lookup(ty, "Deconstruct").into_iter().find(|f| matches(&f.member, 0)) {
            return f.member.params.iter().map(|p| f.map(p.ty)).collect();
        }
        if !ty.is_error() {
            for m in self.extension_candidates("Deconstruct") {
                if matches(&m, 1) {
                    if let Some(args) = self.infer_receiver(m, m.params[0].ty, ty) {
                        return m.params[1..]
                            .iter()
                            .map(|p| p.ty.substitute(self.project.world, &|p| m.type_params.iter().position(|q| *q == p).and_then(|i| args.get(i).copied())))
                            .collect();
                    }
                }
            }
        }
        vec![Ty::error(self.project.world); count]
    }

    fn pattern(&mut self, node: Node<'a>, input: Ty<'a>) {
        self.set(node, input, Sym::None);
        match node.kind() {
            Kind::ConstantPattern | Kind::RelationalPattern => {
                let Some(e) = node.expr() else { return };
                // `case Foo:` may name a type.
                let names_type = matches!(e.kind(), Kind::Identifier | Kind::MemberAccessExpression | Kind::GenericName | Kind::AliasQualifiedName);
                self.value(e);
                if names_type && self.info(e).is_some_and(|i| i.flags & TYPE_NAME != 0) {
                    let ty = self.known_ty(e);
                    self.slot(node).target = ty;
                    return;
                }
                let target = input.strip_nullable();
                if target.is_known() && !target.is_object() {
                    self.coerce(e, target);
                }
            }
            Kind::TypePattern => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                self.slot(node).target = ty;
            }
            Kind::DeclarationPattern => {
                let ty = node.ty().map_or_else(|| Ty::error(self.project.world), |t| self.type_syntax(t));
                self.slot(node).target = ty;
                if let Some(n) = node.name() {
                    self.declare(identifier(n), LocalKind::Pattern, ty, node);
                }
            }
            Kind::VarPattern => {
                if let Some(n) = node.name() {
                    let ty = self.inferred_local(input);
                    if let Some(t) = node.ty() {
                        self.set(t, input, input.def().map_or(Sym::None, Sym::Type));
                    }
                    self.declare(identifier(n), LocalKind::Pattern, ty, node);
                } else if let Some(d) = node.child(Field::Designation) {
                    self.designation(d, input, LocalKind::Pattern);
                }
            }
            Kind::RecursivePattern => {
                let ty = node.ty().map_or_else(|| input.strip_nullable(), |t| self.type_syntax(t)).with_ann(self.project.world, Ann::Oblivious);
                self.slot(node).target = ty;
                if let Some(p) = node.find(Kind::PositionalPatternClause) {
                    let subs: Vec<Node<'a>> = p.find_all(Kind::Subpattern).collect();
                    let types = self.deconstructed(ty, subs.len());
                    for (s, t) in subs.iter().zip(types) {
                        if let Some(inner) = s.child(Field::Pattern) {
                            self.pattern(inner, t);
                        }
                    }
                }
                for s in node.find(Kind::PropertyPatternClause).into_iter().flat_map(|p| p.find_all(Kind::Subpattern)).collect::<Vec<_>>() {
                    let member_ty = s.name().map_or_else(|| Ty::error(self.project.world), |n| self.pattern_member(n, ty));
                    if let Some(inner) = s.child(Field::Pattern) {
                        self.pattern(inner, member_ty);
                    }
                }
                if let Some(n) = node.name() {
                    self.declare(identifier(n), LocalKind::Pattern, ty, node);
                }
            }
            Kind::ListPattern => {
                let element = self.element_type(input, false);
                for p in node.named().filter(|p| p.field() == Field::None && !p.is(Kind::Identifier)).collect::<Vec<_>>() {
                    let ty = if p.is(Kind::SlicePattern) { input } else { element };
                    self.pattern(p, ty);
                }
                if let Some(n) = node.name() {
                    self.declare(identifier(n), LocalKind::Pattern, input, node);
                }
            }
            Kind::SlicePattern | Kind::ParenthesizedPattern | Kind::NegatedPattern => {
                if let Some(p) = node.child(Field::Pattern) {
                    self.pattern(p, input);
                    let target = self.info(p).map_or(input, |i| i.target);
                    if node.is(Kind::ParenthesizedPattern) {
                        self.slot(node).target = target;
                    }
                }
            }
            Kind::AndPattern => {
                if let (Some(l), Some(r)) = (node.left(), node.right()) {
                    self.pattern(l, input);
                    let narrowed = self.info(l).map_or(input, |i| i.target);
                    self.pattern(r, narrowed);
                    let target = self.info(r).map_or(narrowed, |i| i.target);
                    self.slot(node).target = target;
                }
            }
            Kind::OrPattern => {
                for p in [node.left(), node.right()].into_iter().flatten() {
                    self.pattern(p, input);
                }
            }
            _ => {}
        }
    }

    /// `A` or `A.B` in a property pattern.
    fn pattern_member(&mut self, node: Node<'a>, receiver: Ty<'a>) -> Ty<'a> {
        let (receiver, name) = match node.kind() {
            Kind::MemberAccessExpression => {
                let left = node.expr().map_or_else(|| Ty::error(self.project.world), |e| self.pattern_member(e, receiver));
                (left.strip_nullable(), node.name().unwrap_or(node))
            }
            _ => (receiver, node),
        };
        let ty = self.tuple_element(receiver, identifier(name)).or_else(|| {
            let found = self.project.lookup(receiver, identifier(name)).into_iter().next()?;
            self.set(name, found.ty(), Sym::Member(found.member));
            self.slot(name).owner = found.owner;
            Some(found.ty())
        });
        let ty = ty.unwrap_or_else(|| Ty::error(self.project.world));
        if name != node {
            self.set(node, ty, Sym::None);
        }
        ty
    }

    fn tuple_element(&self, ty: Ty<'a>, name: &str) -> Option<Ty<'a>> {
        let TyKind::Tuple(elements, names) = ty.kind else { return None };
        if let Some(i) = names.iter().position(|n| *n == Some(name)) {
            return elements.get(i).copied();
        }
        elements.get(name.strip_prefix("Item")?.parse::<usize>().ok()?.checked_sub(1)?).copied()
    }

    /// Looks a simple name up in the enclosing types, innermost first.
    fn find_member(&self, name: &str) -> Option<Vec<Found<'a>>> {
        let mut current = self.enclosing;
        while let Some(t) = current {
            let found = self.project.lookup(t.self_ty(), name);
            if !found.is_empty() {
                return Some(found);
            }
            current = t.container;
        }
        None
    }

    fn fold(&mut self, node: Node<'a>, value: Option<Const>, ty: Ty<'a>) {
        let special = if ty.is_enum() { ty.def().map_or(Special::None, |d| d.enum_underlying()) } else { ty.special() };
        let value = value.map(|v| match v {
            Const::Int(_) | Const::Float(_) => constant::convert(&v, special).unwrap_or(v),
            v => v,
        });
        self.set_constant(node, value);
    }
}
