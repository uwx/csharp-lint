//! Compiler warnings that compare a declaration with its attributes, its contract or the rest of the program.
use super::compiler::explicit_uses;
use super::compiler_references::escape;
use super::nullable_types::{annotations_differ, disagree};
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef, Param, Special, TypeRef};
use cslint_lint::semantic::ty::{Ann, Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration];
const EVENTS: &[Kind] = &[Kind::EventDeclaration, Kind::VariableDeclarator];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS0197", "CS1690"], kinds: &[Kind::Argument, Kind::MemberAccessExpression], run: marshalled_field },
    Check { ids: &["CS7035"], kinds: &[Kind::Attribute], run: file_version },
    Check {
        ids: &["CS4024", "CS4025", "CS4026", "CS7080", "CS7081", "CS7082", "CS8960", "CS8961", "CS8962", "CS8963", "CS8965", "CS8966"],
        kinds: &[Kind::Parameter],
        run: caller_information,
    },
    Check { ids: &["CS8383"], kinds: &[Kind::BinaryExpression], run: compared_tuple_names },
    Check { ids: &["CS8907"], kinds: &[Kind::RecordDeclaration], run: unread_record_parameter },
    Check { ids: &["CS8974", "CS9198"], kinds: &[Kind::CompilationUnit], run: method_groups },
    Check { ids: &["CS9256"], kinds: &[Kind::PropertyDeclaration], run: partial_property },
    Check { ids: &["CS0440"], kinds: &[Kind::UsingDirective], run: global_alias },
    Check { ids: &["CS0028", "CS0402", "CS7022", "CS8892"], kinds: &[Kind::MethodDeclaration], run: entry_point },
    Check { ids: &["CS0473", "CS8643"], kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::EventDeclaration], run: explicit_implementation },
    Check { ids: &["CS8608", "CS8612", "CS8615"], kinds: EVENTS, run: event_contract },
    Check { ids: &["CS7023"], kinds: &[Kind::IsExpression, Kind::AsExpression], run: static_operand },
    Check { ids: &["CS8633", "CS8770", "CS9196", "CS9197"], kinds: &[Kind::MethodDeclaration], run: method_contract },
    Check { ids: &["CS9200"], kinds: &[Kind::Parameter], run: reference_default },
    Check { ids: &["CS9336"], kinds: &[Kind::OrPattern], run: redundant_alternative },
    Check {
        ids: &["CS9080", "CS9081", "CS9082", "CS9083", "CS9084", "CS9087", "CS9088", "CS9089", "CS9090", "CS9091", "CS9092"],
        kinds: &[Kind::ReturnStatement, Kind::ArrowExpressionClause, Kind::AssignmentExpression],
        run: escaping_reference,
    },
    Check { ids: &["CS9266"], kinds: &[Kind::PropertyDeclaration], run: ignored_backing_field },
    Check { ids: &["CS8670"], kinds: &[Kind::AssignmentExpression], run: nullable_member_initializer },
    Check { ids: &["CS8897", "CS8898"], kinds: &[Kind::MethodDeclaration], run: static_in_signature },
    Check { ids: &["CS9265"], kinds: &[Kind::VariableDeclarator], run: unassigned_reference },
    Check { ids: &["CS9183", "CS9184"], kinds: &[Kind::StructDeclaration], run: inline_array_members },
    Check { ids: &["CS8387"], kinds: &[Kind::LocalFunctionStatement], run: repeated_type_parameter },
    Check { ids: &["CS8512", "CS8513"], kinds: &[Kind::CaseLabel, Kind::IsExpression, Kind::IsPatternExpression], run: underscore },
    Check { ids: &["CS0728"], kinds: &[Kind::UsingStatement, Kind::LockStatement], run: replaced_resource },
    Check { ids: &["CS0436"], kinds: &[Kind::CompilationUnit], run: conflicting_types },
    Check { ids: TYPE_CHECKS, kinds: TYPES, run: captured_twice },
];

const TYPE_CHECKS: &[&str] = &["CS9124"];

/// A field of an object that may live elsewhere.
fn is_marshalled<'a>(ctx: &Ctx<'a, '_>, access: Node<'a>) -> bool {
    access.is(Kind::MemberAccessExpression)
        && access.expr().is_some_and(|e| !e.is_any(&[Kind::This, Kind::Base]) && !ctx.model.is_type_name(e))
        && ctx.model.member(access).is_some_and(|m| {
            m.is_field() && !m.is_static() && ctx.project.base_chain(m.container.self_ty()).any(|b| b.is_named("System", "MarshalByRefObject", 0))
        })
}

fn marshalled_field<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().map(Node::unparen).filter(|e| is_marshalled(ctx, *e)) else { return };
    if node.is(Kind::MemberAccessExpression) {
        if ctx.model.ty(e).is_value_type() {
            ctx.report("CS1690", e, "Reaching into this field fails if the object lives in another application domain");
        }
    } else if node.has_modifier("ref") || node.has_modifier("out") {
        ctx.report("CS0197", e, "Passing this field by reference fails if the object lives in another application domain");
    }
}

pub fn attribute_is<'a>(node: Node<'a>, name: &str) -> bool {
    node.name().and_then(|n| n.text().rsplit('.').next()).is_some_and(|n| n.trim_end_matches("Attribute") == name)
}

fn file_version<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !attribute_is(node, "AssemblyFileVersion") {
        return;
    }
    let argument = node.walk().find(|n| ctx.model.constant(*n).is_some_and(|c| c.as_str().is_some()));
    let Some((at, text)) = argument.and_then(|a| Some((a, ctx.model.constant(a)?.as_str()?))) else { return };
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() > 4 || parts.iter().any(|p| p.parse::<u16>().is_err()) {
        ctx.report("CS7035", at, "A file version has up to four numbers: `1.2.3.4`");
    }
}

/// `[CallerLineNumber]` and its siblings, most important first.
const CALLER: [&str; 4] = ["CallerLineNumber", "CallerFilePath", "CallerMemberName", "CallerArgumentExpression"];

fn caller_information<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut found: [Option<Node<'a>>; 4] = [None; 4];
    for a in node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)) {
        if let Some(i) = CALLER.iter().position(|c| attribute_is(a, c)) {
            found[i] = Some(a);
        }
    }
    let Some(winner) = found.iter().position(Option::is_some) else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let explicit = owner.has(Kind::ExplicitInterfaceSpecifier) || owner.is_any(&[Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration]);
    if explicit {
        for (id, a) in ["CS4024", "CS4025", "CS4026", "CS8966"].into_iter().zip(found) {
            if let Some(a) = a {
                ctx.report(id, a, "No caller can leave the argument out, so the compiler never fills it in");
            }
        }
        return;
    }
    let overridden = |by: usize| format!("`[{}]` decides the value", CALLER[by]);
    if let Some(a) = found[1].filter(|_| winner == 0) {
        ctx.report("CS7082", a, overridden(0));
    }
    if let Some(a) = found[2].filter(|_| winner < 2) {
        ctx.report(if winner == 0 { "CS7081" } else { "CS7080" }, a, overridden(winner));
    }
    let Some(a) = found[3] else { return };
    if winner < 3 {
        ctx.report(["CS8960", "CS8961", "CS8962"][winner], a, overridden(winner));
        return;
    }
    let Some(target) = a.walk().find_map(|n| ctx.model.constant(n)).and_then(Const::as_str) else { return };
    let own = node.name().is_some_and(|n| n.text() == target);
    if own {
        ctx.report("CS8965", a, "The attribute refers to the parameter it is on");
    } else if !owner.params().filter_map(Node::name).any(|n| n.text() == target) {
        ctx.report("CS8963", a, format!("There is no parameter `{target}`"));
    }
}

fn compared_tuple_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(l), Some(r)) = (node.left().map(Node::unparen), node.right().map(Node::unparen)) else { return };
    let names = |e: Node<'a>| -> Option<Vec<(Option<&'a str>, Option<Node<'a>>)>> {
        if e.is(Kind::TupleExpression) {
            return Some(e.find_all(Kind::Argument).map(|a| (a.name().map(Node::text), a.name())).collect());
        }
        let TyKind::Tuple(elements, names) = ctx.model.ty(e).kind else { return None };
        Some((0..elements.len()).map(|i| (names.get(i).copied().flatten(), None)).collect())
    };
    let (Some(a), Some(b)) = (names(l), names(r)) else { return };
    let mut ignored = Vec::new();
    for ((x, left), (y, right)) in a.into_iter().zip(b) {
        if x == y {
            continue;
        }
        // With two explicit names the second one is the odd one out.
        ignored.extend(right.or(left));
    }
    for n in ignored {
        ctx.report("CS8383", n, format!("The other tuple has no `{}` here, so the name means nothing", n.text()));
    }
}

fn unread_record_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    for p in node.params() {
        let (Some(local), Some(name)) = (ctx.model.declared(p), p.name()) else { continue };
        let declared = t.members().named(name.text()).iter().any(|m| m.decl.is_some_and(|d| d.is_any(&[Kind::PropertyDeclaration, Kind::VariableDeclarator])));
        let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n != name);
        if declared && !used {
            ctx.report("CS8907", name, format!("The member `{}` does not take its value from this parameter", name.text()));
        }
    }
}

/// The way a parameter takes its argument.
fn passing<'a>(p: &Param<'a>) -> (bool, bool, bool, bool) {
    let readonly = p.flags.has(Flags::REF_READONLY);
    (p.flags.has(Flags::REF) && !readonly, p.flags.has(Flags::OUT), p.flags.has(Flags::IN) && !readonly, readonly)
}

/// `in` on one side and `ref readonly` on the other.
fn passing_differs<'a>(a: &[Param<'a>], b: &[Param<'a>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).any(|(x, y)| {
            let (x, y) = (passing(x), passing(y));
            x != y && (x.3 || y.3)
        })
}

fn method_groups<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut found = Vec::new();
    for (n, i) in ctx.model.nodes() {
        let Sym::Member(m) = i.sym else { continue };
        if m.kind != MemberKind::Method || !n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
            continue;
        }
        let part = n.parent().is_some_and(|p| {
            p.is(Kind::MemberAccessExpression) && p.name() == Some(n)
                || p.is(Kind::InvocationExpression)
                || p.name() == Some(n)
                || p.is(Kind::Argument) && n.ancestor(Kind::InvocationExpression).is_some_and(|c| c.expr().is_some_and(|e| e.text() == "nameof"))
        });
        if part || m.decl.is_some_and(|d| d.name() == Some(n)) {
            continue;
        }
        if i.target.is_object() {
            found.push(("CS8974", n, format!("This stores the method `{}` itself; call it if you want its result", m.name)));
        } else if i.target.def().filter(|d| d.is_delegate()).and_then(|d| d.invoke()).is_some_and(|d| passing_differs(m.params, d.params)) {
            found.push(("CS9198", n, format!("`{}` and the delegate pass a parameter in different ways", m.name)));
        }
    }
    found.sort_by_key(|(_, n, _)| n.id());
    for (id, n, message) in found {
        ctx.report(id, n, message);
    }
}

fn partial_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let bodies = |n: Node<'a>| {
        n.has(Kind::ArrowExpressionClause)
            || n.child(Field::Accessors)
                .is_some_and(|l| l.find_all(Kind::AccessorDeclaration).any(|a| a.body().is_some() || a.has(Kind::ArrowExpressionClause)))
    };
    if !node.has_modifier("partial") || !bodies(node) {
        return;
    }
    let (Some(name), Some(owner)) = (node.name(), ctx.model.enclosing_type(node)) else { return };
    let code = |n: Node<'a>| n.ty().map(|t| t.leaves().map(Node::text).collect::<String>());
    let parts = owner.decls.get().into_iter().flatten().flat_map(|d| d.descendants());
    let other =
        parts.filter(|n| n.is(Kind::PropertyDeclaration) && *n != node && n.has_modifier("partial")).find(|n| n.name().map(Node::text) == Some(name.text()));
    if other.is_some_and(|o| code(o) != code(node)) {
        ctx.report("CS9256", name, format!("The two declarations of `{}` differ", name.text()));
    }
}

fn global_alias<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(name) = node.name().filter(|n| n.text() == "global") {
        ctx.report("CS0440", name, "`global::` always means the global namespace, never this alias");
    }
}

fn entry_point<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name().filter(|n| n.text() == "Main" && node.has_modifier("static") && ctx.project.info.is_executable) else { return };
    let Some(m) = ctx.model.member_at(node) else { return };
    let generic = |m: MemberRef<'a>| !m.type_params.is_empty() || !m.container.all_type_params().is_empty();
    let task = |m: MemberRef<'a>| m.ty.is(Special::Task) || m.ty.is(Special::TaskT) && m.ty.args().first().is_some_and(|a| a.is(Special::Int32));
    let shaped = |m: MemberRef<'a>| {
        let result = m.ty.is_void() || m.ty.is(Special::Int32) || task(m);
        let parameters = match m.params {
            [] => true,
            [p] => p.ty.element().is_some_and(Ty::is_string) && !p.by_ref(),
            _ => false,
        };
        result && parameters
    };
    let statements = ctx.project.files.iter().any(|f| f.root().has(Kind::GlobalStatement));
    if statements {
        if shaped(m) && !generic(m) {
            ctx.report("CS7022", name, "The program starts with its top-level statements, not here");
        }
        return;
    }
    let chosen = ctx.project.info.properties.get("startupobject").filter(|s| !s.is_empty());
    if chosen.is_some_and(|s| *s != m.container.full_name()) {
        return;
    }
    if !shaped(m) {
        ctx.report("CS0028", name, "A program cannot start with a method of this shape");
    } else if generic(m) {
        ctx.report("CS0402", name, "A program cannot start in something generic");
    } else if task(m) {
        let types = ctx.project.types.get().into_iter().flatten().filter(|t| chosen.is_none_or(|s| *s == t.full_name()));
        let synchronous = types.flat_map(|t| t.members().named("Main")).any(|x| x.is_static() && shaped(x) && !generic(x) && !task(x));
        if synchronous {
            ctx.report("CS8892", name, "The program starts with the synchronous `Main`");
        }
    }
}

fn explicit_implementation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let (Some(interface), Some(name)) = (m.explicit_interface, node.name()) else { return };
    if m.kind == MemberKind::Method {
        let named = interface.def().map_or(&[][..], |d| d.members().named(m.name));
        let map = |t: Ty<'a>| interface.def().map_or(t, |d| cslint_lint::semantic::relations::substitute(ctx.project.world, t, d, interface.args()));
        let same = |x: &&MemberRef<'a>| {
            x.kind == MemberKind::Method
                && x.params.len() == m.params.len()
                && x.type_params.len() == m.type_params.len()
                && x.params.iter().zip(m.params).all(|(a, b)| map(a.ty).same(b.ty) && passing(a) == passing(b))
        };
        if named.iter().filter(same).count() > 1 {
            ctx.report("CS0473", name, "More than one method of the interface fits, and which one this implements is open");
        }
    }
    let listed = m.container.interfaces().iter().find(|i| i.same(interface));
    if listed.is_some_and(|i| annotations_differ(*i, interface)) && ctx.model.nullable_at(name).warnings {
        if let Some(specifier) = node.find(Kind::ExplicitInterfaceSpecifier) {
            ctx.report("CS8643", specifier.first_named().unwrap_or(specifier), "The base list has this interface with different annotations");
        }
    }
}

fn event_contract<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Event), node.name()) else { return };
    if !ctx.model.nullable_at(name).warnings {
        return;
    }
    let overridden: Vec<_> = ctx.project.overridden(m).into_iter().collect();
    let (id, bases) = if !overridden.is_empty() {
        ("CS8608", overridden)
    } else {
        (if m.explicit_interface.is_some() { "CS8615" } else { "CS8612" }, ctx.project.implemented(m))
    };
    if bases.into_iter().any(|b| disagree(ctx.project, b.map(b.member.ty), m.ty)) {
        ctx.report(id, name, format!("The type of `{}` and its contract disagree about `null`", m.name));
    }
}

fn static_operand<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.ty().or_else(|| node.right()).is_some_and(|t| ctx.model.ty(t).def().is_some_and(|d| d.is_static())) {
        ctx.report("CS7023", node, "Nothing is an instance of a static type");
    }
}

fn method_contract<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let overridden: Vec<_> = ctx.project.overridden(m).into_iter().collect();
    let overrides = !overridden.is_empty();
    let bases = if overrides { overridden } else { ctx.project.implemented(m) };
    if ctx.model.nullable_at(name).warnings {
        let looser = !overrides
            && m.explicit_interface.is_none()
            && bases.iter().any(|b| {
                m.type_params.iter().zip(b.member.type_params).any(|(own, base)| {
                    let (own, base) = (own.constraints(), base.constraints());
                    own.class_nullable != base.class_nullable && own.class == base.class || own.not_null != base.not_null && !own.class && !base.class
                })
            });
        if looser {
            ctx.report("CS8633", name, format!("The constraints of `{}` and its contract disagree about `null`", m.name));
        }
        let returns = |x: MemberRef<'a>| x.attribute("DoesNotReturnAttribute").is_none();
        if returns(m) && bases.iter().any(|b| !returns(b.member)) {
            ctx.report("CS8770", name, format!("The contract of `{}` never returns; say so with `[DoesNotReturn]`", m.name));
        }
    }
    if bases.iter().any(|b| passing_differs(m.params, b.member.params)) {
        ctx.report("CS9196", name, format!("`{}` and its contract pass a parameter in different ways", m.name));
        return;
    }
    if !bases.is_empty() || m.is_static() {
        return;
    }
    let Some(base) = ctx.project.base_of(m.container.self_ty()) else { return };
    let hidden = ctx.project.lookup(base, m.name).into_iter().any(|f| {
        f.member.is_method()
            && f.member.params.len() == m.params.len()
            && f.member.params.iter().zip(m.params).all(|(a, b)| f.map(a.ty).same(b.ty))
            && passing_differs(m.params, f.member.params)
    });
    if hidden {
        ctx.report("CS9197", name, format!("`{}` and the method it hides pass a parameter in different ways", m.name));
    }
}

fn reference_default<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let value = node.child(Field::Value).or_else(|| node.children().skip_while(|c| !c.is(Kind::Eq)).nth(1));
    if let Some(value) = value.filter(|_| node.has_modifier("ref") && node.has_modifier("readonly")) {
        ctx.report("CS9200", value, "A reference has nothing to refer to when the argument is left out");
    }
}

/// `not A or B` where `B` already is no `A`.
fn redundant_alternative<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.parent().is_some_and(|p| p.is(Kind::OrPattern)) {
        return;
    }
    let mut parts = Vec::new();
    let mut pending = vec![node];
    while let Some(p) = pending.pop() {
        if p.is(Kind::OrPattern) {
            pending.extend(p.named().collect::<Vec<_>>().into_iter().rev());
        } else {
            parts.push(p);
        }
    }
    let constant = |p: Node<'a>| if p.is(Kind::ConstantPattern) { p.expr().or_else(|| p.first_named()).and_then(|e| ctx.model.constant(e)) } else { None };
    let tested = |p: Node<'a>| -> Option<Ty<'a>> {
        let t = if p.is(Kind::ConstantPattern) {
            p.expr().or_else(|| p.first_named()).filter(|e| ctx.model.is_type_name(*e))
        } else if p.is(Kind::TypePattern) {
            p.ty().or_else(|| p.first_named())
        } else {
            None
        };
        t.map(|t| ctx.model.ty(t)).filter(|t| t.is_known())
    };
    let mut excluded: Option<Node<'a>> = None;
    let mut found = Vec::new();
    for p in parts {
        if p.is(Kind::NegatedPattern) {
            excluded = excluded.or_else(|| p.first_named().map(Node::unparen));
            continue;
        }
        let Some(x) = excluded else { continue };
        let covered = match (constant(x), constant(p), tested(x), tested(p)) {
            (Some(a), Some(b), ..) => a != b,
            // Values of one type are never values of an unrelated one.
            (_, _, Some(a), Some(b)) => {
                let closed = |t: Ty<'a>| t.is_value_type() || t.def().is_some_and(|d| d.is_sealed());
                (closed(a) || closed(b))
                    && !a.same(b)
                    && !ctx.project.derives_from(a, b)
                    && !ctx.project.derives_from(b, a)
                    && !a.is_interface()
                    && !b.is_interface()
            }
            (_, Some(b), Some(_), _) => *b == Const::Null,
            (Some(a), _, _, Some(_)) => *a == Const::Null,
            _ => false,
        };
        if covered {
            found.push(p);
        }
    }
    for p in found {
        ctx.report("CS9336", p, "The alternative before it already covers this; parentheses after `not` may be missing");
    }
}

pub fn in_unsafe<'a>(node: Node<'a>) -> bool {
    node.ancestors().any(|a| a.has_modifier("unsafe") || a.is(Kind::UnsafeStatement))
}

/// References to variables that end with the method. The compiler only allows these in unsafe code.
fn escaping_reference<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !in_unsafe(node) {
        return;
    }
    let by_reference = |l: LocalRef<'a>| l.flags.any(Flags::REF | Flags::OUT | Flags::IN);
    let stack = |e: Node<'a>| e.unparen().is(Kind::StackallocExpression);
    let initial = |l: LocalRef<'a>| l.decl.child(Field::Value);
    if node.is(Kind::AssignmentExpression) {
        let target = node.left().and_then(|l| ctx.model.local(l.unparen()));
        let spans = target.filter(|l| l.kind == LocalKind::Local && l.ty.is_named("System", "Span", 1) && !initial(l).is_some_and(stack));
        if let Some(value) = node.right().filter(|r| spans.is_some() && stack(*r)) {
            ctx.report("CS9081", value, "The variable outlives this memory");
        }
        return;
    }
    let Some(value) = node.expr().or_else(|| node.first_named()).map(Node::unparen) else { return };
    let arguments = |ctx: &mut Ctx<'a, '_>, m: Option<MemberRef<'a>>, call: Node<'a>| {
        for (i, a) in call.args().enumerate().collect::<Vec<_>>() {
            let kept = m.and_then(|m| m.params.get(i)).is_some_and(|p| p.decl.is_some_and(|d| d.has_modifier("scoped")));
            if let Some(e) = a.expr().filter(|_| a.has_modifier("ref") && !kept) {
                escape(ctx, e);
            }
        }
    };
    if value.is(Kind::RefExpression) {
        match value.expr().or_else(|| value.first_named()).map(Node::unparen) {
            Some(e) if e.is(Kind::InvocationExpression) => arguments(ctx, ctx.model.call(e), e),
            Some(e) => escape(ctx, e),
            None => {}
        }
        return;
    }
    let ref_like = |t: Ty<'a>| t.def().is_some_and(|d| d.flags.has(Flags::REF_LIKE));
    if value.is(Kind::ObjectCreationExpression) && ref_like(ctx.model.ty(value)) {
        arguments(ctx, ctx.model.call(value), value);
        return;
    }
    let Some(l) = ctx.model.local(value) else { return };
    let scoped = l.is_parameter() && l.decl.has_modifier("scoped") && !by_reference(l) || l.kind == LocalKind::Local && initial(l).is_some_and(stack);
    if scoped && !l.ty.is_pointer() {
        ctx.report("CS9080", value, format!("What `{}` refers to ends with the method", l.name));
    }
}

fn ignored_backing_field<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    if accessors.len() != 2 || node.has_modifier("abstract") || node.has_modifier("extern") || node.has_modifier("partial") {
        return;
    }
    let body = |a: &Node<'a>| a.body().or_else(|| a.find(Kind::ArrowExpressionClause));
    let uses = |a: &Node<'a>| body(a).is_none_or(|b| b.walk().any(|n| ctx.model.local(n).is_some_and(|l| l.kind == LocalKind::BackingField)));
    if ctx.model.member_at(node).is_none_or(|m| m.container.is_interface()) {
        return;
    }
    let (first, second) = (uses(&accessors[0]), uses(&accessors[1]));
    if first != second {
        if let Some(name) = accessors[usize::from(first)].name() {
            ctx.report("CS9266", name, "The other accessor works with the backing field, this one ignores it");
        }
    }
}

/// `new T { P = { … } }` reads `P` first.
fn nullable_member_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let nested = node.parent_kind() == Kind::InitializerExpression && node.right().is_some_and(|r| r.is(Kind::InitializerExpression));
    let Some(member) = node.left().filter(|l| nested && ctx.model.nullable_at(*l).warnings) else { return };
    if ctx.model.member(member).is_some_and(|m| m.ty.ann == Ann::Nullable && m.ty.is_reference_type()) {
        ctx.report("CS8670", node.right().unwrap_or(member), format!("`{}` may still be `null` when its members are set", member.text()));
    }
}

fn static_in_signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.container.is_interface()) else { return };
    let is_static = |t: Ty<'a>| t.def().is_some_and(|d| d.is_static());
    let types: Vec<Node<'a>> = node.params().filter_map(Node::ty).filter(|t| is_static(ctx.model.ty(*t))).collect();
    for t in types {
        ctx.report("CS8897", t, "No value has a static type");
    }
    if let Some(name) = node.name().filter(|_| is_static(m.ty)) {
        ctx.report("CS8898", name, "No value has a static type");
    }
}

/// `ref int _f;`
pub fn is_reference_field<'a>(declarator: Node<'a>) -> bool {
    declarator.parent().and_then(Node::ty).is_some_and(|t| t.is(Kind::RefType))
}

fn unassigned_reference<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_field() && is_reference_field(node) && !m.is_externally_visible()) else { return };
    let assigned = explicit_uses(ctx, m).into_iter().any(|n| {
        let whole = cslint_lint::usage::access_expression(n);
        whole.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(whole) && p.right().is_some_and(|r| r.is(Kind::RefExpression)))
    });
    if let Some(name) = node.name().filter(|_| !assigned) {
        ctx.report("CS9265", name, format!("`{}` never refers to anything", m.name));
    }
}

fn inline_array_members<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| t.attribute("InlineArrayAttribute").is_some()) else { return };
    let Some(element) = t.members().all.iter().find(|m| m.is_field() && !m.is_static()) else { return };
    if element.ty.is_pointer() || matches!(element.ty.kind, TyKind::FnPointer(_)) {
        if let Some(name) = element.decl.and_then(Node::name) {
            ctx.report("CS9184", name, "Inline arrays need an element type that can be a type argument");
        }
    }
    let operators: Vec<Node<'a>> =
        node.descendants().filter(|n| n.is(Kind::ConversionOperatorDeclaration) && ctx.model.enclosing_type(*n) == Some(t)).collect();
    for target in operators.into_iter().filter_map(Node::ty) {
        let ty = ctx.model.ty(target);
        let span = ty.is(Special::Span) || ty.is(Special::ReadOnlySpan);
        if span && ty.args().first().is_some_and(|a| a.same(element.ty)) {
            ctx.report("CS9183", target, "Inline arrays convert to spans by themselves, which wins over this operator");
        }
    }
}

fn repeated_type_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let names = |n: Node<'a>| n.child(Field::TypeParameters).into_iter().flat_map(|l| l.find_all(Kind::TypeParameter)).collect::<Vec<_>>();
    let outer: Vec<&str> = node
        .ancestors()
        .filter(|a| a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement]))
        .flat_map(names)
        .filter_map(Node::name)
        .map(Node::text)
        .collect();
    for p in names(node) {
        if p.name().is_some_and(|n| outer.contains(&n.text())) {
            ctx.report("CS8387", p, format!("`{}` hides the type parameter of the method around it", p.text()));
        }
    }
}

fn underscore<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(tested) = node.child(Field::Pattern).or_else(|| node.ty()).filter(|t| t.text() == "_") else { return };
    let Some(owner) = ctx.model.enclosing_type(node) else { return };
    let constant = ctx.project.lookup(owner.self_ty(), "_").first().is_some_and(|f| f.member.is_const());
    let env = ctx.project.env(node, Some(owner));
    if node.is(Kind::CaseLabel) && constant {
        ctx.report("CS8512", tested, "This compares with the constant `_`");
    } else if !node.is(Kind::CaseLabel) && matches!(env.simple(node.file(), "_", 0), Some(cslint_lint::semantic::world::Named::Type(_))) {
        ctx.report("CS8513", tested, "This tests for the type `_`");
    }
}

fn replaced_resource<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(resource) = node.expr().and_then(|e| ctx.model.local(e.unparen())) else { return };
    let Some(body) = node.body() else { return };
    let writes: Vec<Node<'a>> =
        body.walk().filter(|n| n.is(Kind::AssignmentExpression)).filter_map(Node::left).filter(|l| ctx.model.local(l.unparen()) == Some(resource)).collect();
    for w in writes {
        ctx.report("CS0728", w, format!("The statement around it still releases the old `{}`", resource.name));
    }
}

fn conflicting_types<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut found: Vec<(Node<'a>, TypeRef<'a>)> = ctx
        .model
        .nodes()
        .filter_map(|(n, i)| if let Sym::Type(t) = i.sym { Some((n, t)) } else { None })
        .filter(|(n, t)| {
            n.is_any(&[Kind::Identifier, Kind::GenericName])
                && t.is_source()
                && t.container.is_none()
                && !t.decls.get().into_iter().flatten().any(|d| d.name() == Some(*n))
                && ctx.project.world.find(t.namespace, t.name, t.arity).is_some_and(|x| !x.is_source())
        })
        .collect();
    found.sort_by_key(|(n, _)| n.id());
    for (n, t) in found {
        ctx.report("CS0436", n, format!("A library also has `{}`; this uses the one declared here", t.full_name()));
    }
}

/// A primary constructor parameter that initializes a member and is stored on its own as well.
fn captured_twice<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::RecordDeclaration) {
        return;
    }
    for p in node.params() {
        let (Some(local), Some(name)) = (ctx.model.declared(p), p.name()) else { continue };
        // Members would refer to a field of the same name instead.
        if ctx.model.type_at(node).is_none_or(|t| !t.members().named(name.text()).is_empty()) {
            continue;
        }
        let uses: Vec<Node<'a>> =
            ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && *n != name).map(|(n, _)| n).collect();
        let initializes = |u: &Node<'a>| {
            let whole = u.outer_paren();
            whole.field() == Field::Value
                && whole.parent().is_some_and(|d| {
                    d.is(Kind::PropertyDeclaration) || d.is(Kind::VariableDeclarator) && d.parent().is_some_and(|v| v.parent_kind() == Kind::FieldDeclaration)
                })
        };
        let stored = uses.iter().any(|u| {
            let owner =
                u.ancestors().find(|a| *a == node || a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::AccessorDeclaration));
            owner.is_some_and(|o| o != node && !o.is(Kind::FieldDeclaration) && !o.child(Field::Value).is_some_and(|v| v.contains(*u)))
                && !u.ancestors().take_while(|a| *a != node).any(|a| a.is_any(&[Kind::BaseList, Kind::FieldDeclaration]))
        });
        for u in uses.iter().filter(|u| stored && initializes(u)) {
            ctx.report("CS9124", *u, format!("`{}` initializes this member and is also stored for later use", local.name));
        }
    }
}
