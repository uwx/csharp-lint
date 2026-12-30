//! Parameters, results and members that promise more than their users need.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::relations::Found;
use cslint_lint::semantic::symbol::{Access, MemberKind, Special, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::usage::{access_of, sequence_use};
use cslint_lint::{Check, Ctx, Safety, replace, usage};
use cslint_rules_base::linq::element_type;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "ParameterTypeCanBeEnumerable.Global",
            "ParameterTypeCanBeEnumerable.Local",
            "SuggestBaseTypeForParameter",
            "SuggestBaseTypeForParameterInConstructor",
        ],
        kinds: &[Kind::MethodDeclaration, Kind::ConstructorDeclaration],
        run: parameters,
    },
    Check {
        ids: &["ReturnTypeCanBeEnumerable.Global", "ReturnTypeCanBeEnumerable.Local"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration],
        run: results,
    },
    Check {
        ids: &["MemberCanBeInternal"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::DelegateDeclaration,
            Kind::RecordDeclaration,
        ],
        run: internal,
    },
    Check {
        ids: &["MemberCanBeFileLocal"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::DelegateDeclaration,
            Kind::RecordDeclaration,
        ],
        run: file_local,
    },
];

/// What one use of a parameter asks of its type.
enum Need<'a> {
    Nothing,
    Type(Ty<'a>),
    /// A member with this signature.
    Member(Found<'a>, bool),
}

fn need<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>, reference: Node<'a>) -> Option<Need<'a>> {
    let whole = reference.outer_paren();
    let parent = whole.parent()?;
    let member = match parent.kind() {
        Kind::MemberAccessExpression if parent.expr() == Some(whole) => Some((parent, parent.name()?)),
        Kind::ConditionalAccessExpression if parent.expr() == Some(whole) => {
            let binding = parent.descendants().find(|n| n.is_any(&[Kind::MemberBindingExpression, Kind::ElementBindingExpression]))?;
            Some((binding, binding.name()?))
        }
        _ => None,
    };
    if let Some((access, name)) = member {
        let m = ctx.model.member(name)?;
        if m.is_static() {
            // An extension method.
            let target = m.params.first()?.ty;
            let element = target.args().first().filter(|_| target.is_named("System.Collections.Generic", "IEnumerable", 1));
            return match element {
                Some(_) => ctx.project.all_interfaces(ty).into_iter().find(|i| i.def() == target.def()).map(Need::Type),
                None if m.type_params.is_empty() => Some(Need::Type(target)),
                None => None,
            };
        }
        let written = access_of(access) != usage::Access::Read;
        // As a value the method would capture another type.
        if m.is_method() && !access.parent().is_some_and(|p| p.is(Kind::InvocationExpression)) {
            return None;
        }
        let found = ctx.project.lookup(ty, m.name).into_iter().find(|f| f.member == m)?;
        return Some(Need::Member(found, written));
    }
    match parent.kind() {
        Kind::BinaryExpression if matches!(parent.op(), "==" | "!=") => {
            let null = [parent.left(), parent.right()].into_iter().flatten().any(|n| n.is(Kind::NullLiteral));
            null.then_some(Need::Nothing)
        }
        Kind::IsPatternExpression => {
            parent.child(cslint_lint::syntax::Field::Pattern).filter(|p| matches!(p.text(), "null" | "not null")).map(|_| Need::Nothing)
        }
        Kind::ElementAccessExpression if parent.expr() == Some(whole) => {
            let m = ctx.model.member(parent)?;
            let found = ctx.project.lookup(ty, m.name).into_iter().find(|f| f.member == m)?;
            Some(Need::Member(found, access_of(parent) != usage::Access::Read))
        }
        Kind::ThrowStatement => ctx.project.find_type("System", "Exception", 0).map(|d| Need::Type(d.self_ty())),
        Kind::UsingStatement => ctx.project.find_type("System", "IDisposable", 0).map(|d| Need::Type(d.self_ty())),
        Kind::ForeachStatement if ty.is_interface() => {
            ctx.project.all_interfaces(ty).into_iter().find(|i| i.is_named("System.Collections.Generic", "IEnumerable", 1)).map(Need::Type)
        }
        Kind::AssignmentExpression if parent.left() == Some(whole) => None,
        Kind::Argument if parent.modifiers().next().is_some() => None,
        Kind::Argument | Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::AssignmentExpression | Kind::VariableDeclarator => {
            let target = ctx.model.converted(whole);
            // `var` follows the parameter.
            let inferred = parent.is(Kind::VariableDeclarator) && ctx.model.declared(parent).is_some_and(|l| l.ty.same(ty));
            (target.is_known() && !inferred && !target.same(ty)).then_some(Need::Type(target))
        }
        _ => None,
    }
}

fn offers<'a>(ctx: &Ctx<'a, '_>, candidate: Ty<'a>, needed: &Need<'a>) -> bool {
    match needed {
        Need::Nothing => true,
        Need::Type(t) => candidate.same(*t) || ctx.project.implicit_reference(candidate, *t),
        Need::Member(wanted, written) => ctx.project.lookup(candidate, wanted.member.name).into_iter().any(|f| {
            let (a, b) = (f.member, wanted.member);
            a.kind == b.kind
                && a.access == Access::Public
                && a.is_static() == b.is_static()
                && a.params.len() == b.params.len()
                && a.type_params.len() == b.type_params.len()
                && a.params.iter().zip(b.params).all(|(x, y)| f.map(x.ty).same(wanted.map(y.ty)))
                && f.ty().same(wanted.ty())
                && (!written || !a.is_property() || a.setter.is_some())
        }),
    }
}

fn references<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> Vec<Node<'a>> {
    ctx.model
        .nodes()
        .filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && local.decl.name() != Some(*n) && *n != local.decl)
        .map(|(n, _)| n)
        .collect()
}

fn array_base<'a>(ctx: &Ctx<'a, '_>, element: Ty<'a>, uses: &[Node<'a>]) -> Option<Ty<'a>> {
    let mut indexed = false;
    for u in uses {
        let p = u.outer_paren().parent()?;
        match p.kind() {
            Kind::MemberAccessExpression if p.name().is_some_and(|n| n.text() == "Length") => {}
            Kind::ElementAccessExpression if access_of(p) == usage::Access::Read && p.args().count() == 1 => {
                indexed = p.args().next()?.expr().is_some_and(|e| ctx.model.ty(e).is(Special::Int32));
                if !indexed {
                    return None;
                }
            }
            _ => return None,
        }
    }
    // `Length` is only on arrays themselves, not on the collection interfaces.
    if !indexed {
        return ctx.project.find_type("System", "Array", 0).map(|d| Ty::named(ctx.project.world, d, &[]));
    }
    ctx.project.find_type("System.Collections.Generic", "IReadOnlyList", 1).map(|d| Ty::named(ctx.project.world, d, &[element]))
}

fn parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if ctx.project.is_contract(m) || !(node.has(Kind::Block) || node.has(Kind::ArrowExpressionClause)) {
        return;
    }
    let constructor = m.kind == MemberKind::Constructor;
    for p in node.params() {
        let (Some(at), Some(local)) = (p.ty(), ctx.model.declared(p)) else { continue };
        let ty = local.ty.strip_nullable();
        if p.modifiers().any(|m| m.text() != "this") || !ty.is_reference_type() || ty.is_string() || ty.is_object() || ty.is_dynamic() {
            continue;
        }
        if ty.def().is_some_and(|d| d.is_delegate()) || matches!(ty.kind, TyKind::Param(_)) {
            continue;
        }
        let uses = references(ctx, local);
        if uses.is_empty() {
            continue;
        }
        let runs = uses.iter().filter(|u| sequence_use(ctx.model, u.outer_paren())).count();
        let shown = |t: Ty<'a>| t.display().to_string();
        if let Some(element) = element_type(ty) {
            let captured = uses.iter().any(|u| u.ancestors().take_while(|a| *a != node).any(|a| a.kind().is_function_boundary()));
            if runs == uses.len() && runs == 1 && !captured {
                let id = if m.access == Access::Private { "ParameterTypeCanBeEnumerable.Local" } else { "ParameterTypeCanBeEnumerable.Global" };
                let message = format!("`{}` is only enumerated; `IEnumerable<{}>` would do", local.name, shown(element));
                // The generic name proves that the namespace is imported.
                let list = at.is(Kind::GenericName) && m.access == Access::Private;
                let inner = at.text().split_once('<').map_or("", |(_, rest)| rest);
                let edits = if list { vec![replace(at, format!("IEnumerable<{inner}"))] } else { vec![] };
                ctx.report_fix(id, at, message, Safety::Suggestion, edits);
                continue;
            }
            // Enumerating twice is only cheap for a collection.
            let needs: Vec<Need<'a>> = uses.iter().filter_map(|u| need(ctx, ty, *u)).collect();
            let null_tests = needs.iter().filter(|n| matches!(n, Need::Nothing)).count();
            if runs > 0 && runs + null_tests == uses.len() && needs.len() == uses.len() {
                let counted = ctx.project.all_interfaces(ty).into_iter().find(|i| i.is_named("System.Collections.Generic", "IReadOnlyCollection", 1));
                if let Some(c) = counted.filter(|_| constructor || m.access == Access::Private) {
                    base_type(ctx, constructor, at, local, c);
                }
                continue;
            }
        }
        if !constructor && m.access != Access::Private {
            continue;
        }
        if let TyKind::Array(element, 1) = ty.kind {
            if let Some(c) = array_base(ctx, element, &uses) {
                base_type(ctx, constructor, at, local, c);
            }
            continue;
        }
        let Some(needs) = uses.iter().map(|u| need(ctx, ty, *u)).collect::<Option<Vec<_>>>() else { continue };
        let meaningful = needs.iter().any(|n| match n {
            Need::Nothing => false,
            Need::Type(t) => !t.is_object(),
            Need::Member(f, _) => ctx.project.lookup(ctx.project.special(Special::Object), f.member.name).is_empty(),
        });
        if !meaningful {
            continue;
        }
        let candidates: Vec<Ty<'a>> = ctx
            .project
            .base_chain(ty)
            .skip(1)
            .chain(ctx.project.all_interfaces(ty))
            .filter(|c| !c.is_object() && c.def().is_some_and(|d| d.is_source() || d.access == Access::Public))
            .filter(|c| needs.iter().all(|n| offers(ctx, *c, n)))
            .collect();
        // The most general ones; `IReadOnlyList<T>` rather than `IList<T>`.
        let rank = |t: &Ty<'a>| match t.def() {
            Some(d) if d.arity == 0 => 0,
            Some(d) if d.name.starts_with("IReadOnly") => 1,
            _ => 2,
        };
        let best = candidates.iter().filter(|c| !candidates.iter().any(|o| !o.same(**c) && ctx.project.implicit_reference(**c, *o))).min_by_key(|c| rank(c));
        if let Some(best) = best.copied().filter(|b| !b.is_named("System.Collections.Generic", "IEnumerable", 1)) {
            base_type(ctx, constructor, at, local, best);
        }
    }
}

fn base_type<'a>(ctx: &mut Ctx<'a, '_>, constructor: bool, at: Node<'a>, local: LocalRef<'a>, ty: Ty<'a>) {
    let id = if constructor { "SuggestBaseTypeForParameterInConstructor" } else { "SuggestBaseTypeForParameter" };
    let mut spelled = cslint_rules_base::edits::spell_type(ctx, at, ty);
    if local.ty.ann == cslint_lint::semantic::ty::Ann::Nullable && ty.is_reference_type() && !spelled.ends_with('?') {
        spelled.push('?');
    }
    ctx.report_fix(id, at, format!("`{}` only needs to be a `{}`", local.name, ty.display()), Safety::Suggestion, vec![replace(at, spelled)]);
}

fn results<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(at)) = (ctx.model.member_at(node), node.ty()) else { return };
    let Some(element) = element_type(m.ty) else { return };
    if m.is_overridable() || ctx.project.is_contract(m) || ctx.usage.may_mean(m.name) || ctx.foreign.member(m).reads > 0 {
        return;
    }
    let u = ctx.usage.member(m);
    if u.sequences == 0 || u.sequences != u.reads || u.writes > 0 {
        return;
    }
    let id = if m.access == Access::Private { "ReturnTypeCanBeEnumerable.Local" } else { "ReturnTypeCanBeEnumerable.Global" };
    ctx.report(id, at, format!("Callers only enumerate `{}`; `IEnumerable<{}>` would do", m.name, element.display()));
}

fn internal<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(public) = node.modifiers().find(|m| m.text() == "public") else { return };
    let name;
    if let Some(m) = ctx.model.member_at(node).filter(|_| node.is_any(&[Kind::MethodDeclaration, Kind::ConstructorDeclaration])) {
        let u = ctx.usage.member(m);
        let elsewhere = ctx.foreign.member(m);
        // Constructors of derived classes call this one without naming it.
        let inherited = m.kind == MemberKind::Constructor && ctx.usage.ty(m.container).derived > 0;
        if !m.is_externally_visible()
            || inherited
            || u.outside == 0
            || elsewhere.reads + elsewhere.writes > 0
            || m.is_overridable()
            || ctx.project.is_contract(m)
        {
            return;
        }
        name = m.name.trim_start_matches('.').to_string();
    } else {
        let Some(t) = ctx.model.type_at(node) else { return };
        let used = ctx.usage.ty(t).mentions > 0 && ctx.foreign.ty(t).mentions == 0;
        if !t.is_externally_visible() || !used || ctx.usage.exposed(t) {
            return;
        }
        name = t.name.to_string();
    }
    // `foreach` insists on public methods, and structs on public constructors without parameters.
    let pattern = matches!(name.as_str(), "GetEnumerator" | "GetAsyncEnumerator" | "MoveNext" | "MoveNextAsync" | "Dispose" | "DisposeAsync");
    let fixed = pattern || node.is(Kind::ConstructorDeclaration) && node.params().next().is_none();
    ctx.report_fix(
        "MemberCanBeInternal",
        public,
        format!("Only this assembly uses `{name}`"),
        Safety::Suggestion,
        if fixed { vec![] } else { vec![replace(public, "internal")] },
    );
}

fn file_local<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| t.container.is_none()) else { return };
    let single = t.decls.get().is_some_and(|d| d.len() == 1);
    if !single || !ctx.project.info.lang_version.at_least(11) || node.has_modifier("file") || ctx.foreign.ty(t).mentions > 0 {
        return;
    }
    let mut here = 0;
    for (n, _) in ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Type(t) && n.is_any(&[Kind::Identifier, Kind::GenericName])) {
        if node.contains(n) {
            continue;
        }
        here += 1;
        if !stays_private(t, n) {
            return;
        }
    }
    // Uses in other files show up only in the total.
    let names_itself = t.members().all.iter().any(|m| m.access != Access::Private && m.ty.def() == Some(t) && m.is_method());
    if here == 0 || names_itself || ctx.usage.ty(t).mentions as usize != here {
        return;
    }
    let at = node.modifiers().find(|m| matches!(m.text(), "public" | "internal")).or_else(|| node.name());
    if let Some(at) = at {
        let word = node.children().find(|c| {
            c.is_any(&[Kind::KwClass, Kind::KwStruct, Kind::KwInterface, Kind::KwEnum, Kind::KwDelegate, Kind::KwRecord])
                || matches!(c.text(), "record" | "partial")
        });
        let edits = if at.is(Kind::Modifier) {
            vec![replace(at, "file")]
        } else {
            word.map(|w| node.modifiers().next().unwrap_or(w)).map(|w| replace(w, format!("file {}", w.text()))).into_iter().collect()
        };
        ctx.report_fix("MemberCanBeFileLocal", at, format!("Only this file uses `{}`", t.name), Safety::Suggestion, edits);
    }
}

/// The mention is inside a body or names an implemented interface, where a file-local type may appear.
fn stays_private<'a>(t: TypeRef<'a>, mention: Node<'a>) -> bool {
    for a in mention.ancestors() {
        if a.is_any(&[Kind::Block, Kind::ArrowExpressionClause]) {
            return true;
        }
        if a.is(Kind::BaseList) {
            return t.is_interface() && !a.parent().is_some_and(|p| p.is(Kind::InterfaceDeclaration));
        }
        if a.is(Kind::Attribute) || a.kind().is_member_declaration() || a.kind().is_type_declaration() {
            return false;
        }
    }
    false
}
