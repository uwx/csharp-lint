//! The compiler's checks for assemblies marked `[CLSCompliant]`.
use cslint_lint::semantic::symbol::{Access, Flags, MemberKind, MemberRef, Param, Special, TypeKind, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::semantic::world::Project;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use rustc_hash::FxHashMap;

pub const CHECKS: &[Check] = &[Check {
    ids: &[
        "CS3000", "CS3001", "CS3002", "CS3003", "CS3005", "CS3006", "CS3007", "CS3008", "CS3009", "CS3010", "CS3011", "CS3012", "CS3014", "CS3015", "CS3016",
        "CS3017", "CS3018", "CS3019", "CS3021", "CS3022", "CS3023", "CS3024", "CS3026", "CS3027",
    ],
    kinds: &[Kind::CompilationUnit],
    run: compliance,
}];

/// The argument of a `[CLSCompliant(…)]` attribute.
fn argument<'a>(attribute: Node<'a>) -> Option<bool> {
    let name = attribute.name()?.text().rsplit('.').next()?;
    if !matches!(name, "CLSCompliant" | "CLSCompliantAttribute") {
        return None;
    }
    let text = attribute.text();
    Some(text.contains("true"))
}

fn attributes<'a>(owner: Node<'a>) -> impl Iterator<Item = Node<'a>> {
    owner.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute))
}

/// What `[assembly: CLSCompliant]` and `[module: CLSCompliant]` say.
fn global<'a>(project: &Project<'a>) -> [Option<bool>; 2] {
    *project.cls_compliant.get_or_init(|| {
        let mut found = [None, None];
        for file in project.files.iter().filter(|f| f.text.contains("CLSCompliant")) {
            for list in file.root().find_all(Kind::AttributeList) {
                let slot = usize::from(list.first_leaf().next_leaf().is_some_and(|t| t.text() == "module"));
                if let Some(value) = list.find_all(Kind::Attribute).find_map(argument) {
                    found[slot] = Some(value);
                }
            }
        }
        found
    })
}

struct Rules {
    assembly: Option<bool>,
}

impl Rules {
    fn explicit<'a>(d: Option<&cslint_lint::semantic::symbol::Attr<'a>>) -> Option<bool> {
        d?.const_arg(0)?.as_bool()
    }

    fn type_compliant<'a>(&self, t: TypeRef<'a>) -> bool {
        let own = Self::explicit(t.attribute("CLSCompliantAttribute"));
        own.or_else(|| t.container.map(|c| self.type_compliant(c))).unwrap_or(!t.is_source() || self.assembly == Some(true))
    }

    fn member_compliant<'a>(&self, m: MemberRef<'a>) -> bool {
        Self::explicit(m.attribute("CLSCompliantAttribute")).unwrap_or_else(|| self.type_compliant(m.container))
    }

    fn usable<'a>(&self, ty: Ty<'a>) -> bool {
        match ty.kind {
            TyKind::Array(e, _) => self.usable(e),
            TyKind::Pointer(_) | TyKind::FnPointer(_) => false,
            TyKind::Tuple(elements, _) => elements.iter().all(|e| self.usable(*e)),
            TyKind::Named(d, args) => {
                let excluded = matches!(d.special, Special::SByte | Special::UInt16 | Special::UInt32 | Special::UInt64 | Special::UIntPtr);
                !excluded && self.type_compliant(d) && args.iter().all(|a| self.usable(*a))
            }
            _ => true,
        }
    }
}

fn visible(access: Access) -> bool {
    matches!(access, Access::Public | Access::Protected | Access::ProtectedInternal)
}

fn compliance<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let [assembly, module] = global(ctx.project);
    if assembly.is_none() && module.is_none() && !ctx.file.text.contains("CLSCompliant") {
        return;
    }
    for list in root.find_all(Kind::AttributeList).filter(|l| l.first_leaf().next_leaf().is_some_and(|t| t.text() == "module")) {
        let Some((at, value)) = list.find_all(Kind::Attribute).find_map(|a| argument(a).map(|v| (a, v))) else { continue };
        match assembly {
            None => ctx.report("CS3012", at, "Only the attribute on the assembly turns the checks on"),
            Some(a) if a != value => ctx.report("CS3017", at, "The module and its assembly disagree"),
            _ => {}
        }
    }
    let rules = Rules { assembly };
    markers(ctx, root, &rules);
    if assembly != Some(true) && !ctx.file.text.contains("CLSCompliant") {
        return;
    }
    for n in root.walk().filter(|n| n.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration])) {
        if let Some(name) = n.name().filter(|n| assembly == Some(true) && n.text().split('.').any(|p| p.trim().starts_with('_'))) {
            ctx.report("CS3008", name, "Compliant names do not start with an underscore");
        }
    }
    if assembly == Some(true) {
        similar_types(ctx, root, &rules);
    }
    for (node, t) in ctx.model.declared_types().collect::<Vec<_>>() {
        if t.is_externally_visible() && rules.type_compliant(t) {
            type_declaration(ctx, node, t, &rules);
        }
    }
}

/// Attributes that have no effect where they are.
fn markers<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>, rules: &Rules) {
    for a in root.walk().filter(|n| n.is(Kind::Attribute)) {
        let (Some(value), Some(list)) = (argument(a), a.parent()) else { continue };
        let Some(owner) = list.parent().filter(|o| !o.is(Kind::CompilationUnit)) else { continue };
        if owner.is(Kind::Parameter) {
            ctx.report("CS3022", a, "The attribute belongs on the method, not on a parameter");
            continue;
        }
        if list.first_leaf().next_leaf().is_some_and(|t| t.text() == "return" && t.next_leaf().is_some_and(|c| c.text() == ":")) {
            ctx.report("CS3023", a, "The attribute belongs on the method, not on its result");
            continue;
        }
        let declared = if owner.is_any(&[Kind::FieldDeclaration, Kind::EventFieldDeclaration]) {
            owner.find(Kind::VariableDeclaration).and_then(|d| d.find(Kind::VariableDeclarator)).unwrap_or(owner)
        } else {
            owner
        };
        let Some(name) = declared.name() else { continue };
        let (member, own_type) = (ctx.model.member_at(declared), ctx.model.type_at(declared));
        let Some(external) = member.map(|m| m.is_externally_visible()).or_else(|| own_type.map(|t| t.is_externally_visible())) else { continue };
        let container = member.map(|m| m.container).or_else(|| own_type.and_then(|t| t.container));
        let text = name.text();
        if rules.assembly.is_none() {
            if value {
                ctx.report("CS3014", name, format!("The assembly has no `CLSCompliant` attribute, so `{text}` cannot promise anything"));
            } else {
                ctx.report("CS3021", name, format!("The assembly has no `CLSCompliant` attribute, so `{text}` needs none"));
            }
        } else if !external {
            ctx.report("CS3019", name, format!("Nothing outside the assembly sees `{text}`"));
        } else if value && container.is_some_and(|c| !rules.type_compliant(c)) {
            ctx.report("CS3018", name, format!("The type around `{text}` is not compliant"));
        }
    }
}

/// Namespaces and top-level types whose names only differ in case.
fn similar_types<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>, rules: &Rules) {
    let order = |t: &TypeRef<'a>| {
        let d = t.decls.get().and_then(|d| d.first().copied());
        (d.map(|d| ctx.project.files.iter().position(|f| std::ptr::eq(*f, d.file()))), d.map(Node::start))
    };
    let mut first: FxHashMap<(String, String), (&str, _)> = FxHashMap::default();
    let types = ctx.project.types.get().into_iter().flatten().copied();
    let candidates: Vec<TypeRef<'a>> = types.filter(|t| t.container.is_none() && t.is_externally_visible() && rules.type_compliant(t)).collect();
    for t in &candidates {
        let at = order(t);
        let entry = first.entry((t.namespace.to_string(), t.name.to_lowercase())).or_insert((t.name, at));
        if at < entry.1 {
            *entry = (t.name, at);
        }
    }
    for t in &candidates {
        let earlier = first.get(&(t.namespace.to_string(), t.name.to_lowercase())).is_some_and(|(name, _)| *name != t.name);
        let name = t.decls.get().and_then(|d| d.first()).filter(|d| std::ptr::eq(d.file(), ctx.file)).and_then(|d| d.name());
        if let Some(name) = name.filter(|_| earlier) {
            ctx.report("CS3005", name, format!("Another type has the same name as `{}` apart from case", t.name));
        }
    }
    let mut seen: FxHashMap<String, &str> = FxHashMap::default();
    for name in root.find_all(Kind::NamespaceDeclaration).filter_map(Node::name) {
        if *seen.entry(name.text().to_lowercase()).or_insert(name.text()) != name.text() {
            ctx.report("CS3005", name, format!("Another namespace has the same name as `{}` apart from case", name.text()));
        }
    }
}

fn type_declaration<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>, rules: &Rules) {
    let Some(name) = node.name() else { return };
    let first = t.decls.get().and_then(|d| d.first()) == Some(&node);
    if first {
        if t.name.starts_with('_') {
            ctx.report("CS3008", name, "Compliant names do not start with an underscore");
        }
        let base = if t.is_enum() { Some(ctx.project.world.special(t.enum_underlying())) } else { t.base().filter(|_| t.is_class()) };
        if let Some(base) = base.filter(|b| !rules.usable(*b)) {
            ctx.report("CS3009", name, format!("The base type `{}` is not compliant", base.display()));
        }
        if t.is_interface() {
            if let Some(i) = t.interfaces().iter().find(|i| !rules.usable(**i)) {
                ctx.report("CS3027", name, format!("The base interface `{}` is not compliant", i.display()));
            }
        }
        if t.is_class() && !t.is_abstract() && ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is(Special::Attribute)) {
            let simple = |p: &Param<'a>| !matches!(p.ty.kind, TyKind::Array(..)) && rules.usable(p.ty);
            let constructors = t.members().named(".ctor");
            if !constructors.is_empty() && !constructors.iter().any(|c| visible(c.access) && c.params.iter().all(simple)) {
                ctx.report("CS3015", name, "No constructor of the attribute can be used in every language");
            }
        }
    }
    array_attributes(ctx, node);
    for p in node.child(Field::TypeParameters).into_iter().flat_map(|l| l.find_all(Kind::TypeParameter)).collect::<Vec<_>>() {
        let constraint = t.type_params.get().into_iter().flat_map(|l| l.iter()).find(|q| p.name().is_some_and(|n| n.text() == q.name));
        if let Some(bad) = constraint.and_then(|q| q.constraints().types.iter().find(|c| !rules.usable(**c))) {
            ctx.report("CS3024", p, format!("The constraint `{}` is not compliant", bad.display()));
        }
    }
    if t.kind == TypeKind::Delegate {
        if let Some(invoke) = t.invoke() {
            signature(ctx, node, name, invoke, rules);
        }
        return;
    }
    let mut names: FxHashMap<String, &str> = FxHashMap::default();
    let mut methods: FxHashMap<&str, Vec<MemberRef<'a>>> = FxHashMap::default();
    let mut members: Vec<MemberRef<'a>> = t.members().all.iter().copied().filter(|m| m.is_enum_or_visible(t)).collect();
    members.sort_by_key(|m| m.decl.map(|d| (!std::ptr::eq(d.file(), ctx.file), d.start())));
    for m in members {
        let Some(decl) = m.decl.filter(|d| node.contains(*d)) else { continue };
        if !rules.member_compliant(m) {
            let at = decl.name();
            if let (Some(at), true) = (at, t.is_interface()) {
                ctx.report("CS3010", at, "Everything in a compliant interface has to be compliant");
            } else if let (Some(at), true) = (at, m.is_abstract()) {
                ctx.report("CS3011", at, "Other languages cannot implement this abstract member");
            }
            continue;
        }
        if m.flags.has(Flags::SYNTHESIZED) || m.is_override() {
            continue;
        }
        member(ctx, decl, m, rules);
        let plain = !matches!(m.kind, MemberKind::Constructor | MemberKind::StaticConstructor) && decl.name().is_some();
        if let Some(at) = decl.name().filter(|_| plain) {
            if m.name.starts_with('_') {
                ctx.report("CS3008", at, "Compliant names do not start with an underscore");
            } else if *names.entry(m.name.to_lowercase()).or_insert(m.name) != m.name {
                ctx.report("CS3005", at, format!("Another member has the same name as `{}` apart from case", m.name));
            }
        }
        if m.is_method() {
            let earlier = methods.entry(m.name).or_default();
            let collision = earlier.iter().find_map(|e| overload_collision(e, m));
            earlier.push(m);
            if let (Some(id), Some(at)) = (collision, decl.name()) {
                let message = if id == "CS3006" {
                    "Overloads have to differ in more than `ref`, `out` or array rank"
                } else {
                    "Overloads have to differ in more than the arrays inside an array"
                };
                ctx.report(id, at, message);
            }
        }
    }
}

trait MemberVisibility {
    fn is_enum_or_visible(&self, owner: TypeRef<'_>) -> bool;
}

impl<'a> MemberVisibility for MemberRef<'a> {
    fn is_enum_or_visible(&self, owner: TypeRef<'_>) -> bool {
        owner.is_enum() || owner.is_interface() || visible(self.access)
    }
}

/// How two overloads fail to differ enough.
fn overload_collision<'a>(a: MemberRef<'a>, b: MemberRef<'a>) -> Option<&'static str> {
    if a.params.len() != b.params.len() || a.type_params.len() != b.type_params.len() {
        return None;
    }
    let mut result = None;
    for (p, q) in a.params.iter().zip(b.params) {
        if p.ty.same(q.ty) {
            if p.flags.any(Flags::REF | Flags::OUT | Flags::IN) != q.flags.any(Flags::REF | Flags::OUT | Flags::IN)
                || p.flags.has(Flags::OUT) != q.flags.has(Flags::OUT)
            {
                result = result.or(Some("CS3006"));
            }
            continue;
        }
        match (p.ty.kind, q.ty.kind) {
            (TyKind::Array(x, i), TyKind::Array(y, j)) if i != j && x.same(y) => result = result.or(Some("CS3006")),
            (TyKind::Array(x, _), TyKind::Array(y, _)) if x.element().is_some() && y.element().is_some() => result = Some("CS3007"),
            _ => return None,
        }
    }
    result
}

fn array_attributes<'a>(ctx: &mut Ctx<'a, '_>, owner: Node<'a>) {
    let arrays = |a: &Node<'a>| {
        a.find(Kind::AttributeArgumentList)
            .is_some_and(|l| l.walk().any(|n| n.is_any(&[Kind::ArrayCreationExpression, Kind::ImplicitArrayCreationExpression, Kind::CollectionExpression])))
    };
    for a in attributes(owner).filter(arrays).collect::<Vec<_>>() {
        ctx.report("CS3016", a, "Not every language can write arrays in attributes");
    }
}

/// Reports a result and parameters with types other languages may not have.
fn signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, at: Node<'a>, m: MemberRef<'a>, rules: &Rules) {
    if !rules.usable(m.ty) {
        ctx.report("CS3002", at, format!("Not every language has the result type `{}`", m.ty.display()));
    }
    parameters(ctx, node, m, rules);
}

fn parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, rules: &Rules) {
    for (p, declared) in m.params.iter().zip(node.params()) {
        if let Some(name) = declared.name().filter(|_| !rules.usable(p.ty)) {
            ctx.report("CS3001", name, format!("Not every language has the parameter type `{}`", p.ty.display()));
        }
    }
}

fn member<'a>(ctx: &mut Ctx<'a, '_>, decl: Node<'a>, m: MemberRef<'a>, rules: &Rules) {
    let owner = if decl.is(Kind::VariableDeclarator) { decl.parent().and_then(Node::parent).unwrap_or(decl) } else { decl };
    array_attributes(ctx, owner);
    match decl.kind() {
        Kind::MethodDeclaration => {
            let Some(name) = decl.name() else { return };
            if decl.child(Field::Parameters).is_some_and(|p| p.text().contains("__arglist")) {
                ctx.report("CS3000", name, "Not every language has methods with variable arguments");
            }
            signature(ctx, decl, name, m, rules);
        }
        Kind::OperatorDeclaration | Kind::ConversionOperatorDeclaration => {
            let keyword = decl.children().find(|c| c.text() == "operator");
            if let Some(symbol) = keyword.and_then(Node::next_leaf) {
                signature(ctx, decl, symbol, m, rules);
            }
        }
        Kind::ConstructorDeclaration => parameters(ctx, decl, m, rules),
        _ => {
            let at = decl.name().or_else(|| decl.children().find(|c| c.is(Kind::This)));
            if let Some(at) = at.filter(|_| m.kind != MemberKind::Constructor && !m.container.is_enum() && !rules.usable(m.ty)) {
                ctx.report("CS3003", at, format!("Not every language has the type `{}`", m.ty.display()));
            }
            if decl.is(Kind::IndexerDeclaration) {
                parameters(ctx, decl, m, rules);
            }
            if let Some(at) = at.filter(|_| m.is_field() && m.flags.has(Flags::VOLATILE)) {
                ctx.report("CS3026", at, "Not every language has volatile fields");
            }
        }
    }
}
