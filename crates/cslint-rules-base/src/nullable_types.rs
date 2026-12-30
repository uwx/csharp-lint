//! Nullable annotations inside types: conversions, constraints and signatures that disagree.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::{Constraints, Flags, MemberKind, TypeRef};
use cslint_lint::semantic::ty::{Ann, Ty, TyKind};
use cslint_lint::semantic::world::Project;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS8619", "CS8620"], kinds: &[Kind::CompilationUnit], run: conversions },
    Check { ids: &["CS8621", "CS8622"], kinds: &[Kind::CompilationUnit], run: delegates },
    Check { ids: &["CS8631", "CS8634", "CS8714"], kinds: &[Kind::TypeArgumentList], run: constraints },
    Check {
        ids: &["CS8645"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration],
        run: repeated_interface,
    },
    Check { ids: &["CS8611", "CS8667", "CS8819", "CS8826"], kinds: &[Kind::MethodDeclaration], run: partial_methods },
];

/// The value may hold `null` where the target excludes it.
pub fn loses<'a>(from: Ty<'a>, to: Ty<'a>) -> bool {
    from.ann == Ann::Nullable && to.ann == Ann::NotNull && from.is_reference_type() && to.is_reference_type()
}

/// Whether annotations inside the types rule the conversion out, whatever the outermost ones say.
pub fn disagree<'a>(project: &Project<'a>, from: Ty<'a>, to: Ty<'a>) -> bool {
    match (from.kind, to.kind) {
        (TyKind::Array(a, i), TyKind::Array(b, j)) => i == j && (loses(a, b) || disagree(project, a, b)),
        (TyKind::Tuple(a, _), TyKind::Tuple(b, _)) => a.len() == b.len() && a.iter().zip(b).any(|(x, y)| loses(*x, *y) || disagree(project, *x, *y)),
        (TyKind::Named(..), TyKind::Named(target, wanted)) if !wanted.is_empty() => {
            let Some(TyKind::Named(_, given)) = project.as_instance_of(from, target).map(|t| t.kind) else { return false };
            let parameters = target.all_type_params();
            given.len() == wanted.len()
                && given.iter().zip(wanted).enumerate().any(|(i, (x, y))| {
                    let variance = parameters.get(i).map(|p| p.variance);
                    let (out, contra) = (variance.is_some_and(|v| v.has(Flags::OUT)), variance.is_some_and(|v| v.has(Flags::IN)));
                    let covariant = loses(*x, *y) || disagree(project, *x, *y);
                    let contravariant = loses(*y, *x) || disagree(project, *y, *x);
                    !contra && covariant || !out && contravariant
                })
        }
        _ => false,
    }
}

/// The declared type of the expression is also what the compiler works with.
fn has_declared_type<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let node = node.unparen();
    match node.kind() {
        Kind::Identifier | Kind::MemberAccessExpression => match ctx.model.sym(node) {
            Sym::Local(l) => {
                let inferred = l.decl.parent().and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
                matches!(l.kind, LocalKind::Parameter | LocalKind::Local) && !inferred
            }
            Sym::Member(m) => m.is_field() || m.is_property(),
            _ => false,
        },
        Kind::ObjectCreationExpression => true,
        Kind::ArrayCreationExpression => node.ty().is_some(),
        Kind::InvocationExpression => ctx.model.call(node).is_some_and(|m| m.type_params.is_empty() && m.container.arity == 0),
        _ => false,
    }
}

fn conversions<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let mut found: Vec<(&str, Node<'a>, String)> = Vec::new();
    let mut check = |ctx: &Ctx<'a, '_>, id: &'static str, value: Node<'a>, to: Ty<'a>, at: Node<'a>| {
        if !ctx.model.nullable_at(value).warnings || !has_declared_type(ctx, value) || to.has_error() {
            return;
        }
        let from = ctx.model.ty(value);
        if from.is_known() && !from.has_error() && disagree(ctx.project, from, to) {
            found.push((id, at, format!("`{}` does not fit `{}`: they disagree about `null`", from.display(), to.display())));
        }
    };
    for n in root.walk() {
        match n.kind() {
            Kind::VariableDeclarator => {
                let declared = n.parent().and_then(Node::ty).filter(|t| !t.is(Kind::ImplicitType));
                if let (Some(value), Some(ty)) = (n.child(Field::Value), declared) {
                    check(ctx, "CS8619", value, ctx.model.ty(ty), value);
                }
            }
            Kind::PropertyDeclaration => {
                if let (Some(value), Some(ty)) = (n.child(Field::Value), n.ty()) {
                    check(ctx, "CS8619", value, ctx.model.ty(ty), value);
                }
            }
            Kind::AssignmentExpression if n.op() == "=" => {
                if let (Some(left), Some(right)) = (n.left().filter(|l| has_declared_type(ctx, *l)), n.right()) {
                    check(ctx, "CS8619", right, ctx.model.ty(left), right);
                }
            }
            Kind::CastExpression => {
                if let (Some(value), Some(ty)) = (n.expr(), n.ty()) {
                    check(ctx, "CS8619", value, ctx.model.ty(ty), n);
                }
            }
            Kind::ReturnStatement | Kind::ArrowExpressionClause => {
                let value = n.expr().or_else(|| n.first_named());
                if let (Some(value), Some(to)) = (value, result_type(ctx, n)) {
                    check(ctx, "CS8619", value, to, value);
                }
            }
            Kind::Argument if n.modifiers().next().is_none() => {
                let Some(call) = n.parent().and_then(Node::parent) else { continue };
                let (Some(value), Some(m)) = (n.expr(), ctx.model.call(call)) else { continue };
                // Inferred type arguments follow the argument.
                if !m.type_params.is_empty() || m.is_extension() || m.container.arity > 0 {
                    continue;
                }
                let index = call.args().position(|a| a == n).unwrap_or(0);
                let parameter = match n.name() {
                    Some(name) => m.params.iter().find(|p| p.name == name.text()),
                    None => m.params.get(index).filter(|p| !p.is_params()),
                };
                if let Some(p) = parameter {
                    check(ctx, "CS8620", value, p.ty, value);
                }
            }
            _ => {}
        }
    }
    for (id, at, message) in found {
        ctx.report(id, at, message);
    }
}

/// What the function around a `return` declares, without a task.
fn result_type<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<Ty<'a>> {
    let owner = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::AccessorDeclaration))?;
    if owner.kind().is_lambda() {
        return None;
    }
    let owner = if owner.is(Kind::AccessorDeclaration) { owner.parent().and_then(Node::parent)? } else { owner };
    let ty = ctx.model.ty(owner.ty()?);
    if owner.has_modifier("async") { ty.args().first().copied() } else { Some(ty) }
}

fn delegates<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    for n in root.walk() {
        if n.kind().is_lambda() {
            explicit_lambda(ctx, n);
            continue;
        }
        if !n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) || !ctx.model.nullable_at(n).warnings {
            continue;
        }
        if n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n) || p.is(Kind::InvocationExpression) && p.expr() == Some(n)) {
            continue;
        }
        let Some(m) = ctx.model.member(n).filter(|m| m.kind == MemberKind::Method && m.type_params.is_empty()) else { continue };
        let Some((expected, parameters)) = delegate_signature(ctx.model.converted(n)) else { continue };
        if m.is_extension() || parameters.len() != m.params.len() {
            continue;
        }
        if loses(m.ty, expected) || disagree(ctx.project, m.ty, expected) {
            ctx.report("CS8621", n, format!("`{}` may return `null` where the delegate does not", m.name));
        }
        if m.params.iter().zip(&parameters).any(|(own, given)| loses(*given, own.ty) || disagree(ctx.project, *given, own.ty)) {
            ctx.report("CS8622", n, format!("The delegate may pass `null` where `{}` does not accept it", m.name));
        }
    }
}

/// Result and parameter types of a delegate, with its type arguments filled in.
fn delegate_signature<'a>(ty: Ty<'a>) -> Option<(Ty<'a>, Vec<Ty<'a>>)> {
    let TyKind::Named(d, args) = ty.kind else { return None };
    let invoke = d.invoke()?;
    let map = |t: Ty<'a>| cslint_lint::semantic::relations::substitute(d.assembly.world, t, d, args);
    Some((map(invoke.ty), invoke.params.iter().map(|p| map(p.ty)).collect()))
}

fn explicit_lambda<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.nullable_at(node).warnings {
        return;
    }
    let Some((_, expected)) = delegate_signature(ctx.model.converted(node)) else { return };
    let own: Vec<Node<'a>> = node.params().collect();
    let differs = own.len() == expected.len()
        && own.iter().zip(expected).any(|(p, e)| {
            let ty = p.ty().map_or_else(|| Ty::error(ctx.project.world), |t| ctx.model.ty(t));
            ty.is_known() && (loses(ty, e) || loses(e, ty) || disagree(ctx.project, ty, e) || disagree(ctx.project, e, ty))
        });
    if differs {
        ctx.report("CS8622", node, "The parameters and the delegate disagree about `null`");
    }
}

/// The rule a nullable type argument breaks.
fn broken<'a>(c: &Constraints, argument: Ty<'a>) -> Option<(&'static str, &'static str)> {
    let reference = argument.ann == Ann::Nullable && argument.is_reference_type();
    if c.not_null && (reference || argument.nullable_underlying().is_some()) {
        return Some(("CS8714", "notnull"));
    }
    if !reference {
        return None;
    }
    if c.class && !c.class_nullable {
        return Some(("CS8634", "class"));
    }
    c.types.iter().any(|t| t.ann == Ann::NotNull && t.is_reference_type()).then_some(("CS8631", "type"))
}

fn constraints<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(generic) = node.parent().filter(|p| p.is(Kind::GenericName) && ctx.model.nullable_at(*p).warnings) else { return };
    let arguments: Vec<Node<'a>> = node.named().collect();
    let whole =
        generic.parent().filter(|p| p.is_any(&[Kind::MemberAccessExpression, Kind::QualifiedName]) && p.last_named() == Some(generic)).unwrap_or(generic);
    let method = whole.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(whole)).and_then(|c| ctx.model.call(c));
    let method = method.filter(|m| m.type_params.len() == arguments.len());
    let parameters = match method {
        Some(m) => m.type_params.to_vec(),
        None => match ctx.model.ty(whole).def().or_else(|| ctx.model.ty(generic).def()) {
            Some(d) if d.arity == arguments.len() => d.all_type_params().into_iter().rev().take(d.arity).rev().collect(),
            _ => return,
        },
    };
    // Base types are checked with the declaration they belong to.
    let list = node.ancestors().take_while(|a| !a.kind().is_type_declaration()).find(|a| a.is(Kind::BaseList));
    let declaration = list.and_then(Node::parent).and_then(Node::name);
    for (p, a) in parameters.iter().zip(arguments) {
        let ty = ctx.model.ty(a);
        if let Some((id, constraint)) = broken(p.constraints(), ty) {
            let at = declaration.unwrap_or(if method.is_some() { whole } else { a });
            ctx.report(id, at, format!("`{}` allows `null`, the {constraint} constraint on `{}` does not", ty.display(), p.name));
        }
    }
}

fn repeated_interface<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || !ctx.model.nullable_at(name).warnings {
        return;
    }
    let listed: Vec<Ty<'a>> = node.find(Kind::BaseList).into_iter().flat_map(|l| l.named()).map(|n| ctx.model.ty(n)).filter(|t| t.is_interface()).collect();
    let differs = |a: Ty<'a>, b: Ty<'a>| disagree(ctx.project, a, b) || disagree(ctx.project, b, a);
    let repeated = listed.iter().enumerate().find(|(i, a)| listed[..*i].iter().any(|b| a.same(*b) && (differs(**a, *b) || annotations_differ(**a, *b))));
    if let Some((_, i)) = repeated {
        ctx.report("CS8645", name, format!("`{}` is listed twice with different annotations", i.display()));
    }
}

/// Unlike a conversion, a comparison ignores variance.
pub fn annotations_differ<'a>(a: Ty<'a>, b: Ty<'a>) -> bool {
    a.args().iter().zip(b.args()).any(|(x, y)| loses(*x, *y) || loses(*y, *x) || annotations_differ(*x, *y))
}

fn partial_methods<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let implements = node.body().is_some() || node.has(Kind::ArrowExpressionClause);
    if !implements || !node.has_modifier("partial") {
        return;
    }
    let (Some(name), Some(owner)) = (node.name(), ctx.model.enclosing_type(node)) else { return };
    let Some(other) = declaration_of(ctx, node, owner) else { return };
    let types = |n: Node<'a>| n.params().filter_map(Node::ty).map(|t| ctx.model.ty(t)).collect::<Vec<_>>();
    let names = |n: Node<'a>| n.params().filter_map(Node::name).map(Node::text).collect::<Vec<_>>();
    let text = |n: Node<'a>| n.params().filter_map(Node::ty).map(|t| t.leaves().map(Node::text).collect::<String>()).collect::<Vec<_>>();
    let same_file = std::ptr::eq(other.file(), node.file());
    let differ =
        if same_file { types(node).iter().zip(types(other)).any(|(a, b)| a.ann != b.ann || annotations_differ(*a, b)) } else { text(node) != text(other) };
    // The result must fit what was declared, and the parameters must take what callers may pass.
    let narrower = |from: Ty<'a>, to: Ty<'a>| loses(from, to) || annotations_differ(from, to);
    let result = |n: Node<'a>| n.ty().map(|t| ctx.model.ty(t));
    let wrong_result = same_file && result(node).zip(result(other)).is_some_and(|(own, declared)| narrower(own, declared));
    let wrong_parameter =
        same_file && types(other).into_iter().zip(types(node)).zip(node.params()).any(|((declared, own), p)| !p.has_modifier("out") && narrower(declared, own));
    if wrong_result {
        ctx.report("CS8819", name, "The result may be `null` where the declaration says otherwise");
    } else if wrong_parameter {
        ctx.report("CS8611", name, "A parameter does not take the `null` that the declaration allows");
    } else if names(node) != names(other) || differ {
        ctx.report("CS8826", name, format!("The two declarations of `{}` differ", name.text()));
    }
    let clauses = |n: Node<'a>| n.find_all(Kind::TypeParameterConstraintsClause).map(|c| c.leaves().map(Node::text).collect::<String>()).collect::<Vec<_>>();
    let (own, declared) = (clauses(node), clauses(other));
    if own != declared && own.iter().zip(&declared).all(|(a, b)| a.replace('?', "") == b.replace('?', "")) {
        ctx.report("CS8667", name, format!("The constraints on the two declarations of `{}` disagree about `null`", name.text()));
    }
}

/// The part of a partial method without a body.
fn declaration_of<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, owner: TypeRef<'a>) -> Option<Node<'a>> {
    let shape = |n: Node<'a>| (n.name().map(Node::text), n.params().count(), n.child(Field::TypeParameters).map(|t| t.named().count()));
    let plain = |n: Node<'a>| n.params().filter_map(Node::ty).map(|t| t.leaves().map(Node::text).filter(|t| *t != "?").collect::<String>()).collect::<Vec<_>>();
    let parts = owner.decls.get()?.iter().filter(|d| ctx.project.files.iter().any(|f| std::ptr::eq(*f, d.file())));
    parts
        .flat_map(|d| d.descendants())
        .filter(|n| n.is(Kind::MethodDeclaration) && *n != node && n.has_modifier("partial"))
        .find(|n| shape(*n) == shape(node) && plain(*n) == plain(node))
}
