//! Extension methods in scope at a place.
use cslint_lint::Ctx;
use cslint_lint::semantic::symbol::{Access, Flags, MemberRef, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::semantic::world::{Project, UsingTarget};
use cslint_lint::syntax::Node;

fn add_type<'a>(project: &Project<'a>, t: TypeRef<'a>, name: &str, out: &mut Vec<MemberRef<'a>>) {
    if !project.sees(t) {
        return;
    }
    for m in t.members().named(name) {
        if m.is_extension() && m.access != Access::Private && !out.iter().any(|x| std::ptr::eq(*x, *m)) {
            out.push(*m);
        }
    }
}

/// Extension methods named `name` that are in scope for `node`.
pub fn candidates<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: &str) -> Vec<MemberRef<'a>> {
    let project = ctx.project;
    let scopes = project.scopes_of(ctx.file);
    let mut out: Vec<MemberRef<'a>> = Vec::new();
    let mut index = Some(project.scope_at(node));
    while let Some(i) = index {
        let Some(scope) = scopes.get(i) else { break };
        let mut ns = scope.name;
        loop {
            for t in project.namespace(ns).into_iter().flat_map(|n| &n.extensions) {
                add_type(project, t, name, &mut out);
            }
            if ns.is_empty() || scope.parent.is_some_and(|p| scopes[p].name == ns) {
                break;
            }
            ns = ns.rsplit_once('.').map_or("", |(o, _)| o);
        }
        let globals = if i == 0 { project.global_usings.get() } else { None };
        for u in scope.usings.get().into_iter().flatten().chain(globals.into_iter().flatten()).filter(|u| u.alias.is_none()) {
            match u.target {
                UsingTarget::Namespace(ns) => {
                    for t in project.namespace(ns).into_iter().flat_map(|n| &n.extensions) {
                        add_type(project, t, name, &mut out);
                    }
                }
                UsingTarget::Type(t) => {
                    if let Some(d) = t.def() {
                        add_type(project, d, name, &mut out);
                    }
                }
                UsingTarget::Unresolved => {}
            }
        }
        index = scope.parent;
    }
    out
}

/// Whether `value.F()` could call an extension of another class than `m`, which a nearer namespace would even prefer.
pub fn contested<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, receiver: Ty<'a>, m: MemberRef<'a>) -> bool {
    candidates(ctx, node, m.name).into_iter().any(|o| {
        o.container != m.container
            && !o.flags.has(Flags::RECEIVER_STATIC)
            && o.params.first().is_some_and(|p| {
                p.ty.is_type_param()
                    || p.ty.def().is_some_and(|d| ctx.project.as_instance_of(receiver, d).is_some())
                    || ctx.project.implicit(receiver, None, p.ty).is_some()
            })
    })
}
