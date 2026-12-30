//! Warnings the C# compiler reports.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::relations::{Found, same_params};
use cslint_lint::semantic::symbol::{Access, Attr, AttrValue, Const, Flags, MemberKind, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::usage::access_expression;
use cslint_lint::{Check, Ctx, Safety, delete, insert};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS0108", "CS0109", "CS0114", "CS0465", "CS0659", "CS0660", "CS0661", "CS0672", "CS0809", "CS1957"], kinds: TYPES, run: members },
    Check {
        ids: &["CS0626"],
        kinds: &[Kind::MethodDeclaration, Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration],
        run: extern_missing_attribute,
    },
    Check { ids: &["CS0067", "CS0169", "CS0414", "CS0649"], kinds: &[Kind::VariableDeclarator], run: unused_fields },
    Check { ids: &["CS0162"], kinds: &[Kind::Block], run: unreachable },
    Check {
        ids: &["CS0183", "CS0184", "CS0252", "CS0253", "CS0472", "CS0652"],
        kinds: &[Kind::BinaryExpression, Kind::IsExpression, Kind::IsPatternExpression],
        run: comparisons,
    },
    Check { ids: &["CS0665"], kinds: &[Kind::IfStatement, Kind::WhileStatement, Kind::DoStatement, Kind::ConditionalExpression], run: assigned_condition },
    Check { ids: &["CS0693"], kinds: &[Kind::TypeParameter], run: hidden_type_parameter },
    Check { ids: &["CS0420"], kinds: &[Kind::Argument], run: volatile_ref },
    Check { ids: &["CS0612", "CS0618", "CS1030", "CS1591"], kinds: &[Kind::CompilationUnit], run: whole_file },
    Check { ids: &["CS9204", "CS9268"], kinds: &[Kind::CompilationUnit], run: experimental_usage },
];

fn members<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    for m in t.members().all.iter().copied().filter(|m| m.decl.is_some_and(|d| node.contains(d) && d != node) && !m.flags.has(Flags::SYNTHESIZED)) {
        if m.is_override()
            && m.attribute("ObsoleteAttribute").is_some()
            && ctx.project.overridden(m).is_some_and(|f| f.member.attribute("ObsoleteAttribute").is_none())
        {
            if let Some(name) = m.decl.and_then(Node::name) {
                ctx.report("CS0809", name, format!("`{}` is obsolete but overrides a member that is not", m.name));
            }
        }
        // A positional parameter takes over the inherited property.
        if !m.decl.is_some_and(|d| d.is(Kind::Parameter)) {
            hiding(ctx, t, m);
        }
    }
    for n in t.nested().iter().copied() {
        let own = n.decls.get().into_iter().flatten().find(|d| node.contains(**d));
        let hidden = ctx
            .project
            .base_chain(t.self_ty())
            .skip(1)
            .filter_map(Ty::def)
            .any(|b| b.nested().iter().any(|x| x.name == n.name && x.arity == n.arity && x.access != Access::Private));
        if let Some(d) = own.filter(|d| hidden && !d.has_modifier("new")).and_then(|d| d.name()) {
            ctx.report("CS0108", d, format!("`{}` hides an inherited type; say so with `new`", n.name));
        }
    }
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || t.is_record() || t.is_interface() {
        return;
    }
    let overrides = |n: &str, count: usize| t.members().named(n).iter().any(|m| m.is_override() && m.params.len() == count);
    let (equals, hash) = (overrides("Equals", 1), overrides("GetHashCode", 0));
    if equals && !hash {
        let message = format!("`{}` overrides `Equals` but not `GetHashCode`", t.name);
        let edits = equality_hash(ctx, node, t);
        ctx.report_fix("CS0659", name, message, Safety::Suggestion, edits);
    }
    if !t.members().named("op_Equality").is_empty() || !t.members().named("op_Inequality").is_empty() {
        if !equals {
            let message = format!("`{}` defines `==` but does not override `Equals`", t.name);
            let edits = equality_equals(ctx, node, t, name);
            ctx.report_fix("CS0660", name, message, Safety::Suggestion, edits);
        }
        if !hash {
            let message = format!("`{}` defines `==` but does not override `GetHashCode`", t.name);
            let edits = equality_hash(ctx, node, t);
            ctx.report_fix("CS0661", name, message, Safety::Suggestion, edits);
        }
    }
}

/// `GetHashCode` over the instance fields.
fn equality_hash<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>) -> Vec<cslint_lint::Edit> {
    if t.flags.has(Flags::REF_LIKE) {
        return vec![];
    }
    let fields: Vec<MemberRef<'a>> =
        t.members().all.iter().copied().filter(|m| m.is_field() && !m.is_static() && !m.is_const() && !m.flags.has(Flags::SYNTHESIZED)).collect();
    let method = if fields.is_empty() {
        "public override int GetHashCode() => 0;".to_string()
    } else {
        let mut body = String::from("unchecked { var h = 17; ");
        for f in &fields {
            let value = if f.ty.is_value_type() && !f.ty.is_type_param() && f.ty.nullable_underlying().is_none() {
                format!("{}.GetHashCode()", f.name)
            } else {
                format!("({} is null ? 0 : {}.GetHashCode())", f.name, f.name)
            };
            body.push_str(&format!("h = h * 31 + {value}; "));
        }
        body.push_str("return h; }");
        format!("public override int GetHashCode() {{ {body} }}")
    };
    super::edits::new_members(ctx, node, &[method])
}

/// `Equals(object)` that compares with `==`.
fn equality_equals<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>, name: Node<'a>) -> Vec<cslint_lint::Edit> {
    if t.flags.has(Flags::REF_LIKE) {
        return vec![];
    }
    let own = format!("{}{}", name.text(), node.child(Field::TypeParameters).map_or("", Node::text));
    let optional = if ctx.model.nullable_at(node).annotations { "?" } else { "" };
    let method = format!("public override bool Equals(object{optional} obj) => obj is {own} other && this == other;");
    super::edits::new_members(ctx, node, &[method])
}

fn ambiguous_override<'a>(ctx: &mut Ctx<'a, '_>, m: MemberRef<'a>) {
    let tfm = &ctx.project.info.target_framework;
    let old = tfm.starts_with("net2") || tfm.starts_with("net3") || tfm.starts_with("net4") || tfm.starts_with("netstandard");
    if !old {
        return;
    }
    let Some(base) = ctx.project.overridden(m) else { return };
    let Some(def) = base.owner.def() else { return };
    let mut_ok = |q: &cslint_lint::semantic::symbol::Param<'a>| q.flags.has(Flags::OUT) || q.flags.has(Flags::REF) || q.flags.has(Flags::IN);
    let signature = |q: &cslint_lint::semantic::symbol::Param<'a>| base.map(q.ty);
    let first = def.members().named(m.name).iter().copied().find(|q| {
        q.kind == MemberKind::Method
            && q.type_params.len() == m.type_params.len()
            && q.params.len() == m.params.len()
            && q.params.iter().zip(m.params).all(|(p, r)| mut_ok(p) && signature(p).same(r.ty))
    });
    let Some(first) = first else { return };
    let first_sig: Vec<_> = first.params.iter().map(signature).collect();
    let count = def
        .members()
        .named(m.name)
        .iter()
        .filter(|q| {
            q.kind == MemberKind::Method
                && q.type_params.len() == m.type_params.len()
                && q.params.len() == m.params.len()
                && q.params.iter().zip(&first_sig).all(|(p, ty)| signature(p).same(*ty))
        })
        .count();
    if count > 1 {
        if let Some(name) = m.decl.and_then(Node::name) {
            ctx.report("CS1957", name, "Several base methods differ only by `ref`/`out` at run time");
        }
    }
}

fn hiding<'a>(ctx: &mut Ctx<'a, '_>, t: TypeRef<'a>, m: MemberRef<'a>) {
    let special = matches!(m.kind, MemberKind::Constructor | MemberKind::Destructor) || m.name.starts_with("op_") || m.explicit_interface.is_some();
    let Some(name) = m.decl.and_then(Node::name).filter(|_| !special && !m.name.starts_with('.')) else { return };
    let finalizer = m.kind == MemberKind::Method && m.name == "Finalize" && m.params.is_empty() && m.ty.is_void() && m.type_params.is_empty();
    if finalizer && t.is_class() && !m.is_override() {
        ctx.report("CS0465", name, "This method looks like a finalizer but is not one; write `~Type()` or rename it");
        return;
    }
    if m.is_override() {
        ambiguous_override(ctx, m);
        let obsolete = |x: MemberRef<'a>| x.attribute("ObsoleteAttribute").is_some();
        if !obsolete(m) && ctx.project.overridden(m).is_some_and(|b| obsolete(b.member)) {
            let edits =
                m.decl.filter(|d| std::ptr::eq(d.file(), ctx.file)).map(|d| super::edits::with_attribute(ctx, d, "System", "Obsolete")).unwrap_or_default();
            ctx.report_fix("CS0672", name, format!("`{}` overrides an obsolete member; mark it obsolete too", m.name), Safety::Suggestion, edits);
        }
        return;
    }
    let bases: Vec<Ty<'a>> = if t.is_interface() { ctx.project.all_interfaces(t.self_ty()) } else { ctx.project.base_of(t.self_ty()).into_iter().collect() };
    // An unresolved base type could declare anything.
    if bases.iter().any(|b| b.has_error()) {
        return;
    }
    let own = Found { member: m, owner: t.self_ty() };
    let hidden = bases.iter().flat_map(|b| ctx.project.lookup(*b, m.name)).find(|f| {
        let b = f.member;
        let accessible = b.access != Access::Private && (b.access != Access::Internal || b.container.assembly.name == t.assembly.name);
        let same = m.kind != MemberKind::Method
            || b.kind != MemberKind::Method
            || b.type_params.len() == m.type_params.len() && same_params(ctx.project.world, *f, own);
        accessible && same && b.kind != MemberKind::Constructor && b.explicit_interface.is_none()
    });
    let explicit_new = m.flags.has(Flags::NEW);
    match hidden {
        Some(_) if explicit_new => {}
        Some(f) => {
            let overridable = !t.is_interface() && f.member.kind == m.kind && (f.member.is_overridable() || f.member.is_abstract() || f.member.is_override());
            let holder = m.decl.map(|d| if d.is(Kind::VariableDeclarator) { d.parent().and_then(Node::parent).unwrap_or(d) } else { d });
            let at = holder.map_or(name.start(), |h| h.modifiers().next().or_else(|| h.ty()).unwrap_or(h).start());
            let (id, text) = if overridable {
                ("CS0114", format!("`{}` hides an inherited virtual member; add `override` or `new`", m.name))
            } else {
                ("CS0108", format!("`{}` hides an inherited member; say so with `new`", m.name))
            };
            ctx.report_fix(id, name, text, Safety::Suggestion, vec![insert(at, "new ")]);
        }
        None if explicit_new && !t.nested().iter().any(|n| n.name == m.name) => {
            let modifier = m.decl.and_then(|d| d.modifiers().find(|x| x.text() == "new"));
            let edits = modifier.map(|x| delete(x.start()..x.next_leaf().map_or(x.end(), Node::start))).into_iter().collect();
            ctx.report_fix("CS0109", name, format!("`{}` hides nothing; `new` is not needed", m.name), Safety::Safe, edits);
        }
        None => {}
    }
}

fn extern_missing_attribute<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.flags.has(Flags::EXTERN)) else { return };
    if m.attributes().is_empty() {
        if let Some(name) = node.name() {
            ctx.report("CS0626", name, format!("`{}` is extern, so it needs an attribute that says where it lives", m.name));
        }
    }
}

fn unused_fields<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let u = ctx.usage.member(m);
    if m.kind == MemberKind::Event {
        if u.reads + u.writes == 0 && !m.flags.any(Flags::ABSTRACT | Flags::EXTERN) && !m.container.is_interface() {
            ctx.report("CS0067", name, format!("Nothing raises the event `{}`", m.name));
        }
        return;
    }
    if !m.is_field()
        || m.is_const()
        || !m.attributes().is_empty()
        || ["StructLayoutAttribute", "InlineArrayAttribute"].iter().any(|a| m.container.attribute(a).is_some())
        || m.flags.has(Flags::FIXED)
        || u.by_ref
    {
        return;
    }
    // `CS9265` is about references.
    if super::compiler_signatures::is_reference_field(node) {
        return;
    }
    let private = m.access == Access::Private;
    let value = node.child(Field::Value);
    if private && u.reads == 0 {
        if u.writes == 0 && value.is_none() {
            ctx.report("CS0169", name, format!("`{}` is never used", m.name));
        } else if m.container.decls.get().is_some_and(|d| d.len() == 1) {
            // Storing the result of a computation may be the point; only constants are clearly pointless.
            let constant = |v: Option<Node<'a>>| v.is_some_and(|v| ctx.model.constant(v).is_some());
            let pointless = value.is_none_or(|v| constant(Some(v)))
                && ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(m)).all(|(n, _)| {
                    let whole = access_expression(n);
                    whole.parent().is_some_and(|a| a.is(Kind::AssignmentExpression) && whole.field() == Field::Left && constant(a.right()))
                });
            if pointless {
                ctx.report("CS0414", name, format!("`{}` is assigned but never read", m.name));
            }
        }
        return;
    }
    let shared = !private && !m.container.assembly.friends.get().is_none_or(Vec::is_empty);
    // Struct values can be filled in place, `field[0] = x`, without assigning the field.
    let in_place = m.ty.def().is_some_and(|d| d.is_struct() && d.special == Special::None);
    if u.writes == 0 && u.reads > 0 && !in_place && value.is_none() && !m.is_externally_visible() && !shared {
        ctx.report("CS0649", name, format!("Nothing assigns `{}`; it always has its default value", m.name));
    }
}

fn unreachable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let owned = node.parent().is_some_and(|p| p.kind().is_function_boundary() || p.kind().is_member_declaration() || p.is(Kind::AccessorDeclaration));
    if owned {
        completes(ctx, node);
    }
}

fn dead_code<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut first = node;
    while first.is(Kind::Block) {
        let Some(inner) = first.first_named() else { return };
        first = inner;
    }
    ctx.report("CS0162", first.first_leaf(), "Control never gets here");
}

fn sequence<'a>(ctx: &mut Ctx<'a, '_>, statements: impl Iterator<Item = Node<'a>>) -> bool {
    let (mut reachable, mut reported) = (true, false);
    for s in statements {
        if s.is(Kind::LocalFunctionStatement) {
            continue;
        }
        if s.is(Kind::LabeledStatement) {
            reachable = true;
        }
        if !reachable && !reported && !s.is(Kind::EmptyStatement) {
            dead_code(ctx, s);
            reported = true;
        }
        if !reported {
            reachable = completes(ctx, s);
        }
    }
    reachable
}

/// Whether control can reach the end of the statement. Reports code that cannot run on the way.
fn completes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) -> bool {
    let known = |c: Option<Node<'a>>| c.and_then(|c| ctx.model.constant(c)).and_then(|c| if let Const::Bool(b) = c { Some(*b) } else { None });
    let leaves = |kind: Kind| {
        node.walk_same_function()
            .any(|n| n.is(kind) && n.ancestors().find(|a| a.kind().is_loop() || kind == Kind::BreakStatement && a.is(Kind::SwitchStatement)) == Some(node))
    };
    match node.kind() {
        Kind::ReturnStatement | Kind::ThrowStatement | Kind::BreakStatement | Kind::ContinueStatement | Kind::GotoStatement => false,
        Kind::YieldStatement => !node.has(Kind::KwBreak),
        Kind::Block => sequence(ctx, node.named()),
        Kind::IfStatement => {
            let condition = known(node.condition());
            let mut branch = |body: Option<Node<'a>>, dead: bool| match body {
                Some(b) if dead => {
                    dead_code(ctx, b);
                    false
                }
                Some(b) => completes(ctx, b),
                None => !dead,
            };
            let then = branch(node.child(Field::Consequence), condition == Some(false));
            let other = branch(node.child(Field::Alternative).and_then(Node::body), condition == Some(true));
            then || other
        }
        Kind::WhileStatement | Kind::ForStatement => {
            let condition = node.condition();
            let forever = condition.is_none() || known(condition) == Some(true);
            let (breaks, continues) = (leaves(Kind::BreakStatement), leaves(Kind::ContinueStatement));
            if let Some(body) = node.body() {
                if known(condition) == Some(false) {
                    dead_code(ctx, body);
                } else if !completes(ctx, body) && !continues {
                    if let Some(update) = node.child(Field::Update) {
                        dead_code(ctx, update);
                    }
                }
            }
            !forever || breaks
        }
        Kind::DoStatement => {
            let forever = known(node.condition()) == Some(true);
            let (breaks, continues) = (leaves(Kind::BreakStatement), leaves(Kind::ContinueStatement));
            let end = node.body().is_none_or(|b| completes(ctx, b)) || continues;
            end && !forever || breaks
        }
        Kind::ForeachStatement => {
            node.body().map(|b| completes(ctx, b));
            true
        }
        Kind::SwitchStatement => {
            let breaks = leaves(Kind::BreakStatement);
            let sections: Vec<Node<'a>> = node.descendants().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)).collect();
            let default = sections.iter().any(|s| s.has(Kind::DefaultLabel));
            for s in sections {
                sequence(ctx, s.named().filter(|n| n.kind().is_statement()));
            }
            !default || breaks
        }
        Kind::TryStatement => {
            let mut end = node.body().or_else(|| node.find(Kind::Block)).is_none_or(|b| completes(ctx, b));
            for c in node.find_all(Kind::CatchClause) {
                end |= c.body().or_else(|| c.find(Kind::Block)).is_none_or(|b| completes(ctx, b));
            }
            let finally = node.find(Kind::FinallyClause).and_then(|f| f.body().or_else(|| f.find(Kind::Block)));
            finally.is_none_or(|f| completes(ctx, f)) && end
        }
        Kind::UsingStatement | Kind::LockStatement | Kind::FixedStatement | Kind::CheckedStatement | Kind::UnsafeStatement | Kind::LabeledStatement => {
            match node.body().or_else(|| node.named().filter(|n| n.kind().is_statement()).last()) {
                Some(b) => completes(ctx, b),
                None => true,
            }
        }
        _ => true,
    }
}

/// Names that refer to the member, without its declaration.
pub fn explicit_uses<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> Vec<Node<'a>> {
    let own = m.decl.and_then(Node::name);
    ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && Some(*n) != own).map(|(n, _)| n).collect()
}

fn volatile_ref<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !(node.has_modifier("ref") || node.has_modifier("out")) {
        return;
    }
    // These treat the field as volatile themselves.
    let call = node.parent().and_then(Node::parent).and_then(|c| ctx.model.call(c));
    if call.is_some_and(|m| m.container.namespace == "System.Threading" && matches!(m.container.name, "Interlocked" | "Volatile")) {
        return;
    }
    let Some(expr) = node.expr() else { return };
    let target = expr.unparen();
    let sym = ctx.model.sym(target);
    let sym = if matches!(sym, Sym::None) { target.name().map_or(sym, |n| ctx.model.sym(n)) } else { sym };
    let Sym::Member(m) = sym else { return };
    if m.kind == MemberKind::Field && m.flags.has(Flags::VOLATILE) {
        ctx.report("CS0420", target, "A volatile field is passed by reference; the reference is not treated as volatile");
    }
}

fn comparisons<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.is(Kind::BinaryExpression) {
        let target = node.ty().or_else(|| node.right()).or_else(|| node.child(Field::Pattern).filter(|p| p.is(Kind::TypePattern)).and_then(Node::first_named));
        let (Some(e), Some(target)) = (node.expr().or_else(|| node.left()), target) else { return };
        let (from, to) = (ctx.model.ty(e), ctx.model.ty(target));
        if from.is_value_type() && from.is_known() && from.nullable_underlying().is_none() && from.same(to) {
            ctx.report("CS0183", node, "This test always succeeds");
            return;
        }
        if from.is_known() && to.is_known() && !from.has_error() && !to.has_error() && !from.is_type_param() && !to.is_type_param() {
            let from_value = from.is_value_type() && from.nullable_underlying().is_none();
            if from_value {
                let compatible = from.same(to)
                    || to.is_object()
                    || (to.is_interface() && ctx.project.all_interfaces(from).iter().any(|i| i.same(to)))
                    || to.def().is_some_and(|d| d.namespace == "System" && matches!(d.name, "ValueType" | "Enum"));
                if !compatible {
                    ctx.report("CS0184", node, "The expression can never be of this type");
                }
            }
        }
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let equality = matches!(node.op(), "==" | "!=");
    if !equality && !matches!(node.op(), "<" | ">" | "<=" | ">=") {
        return;
    }
    let (lt, rt) = (ctx.model.ty(l), ctx.model.ty(r));
    let null = |n: Node<'a>| n.unparen().is(Kind::NullLiteral);
    let plain_value = |t: Ty<'a>| t.is_known() && (t.is_numeric() || t.is_bool() || t.is_enum()) && t.nullable_underlying().is_none();
    if equality && (null(r) && plain_value(lt) || null(l) && plain_value(rt)) {
        ctx.report("CS0472", node, "A plain value is never null, so the result never changes");
        return;
    }
    if equality && !null(l) && !null(r) {
        let object = |t: Ty<'a>| t.is(Special::Object);
        let compares = |t: Ty<'a>| t.is_string() || t.def().is_some_and(|d| d.is_class() && !d.members().named("op_Equality").is_empty());
        if object(lt) && compares(rt) {
            ctx.report("CS0252", node, "This compares references; cast the left side to compare values");
        } else if object(rt) && compares(lt) {
            ctx.report("CS0253", node, "This compares references; cast the right side to compare values");
        }
    }
    for (value, constant) in [(l, r), (r, l)] {
        let range = match ctx.model.ty(value).special() {
            Special::Byte => 0..=255,
            Special::SByte => -128..=127,
            Special::Int16 => -32768..=32767,
            Special::UInt16 | Special::Char => 0..=65535,
            Special::UInt32 => 0..=u32::MAX as i128,
            _ => continue,
        };
        let out = ctx.model.constant(constant).and_then(Const::as_int).is_some_and(|c| !range.contains(&c));
        if out && ctx.model.constant(value).is_none() {
            ctx.report("CS0652", node, "The constant is outside the range of the other operand's type");
        }
    }
}

fn assigned_condition<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(c) = node.condition().filter(|c| c.is(Kind::AssignmentExpression) && c.op() == "=") else { return };
    if c.right().is_some_and(|r| ctx.model.constant(r).is_some()) && ctx.model.ty(c).is_bool() {
        ctx.report("CS0665", c, "This assigns a constant instead of comparing; did you mean `==`?");
    }
}

fn hidden_type_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let outer = owner
        .ancestors()
        .filter(|a| a.kind().is_type_declaration())
        .filter_map(|a| a.find(Kind::TypeParameterList))
        .any(|l| l.find_all(Kind::TypeParameter).any(|p| p.name().is_some_and(|n| n.text() == name.text())));
    if outer && !owner.is(Kind::LocalFunctionStatement) {
        ctx.report("CS0693", name, format!("`{}` hides the outer type parameter of the same name", name.text()));
    }
}

pub fn obsolete<'a>(attribute: Option<&'a Attr<'a>>) -> Option<bool> {
    // A custom diagnostic id replaces the compiler's.
    if attribute?.named_arg("DiagnosticId").is_some() {
        return None;
    }
    let args = &attribute?.args;
    // The compiler treats `error: true` as an error, not a warning.
    if matches!(args.get(1), Some(AttrValue::Const(Const::Bool(true)))) { None } else { Some(!args.is_empty()) }
}

fn whole_file<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    for d in ctx.file.directives.iter().filter(|d| d.kind == DirectiveKind::Warning && d.active) {
        let text = ctx.file.slice(d.start..d.end);
        let message = text.trim_start_matches(['#', ' ', '\t']).trim_start_matches("warning").trim();
        let start = d.start + (message.as_ptr() as usize - text.as_ptr() as usize) as u32;
        ctx.report("CS1030", start..start + message.len() as u32, message.to_string());
    }
    let old = |t: TypeRef<'a>| std::iter::successors(Some(t), |t| t.container).any(|t| t.attribute("ObsoleteAttribute").is_some());
    let mut found = Vec::new();
    for (n, info) in ctx.model.nodes() {
        let creation = n.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::ConstructorInitializer]);
        if !creation && !n.is_any(&[Kind::Identifier, Kind::GenericName]) {
            continue;
        }
        let (attribute, name) = match info.sym {
            Sym::Member(m) if creation == (m.kind == MemberKind::Constructor) => (m.attribute("ObsoleteAttribute"), m.name),
            Sym::Type(t) if !creation => (t.attribute("ObsoleteAttribute"), t.name),
            _ => continue,
        };
        let Some(explained) = obsolete(attribute) else { continue };
        // Obsolete code may use other obsolete code.
        let excused = ctx.model.enclosing_type(n).is_some_and(old)
            || n.ancestors().filter_map(|a| ctx.model.member_at(a)).any(|m| m.attribute("ObsoleteAttribute").is_some());
        let named = n.ancestors().any(|a| a.is(Kind::UsingDirective) || a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"));
        if excused || named {
            continue;
        }
        let access = access_expression(n);
        let whole = access.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(access)).unwrap_or(access);
        found.push((if explained { "CS0618" } else { "CS0612" }, whole, name));
    }
    for (id, at, name) in found {
        let message = format!("`{}` is obsolete", name.trim_start_matches('.'));
        let owner = at.ancestors().find(|a| a.kind().is_member_declaration() || a.kind().is_type_declaration());
        let edits = owner
            .filter(|o| !o.has_modifier("override") && !o.has_modifier("abstract"))
            .map(|o| super::edits::with_attribute(ctx, o, "System", "Obsolete"))
            .unwrap_or_default();
        ctx.report_fix(id, at, message, Safety::Suggestion, edits);
    }
    if ctx.project.info.documentation {
        undocumented(ctx, root);
    }
}

pub fn has_doc_comment<'a>(ctx: &Ctx<'a, '_>, declaration: Node<'a>) -> bool {
    let from = declaration.prev_leaf().map_or(0, Node::end);
    ctx.file.comments_in(from..declaration.start()).any(|c| c.doc)
}

fn undocumented<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    for n in root.walk() {
        let holder = if n.is(Kind::VariableDeclarator) { n.parent().and_then(Node::parent) } else { Some(n) };
        let (visible, documented) = if let Some(t) = ctx.model.type_at(n).filter(|_| n.kind().is_type_declaration()) {
            let decls = t.decls.get().map_or(&[][..], Vec::as_slice);
            let elsewhere = decls.iter().any(|d| {
                let from = d.prev_leaf().map_or(0, Node::end);
                d.file().comments_in(from..d.start()).any(|c| c.doc)
            });
            (t.is_externally_visible() && decls.first() == Some(&n), elsewhere)
        } else if let Some(m) = ctx.model.member_at(n).filter(|m| m.kind != MemberKind::Destructor && !m.flags.has(Flags::SYNTHESIZED)) {
            (m.is_externally_visible(), holder.is_some_and(|h| has_doc_comment(ctx, h)))
        } else {
            continue;
        };
        let at = n.name().or_else(|| n.find(Kind::This)).or_else(|| n.operator());
        if let Some(name) = at.filter(|_| visible && !documented) {
            let decl = if n.is(Kind::VariableDeclarator) { holder.unwrap_or(n) } else { n };
            let indent = ctx.file.indent_at(decl.start());
            let line = ctx.file.line_range(decl.line()).start;
            let alone = ctx.file.line_col(decl.start()).1 as usize == indent.len() && ctx.file.slice(line..decl.start()).trim().is_empty();
            let edits = if alone {
                let nl = ctx.file.newline();
                vec![cslint_lint::insert(decl.start(), format!("/// <summary>{nl}{indent}/// {nl}{indent}/// </summary>{nl}{indent}"))]
            } else {
                vec![]
            };
            ctx.report_fix("CS1591", name, format!("Callers can see `{}` but nothing documents it", name.text()), Safety::Safe, edits);
        }
    }
}

/// Use of an `[Experimental]` symbol without a usable diagnostic id.
fn experimental_usage<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let marked = |a: &Attr<'a>| a.is("System.Diagnostics.CodeAnalysis.ExperimentalAttribute");
    let mut found = Vec::new();
    for (n, info) in ctx.model.nodes() {
        let creation = n.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::ConstructorInitializer]);
        if !creation && !n.is_any(&[Kind::Identifier, Kind::GenericName]) {
            continue;
        }
        let (attribute, name) = match info.sym {
            Sym::Member(m) if creation == (m.kind == MemberKind::Constructor) => (m.attribute("ExperimentalAttribute"), m.name),
            Sym::Type(t) if !creation => (t.attribute("ExperimentalAttribute"), t.name),
            _ => continue,
        };
        let Some(a) = attribute.filter(|a| marked(a)) else { continue };
        let id = a.args.first().and_then(|v| if let AttrValue::Const(Const::Str(s)) = v { Some(s.as_str()) } else { None });
        if id.is_some_and(|s| !s.trim().is_empty()) {
            continue;
        }
        let message =
            a.named_arg("Message").and_then(|v| if let AttrValue::Const(Const::Str(s)) = v { Some(s.as_str()) } else { None }).filter(|s| !s.is_empty());
        let excused = ctx.model.enclosing_type(n).is_some_and(|t| {
            std::iter::successors(Some(t), |t| t.container)
                .any(|t| t.attribute("ObsoleteAttribute").is_some() || t.attribute("ExperimentalAttribute").is_some())
        }) || n
            .ancestors()
            .filter_map(|a| ctx.model.member_at(a))
            .any(|m| m.attribute("ObsoleteAttribute").is_some() || m.attribute("ExperimentalAttribute").is_some());
        if excused || n.ancestors().any(|a| a.is(Kind::UsingDirective) || a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof")) {
            continue;
        }
        let access = access_expression(n);
        let whole = access.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(access)).unwrap_or(access);
        found.push((if message.is_some() { "CS9268" } else { "CS9204" }, whole, name, message.map(str::to_string)));
    }
    found.sort_by_key(|(_, n, _, _)| n.id());
    for (id, at, name, message) in found {
        let text = match message {
            Some(message) => format!("`{}` is experimental: {message}", name.trim_start_matches('.')),
            None => format!("`{}` is experimental", name.trim_start_matches('.')),
        };
        ctx.report(id, at, text);
    }
}
