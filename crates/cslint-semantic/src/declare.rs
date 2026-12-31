//! Turns source declarations into symbols.

use super::constant;
use super::symbol::*;
use super::ty::{Ty, alloc_slice};
use super::world::{Env, Project, World, file_key, identifier};
use crate::arena::Bump;
use crate::project::ProjectInfo;
use crate::syntax::{Field, Kind, Node, SourceFile};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

/// Builds the symbols of one project. Referenced projects must already be built.
pub fn declare<'a>(info: ProjectInfo, files: Vec<&'a SourceFile>, projects: Vec<&'a Project<'a>>, world: &'a World<'a>) -> &'a Project<'a> {
    let assembly: &'a Assembly<'a> = world.arena.alloc(Assembly {
        arena: world.arena,
        world,
        name: info.assembly_name.clone(),
        version: (0, 0, 0, 0),
        module: None,
        friends: OnceLock::new(),
        types: OnceLock::new(),
        attributes: OnceLock::new(),
        project: OnceLock::new(),
    });
    let mut friends = info.friends.clone();
    for file in &files {
        for list in file.root().find_all(Kind::AttributeList) {
            for a in list.find_all(Kind::Attribute) {
                if a.name().is_some_and(|n| n.text().contains("InternalsVisibleTo")) {
                    if let Some(s) = a.args().next().and_then(Node::expr).filter(|e| e.kind().is_string_literal()) {
                        let name = constant::string_value(s).unwrap_or_default();
                        friends.push(name.split(',').next().unwrap_or("").trim().to_string());
                    }
                }
            }
        }
    }
    let _ = assembly.friends.set(friends);
    let project: &'a Project<'a> = world.arena.alloc(Project {
        arena: world.arena,
        info,
        world,
        assembly,
        files,
        projects,
        namespaces: OnceLock::new(),
        scopes: OnceLock::new(),
        global_usings: OnceLock::new(),
        cls_compliant: OnceLock::new(),
        older_framework: OnceLock::new(),
        types: OnceLock::new(),
        shared: OnceLock::new(),
    });
    let _ = assembly.project.set(project);
    let scopes: FxHashMap<usize, _> = project.files.iter().map(|f| (file_key(f), Project::collect_scopes(world.arena, f))).collect();
    let _ = project.scopes.set(scopes);

    let types = declare_types(project);
    let top: Vec<TypeRef<'a>> = types.iter().copied().filter(|t| t.container.is_none()).collect();
    project.build_namespaces(&top);
    let _ = assembly.types.set(top);
    let _ = project.types.set(types.clone());
    project.resolve_usings();
    // Containers come before nested types, so bases of outer types exist when nested ones look them up.
    types.iter().for_each(|t| resolve_bases(project, t));
    types.iter().for_each(|t| resolve_constraints(project, t));
    types.iter().for_each(|t| {
        let _ = t.members.set(MemberTable::new(Members { project, owner: t, out: Vec::new() }.collect()));
    });
    types.iter().for_each(|t| t.members().all.iter().for_each(|m| inherit_constraints(project, m)));
    // Attribute arguments can name the constants of the project.
    constant::evaluate_all(project, &types);
    let on_assembly = project.files.iter().flat_map(|f| listed_attributes(&project.env(f.root(), None), f.root(), |t| t == Some("assembly")));
    let _ = assembly.attributes.set(on_assembly.collect());
    types.iter().for_each(|t| {
        let on_type = t.decls.get().into_iter().flatten().flat_map(|d| attributes(&project.env(*d, Some(t)), *d, None)).collect();
        let _ = t.attributes.set(on_type);
        for m in &t.members().all {
            if let Some(decl) = m.decl {
                let holder = attribute_holder(decl);
                let env = project.env(decl, Some(t));
                let targeted = holder.is(Kind::Parameter);
                let _ = m.attributes.set(attributes_for(&env, holder, |t| if targeted { t == Some("property") } else { t.is_none() || t == Some("method") }));
                let _ = m.return_attributes.set(attributes(&env, holder, Some("return")));
            }
        }
    });
    project
}

/// Overrides and explicit implementations take the constraints of the method they stand in for.
fn inherits_constraints<'a>(decl: Node<'a>) -> bool {
    decl.is(Kind::MethodDeclaration) && (decl.has_modifier("override") || decl.find(Kind::ExplicitInterfaceSpecifier).is_some())
}

fn inherit_constraints<'a>(project: &Project<'a>, member: MemberRef<'a>) {
    if member.type_params.first().is_none_or(|p| p.constraints.get().is_some()) {
        return;
    }
    let found = project.overridden(member).or_else(|| project.implemented(member).into_iter().next());
    let Some(origin) = found.map(|f| f.member) else { return };
    inherit_constraints(project, origin);
    for (own, theirs) in member.type_params.iter().zip(origin.type_params) {
        let mut c = theirs.constraints().clone();
        for t in &mut c.types {
            *t = t.substitute(project.world, &|p| {
                origin.type_params.iter().position(|o| std::ptr::eq(*o, p)).map(|i| Ty::param(project.world, member.type_params[i]))
            });
        }
        let _ = own.constraints.set(c);
    }
}

/// Node<'a> carrying the attribute lists of a member declaration.
fn attribute_holder<'a>(decl: Node<'a>) -> Node<'a> {
    match decl.kind() {
        Kind::VariableDeclarator => decl.parent().and_then(Node::parent).unwrap_or(decl),
        _ => decl,
    }
}

fn type_nodes<'a>(holder: Node<'a>) -> impl Iterator<Item = Node<'a>> {
    holder.named().filter(|n| n.kind().is_type_declaration() && !n.is(Kind::ExtensionDeclaration))
}

fn declare_types<'a>(project: &'a Project<'a>) -> Vec<TypeRef<'a>> {
    // (namespace, name, arity) -> declarations, in file order.
    let mut order: Vec<(&'a str, &'a str, usize)> = Vec::new();
    let mut groups: FxHashMap<(&'a str, &'a str, usize), Vec<Node<'a>>> = FxHashMap::default();
    for file in &project.files {
        for scope in project.scopes_of(file) {
            let holder = if scope.node.is(Kind::NamespaceDeclaration) { scope.node.body().unwrap_or(scope.node) } else { scope.node };
            for node in type_nodes(holder) {
                let key = (scope.name, node.name().map_or("", identifier), arity(node));
                groups
                    .entry(key)
                    .or_insert_with(|| {
                        order.push(key);
                        Vec::new()
                    })
                    .push(node);
            }
        }
    }
    // Top-level statements declare an implicit Program class.
    let mut out = Vec::new();
    for key in order {
        for decls in split_file_local(groups.remove(&key).unwrap_or_default()) {
            create_type(project, key.0, key.1, key.2, None, decls, &mut out);
        }
    }
    let has_statements = project.files.iter().find(|f| f.root().has(Kind::GlobalStatement));
    if let Some(file) = has_statements {
        if !out.iter().any(|t| t.name == "Program" && t.namespace.is_empty() && t.container.is_none()) {
            create_type(project, "", "Program", 0, None, vec![file.root()], &mut out);
        }
    }
    out
}

/// `file` types with the same name are distinct per file.
fn split_file_local<'a>(decls: Vec<Node<'a>>) -> Vec<Vec<Node<'a>>> {
    if !decls.iter().any(|d| d.has_modifier("file")) {
        return vec![decls];
    }
    let mut groups: Vec<Vec<Node<'a>>> = Vec::new();
    for d in decls {
        let local = d.has_modifier("file");
        match groups.iter_mut().find(|g| g[0].has_modifier("file") == local && (!local || std::ptr::eq(g[0].file(), d.file()))) {
            Some(g) => g.push(d),
            None => groups.push(vec![d]),
        }
    }
    groups
}

fn arity<'a>(node: Node<'a>) -> usize {
    node.child(Field::TypeParameters).map_or(0, |l| l.find_all(Kind::TypeParameter).count())
}

fn create_type<'a>(
    project: &'a Project<'a>,
    namespace: &'a str,
    name: &'a str,
    arity: usize,
    container: Option<TypeRef<'a>>,
    decls: Vec<Node<'a>>,
    out: &mut Vec<TypeRef<'a>>,
) -> TypeRef<'a> {
    let first = decls[0];
    let kind = match first.kind() {
        Kind::StructDeclaration | Kind::UnionDeclaration => TypeKind::Struct,
        Kind::RecordDeclaration if first.has(Kind::KwStruct) => TypeKind::Struct,
        Kind::InterfaceDeclaration => TypeKind::Interface,
        Kind::EnumDeclaration => TypeKind::Enum,
        Kind::DelegateDeclaration => TypeKind::Delegate,
        _ => TypeKind::Class,
    };
    let mut flags = Flags::default();
    let mut access = None;
    for d in &decls {
        flags |= modifier_flags(*d);
        access = access.or(declared_access(*d));
        if d.is(Kind::RecordDeclaration) {
            flags |= Flags::RECORD;
        }
        if d.modifiers().any(|m| m.text() == "ref") {
            flags |= Flags::REF_LIKE;
        }
    }
    let default_access = match container {
        Some(c) if c.is_interface() => Access::Public,
        Some(_) => Access::Private,
        None => Access::Internal,
    };
    if kind == TypeKind::Class && flags.has(Flags::STATIC) && decls.iter().any(|d| declares_extensions(*d)) {
        flags |= Flags::EXTENSION;
    }
    let type_params: Vec<TypeParamRef<'a>> = first
        .child(Field::TypeParameters)
        .into_iter()
        .flat_map(|l| l.find_all(Kind::TypeParameter))
        .enumerate()
        .map(|(i, p)| type_param(project.arena, p, i, false))
        .collect();
    let symbol: TypeRef<'a> = project.arena.alloc(TypeSymbol {
        name,
        namespace,
        arity,
        kind,
        access: access.unwrap_or(default_access),
        flags,
        special: if container.is_none() { Special::lookup(namespace, name, arity) } else { Special::None },
        container,
        assembly: project.assembly,
        origin: Origin::Source,
        decls: OnceLock::new(),
        type_params: OnceLock::from(alloc_slice(project.arena, &type_params)),
        base: OnceLock::new(),
        interfaces: OnceLock::new(),
        members: OnceLock::new(),
        nested: OnceLock::new(),
        attributes: OnceLock::new(),
        all_interfaces: OnceLock::new(),
    });
    out.push(symbol);
    let mut order = Vec::new();
    let mut groups: FxHashMap<(&'a str, usize), Vec<Node<'a>>> = FxHashMap::default();
    if !first.is(Kind::CompilationUnit) {
        for node in decls.iter().filter_map(|d| d.body()).flat_map(type_nodes) {
            let key = (node.name().map_or("", identifier), self::arity(node));
            groups
                .entry(key)
                .or_insert_with(|| {
                    order.push(key);
                    Vec::new()
                })
                .push(node);
        }
    }
    let _ = symbol.decls.set(decls);
    let nested =
        order.into_iter().map(|key| create_type(project, namespace, key.0, key.1, Some(symbol), groups.remove(&key).unwrap_or_default(), out)).collect();
    let _ = symbol.nested.set(nested);
    symbol
}

fn declares_extensions<'a>(decl: Node<'a>) -> bool {
    decl.body().is_some_and(|b| {
        b.named().any(|m| m.is(Kind::ExtensionDeclaration) || m.is(Kind::MethodDeclaration) && m.params().next().is_some_and(|p| p.has_modifier("this")))
    })
}

pub fn type_param<'a>(arena: &'a Bump<'a>, node: Node<'a>, ordinal: usize, of_method: bool) -> TypeParamRef<'a> {
    arena.alloc(TypeParam {
        name: node.name().map_or("", identifier),
        ordinal,
        of_method,
        variance: if node.has_modifier("out") {
            Flags::OUT
        } else if node.has_modifier("in") {
            Flags::IN
        } else {
            Flags::default()
        },
        decl: Some(node),
        constraints: OnceLock::new(),
    })
}

fn declared_access<'a>(node: Node<'a>) -> Option<Access> {
    let (mut public, mut private, mut protected, mut internal) = (false, false, false, false);
    for m in node.modifiers() {
        match m.text() {
            "public" => public = true,
            "private" => private = true,
            "protected" => protected = true,
            "internal" | "file" => internal = true,
            _ => {}
        }
    }
    Some(match (public, private, protected, internal) {
        (true, ..) => Access::Public,
        (_, true, true, _) => Access::ProtectedAndInternal,
        (_, true, _, _) => Access::Private,
        (_, _, true, true) => Access::ProtectedInternal,
        (_, _, true, _) => Access::Protected,
        (_, _, _, true) => Access::Internal,
        _ => return None,
    })
}

pub fn modifier_flags<'a>(node: Node<'a>) -> Flags {
    let mut flags = Flags::default();
    for m in node.modifiers() {
        flags |= match m.text() {
            "abstract" => Flags::ABSTRACT,
            "static" => Flags::STATIC,
            "sealed" => Flags::SEALED,
            "virtual" => Flags::VIRTUAL,
            "override" => Flags::OVERRIDE,
            "readonly" => Flags::READONLY,
            "extern" => Flags::EXTERN,
            "async" => Flags::ASYNC,
            "partial" => Flags::PARTIAL,
            "new" => Flags::NEW,
            "const" => Flags::CONST | Flags::STATIC,
            "volatile" => Flags::VOLATILE,
            "required" => Flags::REQUIRED,
            "unsafe" => Flags::UNSAFE,
            "file" => Flags::FILE,
            "fixed" => Flags::FIXED,
            _ => Flags::default(),
        };
    }
    flags
}

fn resolve_bases<'a>(project: &'a Project<'a>, symbol: TypeRef<'a>) {
    let special = |s| project.special(s);
    let mut base = match symbol.kind {
        TypeKind::Class => (symbol.special != Special::Object).then(|| special(Special::Object)),
        TypeKind::Struct => Some(special(Special::ValueType)),
        TypeKind::Enum => Some(special(Special::Enum)),
        TypeKind::Delegate => Some(special(Special::MulticastDelegate)),
        TypeKind::Interface => None,
    };
    let mut interfaces: Vec<Ty<'a>> = Vec::new();
    if symbol.kind != TypeKind::Enum {
        for decl in symbol.decls.get().into_iter().flatten() {
            let mut env = project.env(*decl, Some(symbol));
            env.shallow = true;
            for (i, node) in decl.find(Kind::BaseList).into_iter().flat_map(Node::named).enumerate() {
                let node = if node.is(Kind::PrimaryConstructorBaseType) { node.ty().unwrap_or(node) } else { node };
                let ty = env.ty(node);
                let is_base = i == 0 && symbol.is_class() && !ty.is_interface();
                if is_base {
                    // An unresolved first entry that looks like an interface is one.
                    let text = node.text().rsplit('.').next().unwrap_or("");
                    let interface_like = ty.is_error() && text.starts_with('I') && text.chars().nth(1).is_some_and(char::is_uppercase);
                    if !interface_like {
                        base = Some(ty);
                        continue;
                    }
                }
                if !interfaces.iter().any(|t| t.same(ty)) {
                    interfaces.push(ty);
                }
            }
        }
    }
    let _ = symbol.base.set(base);
    let _ = symbol.interfaces.set(alloc_slice(project.arena, &interfaces));
}

fn resolve_constraints<'a>(project: &'a Project<'a>, symbol: TypeRef<'a>) {
    let Some(params) = symbol.type_params.get().filter(|p| !p.is_empty()) else { return };
    for decl in symbol.decls.get().into_iter().flatten() {
        let env = project.env(*decl, Some(symbol));
        set_constraints(&env, *decl, params, symbol.decls.get().is_some_and(|d| d.last() == Some(decl)));
    }
}

/// Reads `where` clauses; parameters without one get empty constraints when `last` is set.
pub fn set_constraints<'a>(env: &Env<'a, '_>, decl: Node<'a>, params: &[TypeParamRef<'a>], last: bool) {
    for param in params {
        let clause = decl.find_all(Kind::TypeParameterConstraintsClause).find(|c| c.name().is_some_and(|n| identifier(n) == param.name));
        let Some(clause) = clause else {
            // Overrides inherit their constraints without repeating them; see `inherit_constraints`.
            if last && !inherits_constraints(decl) {
                let _ = param.constraints.set(Constraints::default());
            }
            continue;
        };
        let mut c = Constraints::default();
        for item in clause.named() {
            match item.kind() {
                Kind::ClassConstraint => {
                    c.class = true;
                    c.class_nullable = item.has(Kind::Question);
                }
                Kind::StructConstraint => c.value = true,
                Kind::NewConstraint => c.new = true,
                Kind::AllowsRefStructConstraint => c.ref_struct = true,
                Kind::TypeConstraint => match item.ty() {
                    Some(t) if t.text() == "unmanaged" => c.unmanaged = true,
                    Some(t) if t.text() == "notnull" => c.not_null = true,
                    Some(t) => c.types.push(env.ty(t)),
                    None => {}
                },
                _ => {}
            }
        }
        let _ = param.constraints.set(c);
    }
}

/// Attributes of a declaration. `target` selects `[return: ...]`-style lists; `None` takes untargeted ones.
pub fn attributes<'a>(env: &Env<'a, '_>, node: Node<'a>, target: Option<&str>) -> Vec<Attr<'a>> {
    attributes_for(env, node, |t| t == target)
}

fn attributes_for<'a>(env: &Env<'a, '_>, node: Node<'a>, accept: impl Fn(Option<&str>) -> bool) -> Vec<Attr<'a>> {
    if node.is(Kind::CompilationUnit) {
        return Vec::new();
    }
    listed_attributes(env, node, accept)
}

fn listed_attributes<'a>(env: &Env<'a, '_>, node: Node<'a>, accept: impl Fn(Option<&str>) -> bool) -> Vec<Attr<'a>> {
    let mut out = Vec::new();
    for list in node.find_all(Kind::AttributeList) {
        let list_target = list.find(Kind::AttributeTarget).and_then(Node::first_child).map(Node::text);
        if !accept(list_target) {
            continue;
        }
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            let mut positional = Vec::new();
            let mut named = Vec::new();
            for arg in a.args() {
                let Some(e) = arg.expr() else { continue };
                let value = constant::attribute_value(env, e);
                match arg.name().filter(|_| arg.has(Kind::Eq)) {
                    Some(n) => named.push((identifier(n), value)),
                    None => positional.push(value),
                }
            }
            out.push(Attr { ty: attribute_type(env, name), constructor: None, args: positional, named, decl: Some(a) });
        }
    }
    out
}

/// Resolves an attribute name, trying the `Attribute` suffix as C# does.
pub fn attribute_type<'a>(env: &Env<'a, '_>, name: Node<'a>) -> Ty<'a> {
    use super::world::{Named, name_and_arity};
    let direct = env.ty(name);
    let is_attribute = |t: Ty<'a>| {
        let mut current = Some(t);
        while let Some(c) = current {
            if c.is(Special::Attribute) {
                return true;
            }
            current = c.def().and_then(|d| d.base());
        }
        false
    };
    if !direct.is_error() && is_attribute(direct) {
        return direct;
    }
    let simple = if name.is_any(&[Kind::QualifiedName, Kind::AliasQualifiedName]) { name.name().unwrap_or(name) } else { name };
    let (text, arity) = name_and_arity(simple);
    let suffixed = format!("{text}Attribute");
    let found = if name == simple {
        env.simple(name.file(), &suffixed, arity)
    } else {
        name.child(Field::Qualifier).and_then(|q| env.name(q)).and_then(|l| env.member_name(name.file(), l, &suffixed, arity))
    };
    match found {
        Some(Named::Type(t)) => {
            let args: Vec<Ty<'a>> = simple.find(Kind::TypeArgumentList).into_iter().flat_map(Node::named).map(|a| env.ty(a)).collect();
            Ty::named(env.project.world, t, &args)
        }
        Some(Named::Alias(t)) => t,
        _ => direct,
    }
}

/// Parameters of a declaration.
pub fn params<'a>(env: &Env<'a, '_>, node: Node<'a>) -> &'a [Param<'a>] {
    let list: Vec<Param<'a>> = node
        .params()
        .map(|p| {
            let mut flags = Flags::default();
            for m in p.modifiers() {
                flags |= match m.text() {
                    "ref" => Flags::REF,
                    "out" => Flags::OUT,
                    "in" => Flags::IN,
                    "params" => Flags::PARAMS,
                    "this" => Flags::THIS,
                    "scoped" => Flags::SCOPED,
                    "readonly" => Flags::REF_READONLY,
                    _ => Flags::default(),
                };
            }
            if p.child(Field::Value).is_some() {
                flags |= Flags::OPTIONAL;
            }
            let attributes = alloc_slice(env.project.arena, &attributes(env, p, None));
            if attributes.iter().any(|a| a.is("OptionalAttribute")) {
                flags |= Flags::OPTIONAL;
            }
            Param {
                name: p.name().map_or("", identifier),
                ty: p.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t)),
                flags,
                default: p.child(Field::Value).and_then(|v| constant::evaluate(env, v)),
                decl: Some(p),
                attributes,
            }
        })
        .collect();
    alloc_slice(env.project.arena, &list)
}

struct Members<'a> {
    project: &'a Project<'a>,
    owner: TypeRef<'a>,
    out: Vec<MemberRef<'a>>,
}

struct Shape<'a> {
    name: &'a str,
    kind: MemberKind,
    ty: Ty<'a>,
    decl: Option<Node<'a>>,
    flags: Flags,
    access: Option<Access>,
}

impl<'a> Members<'a> {
    fn collect(mut self) -> Vec<MemberRef<'a>> {
        let owner = self.owner;
        for decl in owner.decls.get().into_iter().flatten().copied() {
            match decl.kind() {
                Kind::DelegateDeclaration => self.delegate(decl),
                Kind::EnumDeclaration => self.enumeration(decl),
                Kind::CompilationUnit => {}
                _ => {
                    self.primary_constructor(decl);
                    for m in decl.body().into_iter().flat_map(Node::named) {
                        self.member(m, None);
                    }
                }
            }
        }
        if owner.is_record() {
            self.record_members();
        }
        let has_constructor = self.out.iter().any(|m| m.kind == MemberKind::Constructor);
        if matches!(owner.kind, TypeKind::Class | TypeKind::Struct)
            && !owner.is_static()
            && (!has_constructor || owner.is_struct() && !self.out.iter().any(|m| m.kind == MemberKind::Constructor && m.params.is_empty()))
        {
            let access = if owner.is_abstract() { Access::Protected } else { Access::Public };
            let shape = Shape {
                name: ".ctor",
                kind: MemberKind::Constructor,
                ty: self.project.special(Special::Void),
                decl: None,
                flags: Flags::SYNTHESIZED,
                access: Some(access),
            };
            self.push(shape, &[], &[], None, None, None);
        }
        self.out
    }

    fn push(
        &mut self,
        shape: Shape<'a>,
        params: &'a [Param<'a>],
        type_params: &'a [TypeParamRef<'a>],
        getter: Option<Accessor<'a>>,
        setter: Option<Accessor<'a>>,
        explicit_interface: Option<Ty<'a>>,
    ) -> MemberRef<'a> {
        let default = if self.owner.is_interface() || self.owner.is_enum() || self.owner.is_delegate() { Access::Public } else { Access::Private };
        let mut flags = shape.flags;
        if self.owner.is_interface()
            && !flags.any(Flags::STATIC | Flags::HAS_BODY | Flags::ABSTRACT)
            && explicit_interface.is_none()
            && !matches!(shape.kind, MemberKind::Field)
        {
            flags |= Flags::ABSTRACT;
        }
        let member: MemberRef<'a> = self.project.arena.alloc(Member {
            name: shape.name,
            kind: shape.kind,
            container: self.owner,
            access: shape.access.unwrap_or(default),
            flags,
            ty: shape.ty,
            params,
            type_params,
            getter,
            setter,
            explicit_interface,
            constant: OnceLock::new(),
            decl: shape.decl,
            row: 0,
            attributes: OnceLock::new(),
            return_attributes: OnceLock::new(),
        });
        self.out.push(member);
        member
    }

    fn delegate(&mut self, decl: Node<'a>) {
        let env = self.project.env(decl, Some(self.owner));
        let ty = decl.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t));
        let mut flags = Flags::SYNTHESIZED;
        if decl.ty().is_some_and(|t| t.is(Kind::RefType)) {
            flags |= Flags::REF_RETURN;
        }
        let shape = Shape { name: "Invoke", kind: MemberKind::Method, ty, decl: Some(decl), flags, access: None };
        self.push(shape, params(&env, decl), &[], None, None, None);
    }

    fn enumeration(&mut self, decl: Node<'a>) {
        let env = self.project.env(decl, Some(self.owner));
        let underlying = decl.find(Kind::BaseList).and_then(Node::first_named).map_or_else(|| self.project.special(Special::Int32), |t| env.ty(t));
        let void =
            Shape { name: "value__", kind: MemberKind::Field, ty: underlying, decl: None, flags: Flags::SYNTHESIZED | Flags::SPECIAL_NAME, access: None };
        self.push(void, &[], &[], None, None, None);
        for m in decl.body().into_iter().flat_map(|b| b.find_all(Kind::EnumMemberDeclaration)) {
            let shape = Shape {
                name: m.name().map_or("", identifier),
                kind: MemberKind::EnumMember,
                ty: self.owner.self_ty(),
                decl: Some(m),
                flags: Flags::CONST | Flags::STATIC,
                access: None,
            };
            self.push(shape, &[], &[], None, None, None);
        }
    }

    fn primary_constructor(&mut self, decl: Node<'a>) {
        let Some(list) = decl.child(Field::Parameters) else { return };
        let env = self.project.env(list, Some(self.owner));
        let params = params(&env, decl);
        let shape = Shape {
            name: ".ctor",
            kind: MemberKind::Constructor,
            ty: self.project.special(Special::Void),
            decl: Some(decl),
            flags: Flags::PRIMARY,
            access: Some(Access::Public),
        };
        self.push(shape, params, &[], None, None, None);
        if !self.owner.is_record() {
            return;
        }
        let declared: Vec<&str> =
            self.owner.decls.get().into_iter().flatten().filter_map(|d| d.body()).flat_map(Node::named).filter_map(Node::name).map(identifier).collect();
        let init = !self.owner.is_struct() || self.owner.flags.has(Flags::READONLY);
        for p in params.iter().filter(|p| !declared.contains(&p.name)) {
            let accessor = |init| Accessor { access: Access::Public, init, readonly: false, decl: None, method: None };
            let shape =
                Shape { name: p.name, kind: MemberKind::Property, ty: p.ty, decl: p.decl, flags: Flags::AUTO | Flags::PRIMARY, access: Some(Access::Public) };
            self.push(shape, &[], &[], Some(accessor(false)), Some(accessor(init)), None);
        }
    }

    fn record_members(&mut self) {
        let bool_ty = self.project.special(Special::Boolean);
        let me = self.owner.self_ty();
        let param = |name, ty, flags| Param { name, ty, flags, default: None, decl: None, attributes: &[] };
        let synthesized = |name, kind, ty, flags| Shape { name, kind, ty, decl: None, flags: flags | Flags::SYNTHESIZED, access: Some(Access::Public) };
        for name in ["op_Equality", "op_Inequality"] {
            let params = alloc_slice(self.project.arena, &[param("left", me, Flags::default()), param("right", me, Flags::default())]);
            self.push(synthesized(name, MemberKind::Operator, bool_ty, Flags::STATIC), params, &[], None, None, None);
        }
        let exists = |out: &[MemberRef<'a>], name: &str, f: &dyn Fn(MemberRef<'a>) -> bool| out.iter().any(|m| m.name == name && f(m));
        if !exists(&self.out, "Equals", &|m| m.params.first().is_some_and(|p| p.ty.same(me))) {
            let params = alloc_slice(self.project.arena, &[param("other", me, Flags::default())]);
            self.push(synthesized("Equals", MemberKind::Method, bool_ty, Flags::VIRTUAL), params, &[], None, None, None);
        }
        let primary = self.out.iter().copied().find(|m| m.kind == MemberKind::Constructor && m.flags.has(Flags::PRIMARY));
        if let Some(primary) = primary.filter(|p| !p.params.is_empty()) {
            if !exists(&self.out, "Deconstruct", &|m| m.params.len() == primary.params.len()) {
                let params: Vec<Param<'a>> = primary.params.iter().map(|p| param(p.name, p.ty, Flags::OUT)).collect();
                let void = self.project.special(Special::Void);
                self.push(
                    synthesized("Deconstruct", MemberKind::Method, void, Flags::default()),
                    alloc_slice(self.project.arena, &params),
                    &[],
                    None,
                    None,
                    None,
                );
            }
        }
    }

    fn accessors(&self, node: Node<'a>, access: Access) -> (Option<Accessor<'a>>, Option<Accessor<'a>>, bool) {
        let Some(list) = node.child(Field::Accessors) else {
            let getter = Accessor { access, init: false, readonly: false, decl: node.body(), method: None };
            return (Some(getter), None, false);
        };
        let make = |a: Node<'a>, init| Accessor {
            access: declared_access(a).unwrap_or(access),
            init,
            readonly: a.has_modifier("readonly"),
            decl: Some(a),
            method: None,
        };
        let (mut getter, mut setter, mut auto) = (None, None, true);
        for a in list.find_all(Kind::AccessorDeclaration) {
            match a.name().map(Node::kind) {
                Some(Kind::KwGet) => getter = Some(make(a, false)),
                Some(Kind::KwSet) => setter = Some(make(a, false)),
                Some(Kind::KwInit) => setter = Some(make(a, true)),
                _ => {}
            }
            auto &= a.body().is_none();
        }
        (getter, setter, auto)
    }

    fn member(&mut self, node: Node<'a>, receiver: Option<(&Param<'a>, &'a [TypeParamRef<'a>])>) {
        let project = self.project;
        let owner = self.owner;
        let env = project.env(node, Some(owner));
        let mut flags = modifier_flags(node);
        let access = declared_access(node);
        let void = project.special(Special::Void);
        let body = node.body();
        if body.is_some() {
            flags |= Flags::HAS_BODY;
        }
        if node.ty().is_some_and(|t| t.is(Kind::RefType)) {
            flags |= Flags::REF_RETURN;
        }
        // A static member of an extension block extends the type itself.
        if receiver.is_some() && flags.has(Flags::STATIC) {
            flags |= Flags::RECEIVER_STATIC;
        }
        let explicit = node.find(Kind::ExplicitInterfaceSpecifier).and_then(Node::name).map(|n| env.ty(n));
        let name = node.name().map_or("", identifier);
        match node.kind() {
            Kind::FieldDeclaration | Kind::EventFieldDeclaration => {
                let Some(v) = node.find(Kind::VariableDeclaration) else { return };
                let mut ty = v.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t));
                if flags.has(Flags::FIXED) {
                    ty = Ty::pointer(project.world, ty);
                }
                let event = node.is(Kind::EventFieldDeclaration);
                for d in v.find_all(Kind::VariableDeclarator) {
                    let kind = if event { MemberKind::Event } else { MemberKind::Field };
                    let flags = if event { flags | Flags::AUTO } else { flags };
                    let shape = Shape { name: d.name().map_or("", identifier), kind, ty, decl: Some(d), flags, access };
                    self.push(shape, &[], &[], None, None, None);
                }
            }
            Kind::MethodDeclaration => {
                let generics: Vec<TypeParamRef<'a>> = node
                    .child(Field::TypeParameters)
                    .into_iter()
                    .flat_map(|l| l.find_all(Kind::TypeParameter))
                    .enumerate()
                    .map(|(i, p)| type_param(env.project.arena, p, i, true))
                    .collect();
                let mut all = receiver.map_or(vec![], |(_, g)| g.to_vec());
                all.extend(&generics);
                let all = alloc_slice(self.project.arena, &all);
                let env = Env { method_params: all, ..env };
                set_constraints(&env, node, &generics, true);
                let mut list = params(&env, node).to_vec();
                if let Some((r, _)) = receiver {
                    list.insert(0, r.clone());
                    flags |= Flags::EXTENSION | Flags::STATIC;
                } else if list.first().is_some_and(|p| p.flags.has(Flags::THIS)) {
                    flags |= Flags::EXTENSION;
                }
                if body.is_some_and(|b| b.walk_same_function().any(|n| n.is(Kind::YieldStatement))) {
                    flags |= Flags::ITERATOR;
                }
                let ty = node.ty().map_or(void, |t| env.ty(t));
                let shape = Shape { name, kind: MemberKind::Method, ty, decl: Some(node), flags, access };
                self.push(shape, alloc_slice(env.project.arena, &list), all, None, None, explicit);
            }
            Kind::PropertyDeclaration | Kind::IndexerDeclaration => {
                let default = if owner.is_interface() { Access::Public } else { Access::Private };
                let (getter, setter, auto) = self.accessors(node, access.unwrap_or(default));
                let indexer = node.is(Kind::IndexerDeclaration);
                if auto && !indexer && !owner.is_interface() && !flags.any(Flags::ABSTRACT | Flags::EXTERN | Flags::PARTIAL) {
                    flags |= Flags::AUTO;
                }
                if !auto {
                    flags |= Flags::HAS_BODY;
                }
                let ty = node.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t));
                let mut list = params(&env, node).to_vec();
                if let Some((r, _)) = receiver {
                    list.insert(0, r.clone());
                    flags |= Flags::EXTENSION;
                }
                let kind = if indexer { MemberKind::Indexer } else { MemberKind::Property };
                let shape = Shape { name: if indexer { "this[]" } else { name }, kind, ty, decl: Some(node), flags, access };
                self.push(shape, alloc_slice(env.project.arena, &list), receiver.map_or(&[], |(_, g)| g), getter, setter, explicit);
            }
            Kind::EventDeclaration => {
                let ty = node.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t));
                let shape = Shape { name, kind: MemberKind::Event, ty, decl: Some(node), flags: flags | Flags::HAS_BODY, access };
                self.push(shape, &[], &[], None, None, explicit);
            }
            Kind::ConstructorDeclaration => {
                let is_static = flags.has(Flags::STATIC);
                let kind = if is_static { MemberKind::StaticConstructor } else { MemberKind::Constructor };
                let shape = Shape { name: if is_static { ".cctor" } else { ".ctor" }, kind, ty: void, decl: Some(node), flags, access };
                self.push(shape, params(&env, node), &[], None, None, None);
            }
            Kind::DestructorDeclaration => {
                let shape = Shape {
                    name: "Finalize",
                    kind: MemberKind::Destructor,
                    ty: void,
                    decl: Some(node),
                    flags: flags | Flags::OVERRIDE,
                    access: Some(Access::Protected),
                };
                self.push(shape, &[], &[], None, None, None);
            }
            Kind::OperatorDeclaration | Kind::ConversionOperatorDeclaration => {
                let ty = node.ty().map_or_else(|| Ty::error(env.project.world), |t| env.ty(t));
                let list = params(&env, node);
                let conversion = node.is(Kind::ConversionOperatorDeclaration);
                let name = if conversion {
                    if node.has(Kind::KwImplicit) {
                        flags |= Flags::IMPLICIT;
                        "op_Implicit"
                    } else {
                        flags |= Flags::EXPLICIT;
                        "op_Explicit"
                    }
                } else {
                    operator_name(node.op(), list.len())
                };
                let kind = if conversion { MemberKind::Conversion } else { MemberKind::Operator };
                let shape = Shape { name, kind, ty, decl: Some(node), flags, access };
                self.push(shape, list, &[], None, None, explicit);
            }
            Kind::ExtensionDeclaration => {
                let generics: Vec<TypeParamRef<'a>> = node
                    .child(Field::TypeParameters)
                    .into_iter()
                    .flat_map(|l| l.find_all(Kind::TypeParameter))
                    .enumerate()
                    .map(|(i, p)| type_param(env.project.arena, p, i, true))
                    .collect();
                let generics = alloc_slice(self.project.arena, &generics);
                let env = Env { method_params: generics, ..env };
                set_constraints(&env, node, generics, true);
                let Some(receiver) = params(&env, node).first() else { return };
                let mut receiver = receiver.clone();
                receiver.flags |= Flags::THIS;
                for m in node.body().into_iter().flat_map(Node::named) {
                    self.member(m, Some((&receiver, generics)));
                }
            }
            _ => {}
        }
    }
}

/// Metadata name of an operator token.
pub fn operator_name<'a>(op: &str, params: usize) -> &'a str {
    match (op, params) {
        ("+", 1) => "op_UnaryPlus",
        ("-", 1) => "op_UnaryNegation",
        ("+", _) => "op_Addition",
        ("-", _) => "op_Subtraction",
        ("*", _) => "op_Multiply",
        ("/", _) => "op_Division",
        ("%", _) => "op_Modulus",
        ("&", _) => "op_BitwiseAnd",
        ("|", _) => "op_BitwiseOr",
        ("^", _) => "op_ExclusiveOr",
        ("<<", _) => "op_LeftShift",
        (">>", _) => "op_RightShift",
        (">>>", _) => "op_UnsignedRightShift",
        ("==", _) => "op_Equality",
        ("!=", _) => "op_Inequality",
        ("<", _) => "op_LessThan",
        (">", _) => "op_GreaterThan",
        ("<=", _) => "op_LessThanOrEqual",
        (">=", _) => "op_GreaterThanOrEqual",
        ("!", _) => "op_LogicalNot",
        ("~", _) => "op_OnesComplement",
        ("++", _) => "op_Increment",
        ("--", _) => "op_Decrement",
        ("true", _) => "op_True",
        ("false", _) => "op_False",
        _ => "op_Unknown",
    }
}
