//! Rules about what a type or method promises its callers.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Flags, MemberKind, MemberRef, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, insert, replace};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1062"], kinds: &[Kind::MethodDeclaration, Kind::ConstructorDeclaration, Kind::OperatorDeclaration], run: unchecked_arguments },
    Check { ids: &["CA1305", "CA1307", "CA1308", "CA1309", "CA1310"], kinds: &[Kind::InvocationExpression], run: culture },
    Check { ids: &["CA1032", "CA1813", "CA1815", "CA1852"], kinds: TYPES, run: types },
    Check { ids: &["CA1725"], kinds: &[Kind::MethodDeclaration], run: parameter_names },
    Check { ids: &["CA1816"], kinds: &[Kind::MethodDeclaration], run: suppress_finalize },
    Check { ids: &["CA1816"], kinds: &[Kind::InvocationExpression], run: stray_suppress_finalize },
];

/// Whether `local` is dereferenced in `scope` before any null check.
fn dereferenced_without_check<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>, scope: Node<'a>) -> bool {
    let mut uses: Vec<Node<'a>> =
        ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(local) && scope.contains(*n)).map(|(n, _)| n).collect();
    uses.sort_by_key(|n| n.start());
    for u in uses {
        let Some(parent) = u.parent() else { return false };
        let dereferenced = match parent.kind() {
            Kind::MemberAccessExpression if parent.expr() == Some(u) => {
                !parent.parent().and_then(|p| p.parent()).and_then(|c| ctx.model.call(c)).is_some_and(|c| c.is_extension())
            }
            Kind::ElementAccessExpression => parent.expr() == Some(u),
            Kind::ForeachStatement => parent.expr() == Some(u),
            Kind::InvocationExpression => parent.expr() == Some(u),
            _ => false,
        };
        if dereferenced && !u.ancestors().take_while(|a| *a != scope).any(|a| a.kind().is_function_boundary()) {
            return true;
        }
        let parent = if parent.is(Kind::CastExpression) { parent.outer_paren().parent().unwrap_or(parent) } else { parent };
        let checked = match parent.kind() {
            Kind::BinaryExpression => matches!(parent.op(), "==" | "!=" | "??"),
            Kind::IsPatternExpression | Kind::ConditionalAccessExpression => true,
            Kind::AssignmentExpression => u.field() == Field::Left,
            Kind::Argument => parent
                .parent()
                .and_then(Node::parent)
                .and_then(|c| ctx.model.call(c))
                .is_some_and(|c| c.name.starts_with("ThrowIfNull") || matches!(c.name, "IsNullOrEmpty" | "IsNullOrWhiteSpace" | "ReferenceEquals")),
            _ => false,
        };
        if checked {
            return false;
        }
    }
    false
}

/// Parameters dereferenced before anything has looked at whether they are null.
fn unchecked_arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_externally_visible()) else { return };
    let Some(body) = node.body() else { return };
    let candidates: Vec<LocalRef<'a>> =
        m.params.iter().filter(|p| p.ty.is_reference_type() && !p.flags.has(Flags::OUT)).filter_map(|p| ctx.model.declared(p.decl?)).collect();
    for local in candidates {
        let mut uses: Vec<Node<'a>> =
            ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(local) && node.contains(*n)).map(|(n, _)| n).collect();
        uses.sort_by_key(|n| n.start());
        for u in uses {
            let Some(parent) = u.parent() else { break };
            let dereferenced = match parent.kind() {
                // Extension methods accept null receivers.
                Kind::MemberAccessExpression if parent.expr() == Some(u) => !ctx.model.member(parent).is_some_and(|m| m.is_extension()),
                Kind::ElementAccessExpression => parent.expr() == Some(u),
                Kind::ForeachStatement => parent.expr() == Some(u),
                Kind::InvocationExpression => parent.expr() == Some(u),
                _ => false,
            };
            // Code in lambdas runs later, if at all.
            let deferred = u.ancestors().take_while(|a| *a != body).any(|a| a.kind().is_function_boundary());
            if dereferenced && !deferred {
                ctx.report("CA1062", u, format!("`{}` may be null here; check it first", local.name));
                break;
            }
            // Passing the argument to a helper of this type that dereferences it is a dereference here too.
            if parent.is(Kind::Argument) {
                let call = parent.parent().and_then(Node::parent).and_then(|c| ctx.model.call(c));
                let index =
                    parent.parent().and_then(|l| l.parent()).filter(|c| c.is(Kind::InvocationExpression)).and_then(|c| c.args().position(|a| a == parent));
                if let (Some(c), Some(index)) = (call, index) {
                    if c.container == m.container
                        && c.access == cslint_lint::semantic::symbol::Access::Private
                        && c.is_source()
                        && c.params
                            .get(index)
                            .and_then(|p| p.decl)
                            .and_then(|d| ctx.model.declared(d))
                            .is_some_and(|param| c.decl.is_some_and(|d| dereferenced_without_check(ctx, param, d)))
                    {
                        ctx.report("CA1062", u, format!("`{}` may be null here; check it first", local.name));
                        break;
                    }
                }
            }
            // Null tests, `?.`, `??`, and handing it to a validating helper all count as a check.
            // `(object)x == null` tests `x`.
            let parent = if parent.is(Kind::CastExpression) { parent.outer_paren().parent().unwrap_or(parent) } else { parent };
            let checked = match parent.kind() {
                Kind::BinaryExpression => matches!(parent.op(), "==" | "!=" | "??"),
                Kind::IsPatternExpression | Kind::ConditionalAccessExpression => true,
                Kind::AssignmentExpression => u.field() == Field::Left,
                Kind::Argument => parent
                    .parent()
                    .and_then(Node::parent)
                    .and_then(|c| ctx.model.call(c))
                    .is_some_and(|c| c.name.starts_with("ThrowIfNull") || matches!(c.name, "IsNullOrEmpty" | "IsNullOrWhiteSpace" | "ReferenceEquals")),
                _ => false,
            };
            if checked {
                break;
            }
        }
    }
}

fn culture<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.expr().is_some_and(|e| e.is(Kind::MemberAccessExpression) && e.name().is_some_and(|n| n.text() == "ToLowerInvariant")) {
        ctx.report("CA1308", node, "Some characters do not survive a round trip through lowercase; normalize to uppercase");
        return;
    }
    let Some(m) = ctx.model.call(node) else {
        let callee = node.expr().filter(|e| e.is(Kind::MemberAccessExpression));
        if callee.and_then(Node::name).is_some_and(|n| n.text() == "ToLowerInvariant")
            && callee.and_then(Node::expr).is_some_and(|r| r.walk().any(|n| ctx.model.ty(n).is_string()))
        {
            ctx.report("CA1308", node, "Some characters do not survive a round trip through lowercase; normalize to uppercase");
        }
        return;
    };
    let owner = m.container.self_ty();
    let named = |t: Ty<'a>, ns: &str, n: &str| t.is_named(ns, n, 0);
    let has = |m: MemberRef<'a>, ns: &str, n: &str| m.params.iter().any(|p| named(p.ty, ns, n));
    let string = m.container.special == Special::String;
    let sliced_string =
        node.expr().and_then(Node::expr).filter(|r| r.is(Kind::ElementAccessExpression) && r.expr().is_some_and(|e| ctx.model.ty(e).is_string()));
    if m.name == "ToLowerInvariant" && (string || sliced_string.is_some()) {
        ctx.report("CA1308", node, "Some characters do not survive a round trip through lowercase; normalize to uppercase");
        return;
    }
    // `a.CompareTo(b)` on strings orders by culture and takes no comparison.
    if m.container.special == Special::String && m.name == "CompareTo" && m.params.first().is_some_and(|p| p.ty.is_string()) {
        ctx.report("CA1310", node, "`CompareTo` depends on the user's culture; use `string.Compare` with a `StringComparison`");
    }
    let siblings = ctx.project.lookup(owner, m.name);
    let overload = |ns: &str, n: &str| {
        siblings.iter().any(|f| {
            f.member.is_static() == m.is_static()
                && f.member.params.len() == m.params.len() + 1
                && has(f.member, ns, n)
                && f.member.params.iter().filter(|p| !named(p.ty, ns, n)).zip(m.params).all(|(a, b)| a.ty.same(b.ty))
        })
    };
    if string && !has(m, "System", "StringComparison") && overload("System", "StringComparison") {
        // These compare with the current culture unless told otherwise; the rest are ordinal already.
        let cultural =
            matches!(m.name, "StartsWith" | "EndsWith" | "Compare" | "IndexOf" | "LastIndexOf") && m.params.first().is_some_and(|p| p.ty.is_string());
        if cultural {
            ctx.report("CA1310", node, format!("`{}` depends on the user's culture; pass a `StringComparison`", m.name));
            if m.name == "Compare" {
                ctx.report("CA1309", node, "Compare text by ordinal value");
            }
        } else {
            ctx.report("CA1307", node, format!("Pass a `StringComparison` to `{}` to make the intent clear", m.name));
        }
        return;
    }
    if !has(m, "System", "IFormatProvider") && overload("System", "IFormatProvider") {
        // Formatting these never involves a culture.
        let neutral = owner.is_named("System", "Guid", 0)
            || m.name == "ToString" && (owner.is_bool() || owner.is(Special::Char) || owner.is(Special::Enum) || string || owner.is_enum())
            || m.name == "TryParse";
        if !neutral {
            ctx.report("CA1305", node, format!("The result of `{}` depends on the user's culture; pass an `IFormatProvider`", m.name));
        }
    }
}

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let me = t.self_ty();
    let visible = t.is_externally_visible();
    if ctx.project.is_exception(me) && !t.is_abstract() {
        let has = |types: &[Special]| {
            t.members().named(".ctor").iter().any(|c| c.params.len() == types.len() && c.params.iter().zip(types).all(|(p, s)| p.ty.is(*s)))
        };
        if !(has(&[]) && has(&[Special::String]) && has(&[Special::String, Special::Exception])) {
            let base = t.base().is_some_and(|b| b.is_named("System", "Exception", 0) || b.is_named("System", "ApplicationException", 0));
            let written = |types: &[Special]| {
                let same = |c: &&MemberRef<'a>| c.params.len() == types.len() && c.params.iter().zip(types).all(|(p, s)| p.ty.is(*s));
                t.members().named(".ctor").iter().any(|c| same(&c) && c.decl.is_some_and(|d| d.is(Kind::ConstructorDeclaration)))
            };
            let exception = cslint_rules_base::edits::type_name(ctx, node, "System", "Exception");
            let optional = if ctx.project.nullable_at(ctx.file, name.start()).annotations { "?" } else { "" };
            let n = name.text();
            let mut members = Vec::new();
            if !written(&[]) {
                members.push(format!("public {n}() {{ }}"));
            }
            if !written(&[Special::String]) {
                members.push(format!("public {n}(string{optional} message) : base(message) {{ }}"));
            }
            if !written(&[Special::String, Special::Exception]) {
                members.push(format!("public {n}(string{optional} message, {exception}{optional} innerException) : base(message, innerException) {{ }}"));
            }
            let plain = base && !t.is_record() && node.child(Field::Parameters).is_none();
            let edits = if plain { cslint_rules_base::edits::new_members(ctx, node, &members) } else { vec![] };
            ctx.report_fix("CA1032", name, format!("Give `{}` the usual exception constructors", t.name), Safety::Safe, edits);
        }
    }
    let sealable = t.is_class() && !t.is_static() && !t.is_abstract() && !t.is_sealed();
    let keyword = [Kind::KwClass, Kind::KwRecord].into_iter().find_map(|k| node.find(k)).unwrap_or(name);
    let partial = node.modifiers().find(|m| m.text() == "partial");
    let at = partial.unwrap_or(keyword).start();
    if sealable && ctx.project.base_chain(me).skip(1).any(|b| b.is(Special::Attribute)) {
        ctx.report_fix("CA1813", name, "Attribute lookup is faster when the attribute is sealed", Safety::Suggestion, vec![insert(at, "sealed ")]);
    }
    let subclassed = ctx.usage.ty(t).derived > 0 || ctx.foreign.ty(t).derived > 0;
    let overridable = t.members().all.iter().any(|m| m.flags.has(Flags::VIRTUAL) && !m.flags.has(Flags::SYNTHESIZED));
    if !visible && sealable && !subclassed && !overridable && t.assembly.friends.get().is_none_or(Vec::is_empty) {
        let needed = ctx.usage.ty(t).needs_unsealed || ctx.foreign.ty(t).needs_unsealed;
        let edits = if needed { vec![] } else { vec![insert(at, "sealed ")] };
        ctx.report_fix("CA1852", name, format!("Nothing derives from `{}`; seal it", t.name), Safety::Safe, edits);
    }
    if visible && t.is_struct() && !t.is_record() && !t.flags.has(Flags::REF_LIKE) {
        let has_state = t.members().all.iter().any(|m| !m.flags.has(Flags::SYNTHESIZED));
        let equals = t.members().named("Equals").iter().any(|m| m.is_override());
        let operator = !t.members().named("op_Equality").is_empty();
        let enumerator = ctx.project.implements(me, "System.Collections", "IEnumerator", 0).is_some();
        if (has_state || equals) && !enumerator {
            for (present, what) in [(equals, "override `Equals`"), (operator, "define `==` and `!=`")] {
                if !present {
                    let edits = if equals && !operator { cslint_rules_base::edits::equality_operators(ctx, node, name) } else { vec![] };
                    ctx.report_fix("CA1815", name, format!("Comparing `{}` values uses reflection; {what}", t.name), Safety::Safe, edits);
                }
            }
        }
    }
}

fn parameter_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_externally_visible()) else { return };
    let mut bases: Vec<MemberRef<'a>> = ctx.project.overridden(m).map(|f| f.member).into_iter().collect();
    if bases.is_empty() {
        bases = ctx.project.implemented(m).into_iter().map(|f| f.member).collect();
    }
    // An implementation knows more about a `T` than the interface, so its name may differ.
    // Any matching contract will do when several are implemented.
    let Some(base) = bases.first().filter(|_| !bases.iter().any(|b| b.params.iter().zip(m.params).all(|(x, y)| x.name == y.name || x.ty.is_type_param())))
    else {
        return;
    };
    for (own, wanted) in m.params.iter().zip(base.params).filter(|(a, b)| a.name != b.name && !b.name.is_empty() && !b.ty.is_type_param()) {
        let Some(name) = own.decl.and_then(Node::name) else { continue };
        let taken = ctx.model.locals().any(|l| l.name == wanted.name && l.function() == Some(node));
        let mut edits = vec![replace(name, wanted.name)];
        if let Some(local) = own.decl.and_then(|d| ctx.model.declared(d)) {
            edits.extend(ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Local(local)).map(|(n, _)| replace(n, wanted.name)));
        }
        ctx.report_fix(
            "CA1725",
            name,
            format!("The base declaration calls this `{}`", wanted.name),
            Safety::Suggestion,
            if taken || cslint_rules_style::solution::used_elsewhere(ctx, m) { vec![] } else { edits },
        );
    }
}

fn stray_suppress_finalize<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.call(node).is_some_and(|c| c.is("System", "GC", "SuppressFinalize")) {
        return;
    }
    let method = node.ancestors().find(|a| a.kind().is_member_declaration()).and_then(Node::name);
    if method.is_none_or(|n| !matches!(n.text(), "Dispose" | "DisposeAsync" | "DisposeAsyncCore" | "Close")) {
        ctx.report("CA1816", node, "`GC.SuppressFinalize` belongs in `Dispose`");
    }
}

fn suppress_finalize<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let dispose = m.name == "Dispose" && m.params.is_empty() && m.ty.is_void() && m.kind == MemberKind::Method;
    if !dispose || !(m.container.is_class() || m.container.is_interface()) || !ctx.project.is_disposable(m.container.self_ty()) || m.is_abstract() {
        return;
    }
    let implements = m.explicit_interface.is_some_and(|i| i.is_named("System", "IDisposable", 0))
        || ctx.project.implemented(m).iter().any(|f| f.owner.is(Special::IDisposable));
    // A sealed type without a finalizer never gets one.
    let finalizer = m.container.members().all.iter().any(|x| x.kind == MemberKind::Destructor);
    // Types only this assembly can derive from are left alone.
    let relevant = finalizer || !m.container.is_sealed() && m.container.is_externally_visible();
    let called = node.descendants().any(|n| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(|c| c.is("System", "GC", "SuppressFinalize")));
    if implements && relevant && !called {
        ctx.report("CA1816", name, "Call `GC.SuppressFinalize(this)` so derived finalizers do not run again");
    }
}
