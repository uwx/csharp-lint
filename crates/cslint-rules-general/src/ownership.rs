//! Who disposes what, and how often a lazy sequence runs.
//!
//! The SDK follows values through the control flow graph. This works on the syntax tree and stays quiet
//! where a value may have gone somewhere else.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{MemberRef, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use rustc_hash::{FxHashMap, FxHashSet};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1851"], kinds: &[Kind::CompilationUnit], run: repeated_enumeration },
    Check { ids: &["CA2000"], kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::InvocationExpression], run: lost_object },
    Check { ids: &["CA2025"], kinds: &[Kind::Argument], run: used_after_dispose },
    Check { ids: &["CA2213"], kinds: &[Kind::ClassDeclaration, Kind::RecordDeclaration], run: undisposed_fields },
];

const CREATIONS: &[Kind] = &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];
const LOOPS: &[Kind] = &[Kind::ForStatement, Kind::ForeachStatement, Kind::WhileStatement, Kind::DoStatement];

fn function_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::AccessorDeclaration))
}

fn references<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> Vec<Node<'a>> {
    let mut all: Vec<Node<'a>> = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier)).map(|(n, _)| n).collect();
    all.retain(|n| local.decl.name() != Some(*n) && *n != local.decl);
    all.sort_by_key(|n| n.start());
    all
}

/// The expression around parentheses, casts and `!`, which pass the object on unchanged.
fn carrier<'a>(mut node: Node<'a>) -> Node<'a> {
    while let Some(p) = node.parent() {
        let passes = match p.kind() {
            Kind::ParenthesizedExpression | Kind::CastExpression => true,
            Kind::PostfixUnaryExpression => p.op() == "!",
            Kind::ConditionalExpression => p.child(Field::Condition) != Some(node),
            Kind::BinaryExpression => p.op() == "??",
            _ => false,
        };
        if !passes {
            break;
        }
        node = p;
    }
    node
}

/// The name of the member accessed on the expression, with the access.
fn accessed<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let p = node.parent()?;
    match p.kind() {
        Kind::MemberAccessExpression if p.expr() == Some(node) => Some((p, p.name()?)),
        Kind::ConditionalAccessExpression if p.expr() == Some(node) => {
            let binding = p.descendants().find(|n| n.is(Kind::MemberBindingExpression))?;
            Some((p, binding.name()?))
        }
        _ => None,
    }
}

fn disposes<'a>(name: Node<'a>) -> bool {
    matches!(name.text(), "Dispose" | "DisposeAsync" | "Close")
}

/// These hold nothing that needs releasing.
fn is_exempt<'a>(ty: Ty<'a>) -> bool {
    ty.strip_nullable().def().is_some_and(|d| {
        matches!(
            (d.namespace, d.name),
            ("System.IO", "MemoryStream" | "StringReader") | ("System.Threading.Tasks", "Task" | "ValueTask") | ("System.Diagnostics", "Process")
        )
    })
}

/// Whether the expression makes a new object the caller has to dispose.
fn makes_disposable<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let ty = ctx.model.ty(node);
    if ty.is_value_type() || !ctx.project.is_disposable(ty) || is_exempt(ty) {
        return false;
    }
    if node.is_any(CREATIONS) {
        return true;
    }
    let Some(m) = ctx.model.call(node).filter(|m| m.is_static()) else { return false };
    if m.container.is_named("System.IO", "File") || m.name.starts_with("Create") || m.name.starts_with("Open") {
        return true;
    }
    let Some(decl) = m.decl else { return false };
    if let Some(e) = decl.find(Kind::ArrowExpressionClause).and_then(Node::expr) {
        return e.unparen().is_any(CREATIONS);
    }
    let last = decl.body().and_then(|b| b.named().last()).filter(|l| l.is(Kind::ReturnStatement));
    last.and_then(Node::expr).is_some_and(|e| e.unparen().is_any(CREATIONS))
}

/// What becomes of an object where an expression mentions it.
#[derive(PartialEq, Clone, Copy)]
enum Fate {
    /// Used, and still the caller's.
    Kept,
    Disposed,
    /// Somebody else may dispose it now.
    Gone,
}

fn argument_fate<'a>(ctx: &Ctx<'a, '_>, argument: Node<'a>, depth: u8) -> Fate {
    let Some(call) = argument.parent().and_then(Node::parent) else { return Fate::Gone };
    if argument.has_modifier("ref") || argument.has_modifier("out") {
        return Fate::Gone;
    }
    let Some(m) = ctx.model.call(call) else { return Fate::Gone };
    let index = call.args().position(|a| a == argument).unwrap_or(0);
    let param = match argument.name() {
        Some(n) => m.params.iter().find(|p| p.name == n.text()),
        None => m.param_for(index),
    };
    let Some(param) = param else { return Fate::Gone };
    if let Some(decl) = m.decl {
        // Nobody expects an interface to dispose its arguments.
        if !(decl.has(Kind::Block) || decl.has(Kind::ArrowExpressionClause)) {
            return if m.container.is_interface() || decl.has_modifier("abstract") { Fate::Kept } else { Fate::Gone };
        }
        // A method that only reads the parameter leaves it with the caller.
        let Some(local) = param.decl.filter(|_| depth < 3 && decl.is(Kind::MethodDeclaration)).and_then(|d| ctx.model.declared(d)) else { return Fate::Gone };
        let owner = function_of(local.decl);
        let reads = references(ctx, local).into_iter().all(|u| function_of(u) == owner && fate(ctx, u, depth + 1) == Fate::Kept);
        return if reads { Fate::Kept } else { Fate::Gone };
    }
    if m.container.is_source() || m.container.is_delegate() {
        return Fate::Gone;
    }
    if call.is_any(CREATIONS) {
        // Readers and writers close what they wrap.
        let wraps = ctx.project.base_chain(ctx.model.ty(call)).any(|b| {
            b.def().is_some_and(|d| d.namespace == "System.IO" && matches!(d.name, "Stream" | "TextReader" | "TextWriter" | "BinaryReader" | "BinaryWriter"))
        });
        return if wraps || !ctx.project.is_disposable(ctx.model.ty(call)) { Fate::Gone } else { Fate::Kept };
    }
    let stores = ["Add", "Enqueue", "Push", "Insert", "Set", "Try", "Register", "Exchange", "Append", "Write"].iter().any(|p| m.name.starts_with(p));
    let prints = m.container.is_named("System", "Console");
    // The result may wrap the argument.
    if stores && !prints || ctx.project.is_disposable(m.ty) && !is_exempt(m.ty) { Fate::Gone } else { Fate::Kept }
}

fn fate<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, depth: u8) -> Fate {
    let whole = carrier(node);
    if let Some((access, name)) = accessed(whole) {
        if disposes(name) {
            return Fate::Disposed;
        }
        // Fluent calls may return the object itself.
        let outer = access.parent().filter(|p| p.is(Kind::InvocationExpression)).unwrap_or(access);
        let same = ctx.model.ty(outer).strip_nullable().bare(ctx.project.world) == ctx.model.ty(whole).strip_nullable().bare(ctx.project.world);
        // Methods as values and extension methods may keep it.
        let method = ctx.model.member(name).filter(|m| m.is_method());
        let value = method.is_some() && !name.ancestors().take(3).any(|a| a.is(Kind::InvocationExpression));
        return if same || value || method.is_some_and(|m| m.is_static()) { Fate::Gone } else { Fate::Kept };
    }
    let Some(p) = whole.parent() else { return Fate::Gone };
    match p.kind() {
        Kind::ExpressionStatement | Kind::IsPatternExpression | Kind::LockStatement | Kind::Interpolation => Fate::Kept,
        Kind::BinaryExpression if matches!(p.op(), "==" | "!=" | "is") => Fate::Kept,
        Kind::UsingStatement => Fate::Disposed,
        Kind::Argument => argument_fate(ctx, p, depth),
        _ => Fate::Gone,
    }
}

fn lost_object<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !makes_disposable(ctx, node) {
        return;
    }
    let whole = carrier(node);
    let Some(p) = whole.parent() else { return };
    let text = "Nothing disposes this object";
    let local = match p.kind() {
        Kind::VariableDeclarator => ctx.model.declared(p),
        Kind::AssignmentExpression if p.op() == "=" && p.right() == Some(whole) && p.parent_kind() == Kind::ExpressionStatement => {
            let Some(left) = p.left() else { return };
            if left.text() == "_" && ctx.model.sym(left).local().is_none() && ctx.model.member(left).is_none() {
                ctx.report("CA2000", node, text);
                return;
            }
            // `Stream s = null; if (…) s = new …;`
            let Some(local) = ctx.model.local(left).filter(|l| l.kind == LocalKind::Local) else { return };
            let empty = local.decl.child(Field::Value).is_none_or(|v| v.unparen().is(Kind::NullLiteral));
            let owner = function_of(local.decl);
            let others = references(ctx, local).into_iter().filter(|u| *u != left);
            if empty && function_of(node) == owner && others.into_iter().all(|u| function_of(u) == owner && fate(ctx, u, 0) == Fate::Kept) {
                ctx.report("CA2000", node, text);
            }
            return;
        }
        _ => {
            if fate(ctx, node, 0) == Fate::Kept {
                ctx.report("CA2000", node, text);
            }
            return;
        }
    };
    let Some(local) = local.filter(|l| l.kind == LocalKind::Local) else { return };
    let Some(statement) = local.decl.ancestor(Kind::LocalDeclarationStatement).filter(|s| !s.has(Kind::KwUsing)) else { return };
    let owner = function_of(local.decl);
    let uses = references(ctx, local);
    if uses.iter().any(|u| function_of(*u) != owner) {
        return;
    }
    let mut disposals = Vec::new();
    for u in uses {
        match fate(ctx, u, 0) {
            Fate::Kept => {}
            Fate::Disposed => disposals.push(u),
            Fate::Gone => return,
        }
    }
    let Some(block) = statement.parent().filter(|b| b.is(Kind::Block)) else { return };
    if disposals.is_empty() {
        // Nothing after an exception runs anyway.
        if !block.named().last().is_some_and(|s| s.is(Kind::ThrowStatement)) {
            ctx.report("CA2000", node, text);
        }
    } else if let [disposal] = disposals[..]
        && may_skip(statement, block, disposal, local.name)
    {
        ctx.report("CA2000", node, "Some paths leave without disposing this object; use `using`");
    }
}

/// Whether control can leave the block without reaching the only disposal.
fn may_skip<'a>(declared: Node<'a>, block: Node<'a>, disposal: Node<'a>, name: &str) -> bool {
    let mut inner = disposal;
    for a in disposal.ancestors().take_while(|a| *a != block) {
        match a.kind() {
            Kind::IfStatement if a.child(Field::Condition).is_some_and(|c| c.contains(disposal)) => {}
            Kind::IfStatement => return !a.child(Field::Condition).is_some_and(|c| c.walk().any(|n| n.text() == name)),
            Kind::TryStatement => {
                let guarded = a.body().is_some_and(|b| b == inner);
                if guarded {
                    let mut catches = a.find_all(Kind::CatchClause).peekable();
                    return catches.peek().is_some() && catches.any(|c| !c.descendants().any(|n| n.is_any(&[Kind::ThrowStatement, Kind::ReturnStatement])));
                }
                return false;
            }
            Kind::SwitchStatement | Kind::CatchClause => return false,
            k if LOOPS.contains(&k) => return false,
            _ => {}
        }
        inner = a;
    }
    // An early exit between the two.
    block.named().skip_while(|s| *s != declared).skip(1).take_while(|s| !s.contains(disposal)).any(|s| exits(s, disposal))
}

fn exits<'a>(node: Node<'a>, past: Node<'a>) -> bool {
    !node.is(Kind::ThrowStatement) && leaves(node, past) || node.named().any(|c| !c.kind().is_function_boundary() && exits(c, past))
}

fn used_after_dispose<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().map(Node::unparen) else { return };
    let Some(local) = ctx.model.local(e).filter(|l| l.kind == LocalKind::Using) else { return };
    if function_of(local.decl) != function_of(node) {
        return;
    }
    let Some(call) = node.parent().and_then(Node::parent).filter(|c| c.is(Kind::InvocationExpression)) else { return };
    let is_task = |t: Ty<'a>| t.def().is_some_and(|d| d.namespace == "System.Threading.Tasks" && matches!(d.name, "Task" | "ValueTask"));
    if !is_task(ctx.model.ty(call)) {
        return;
    }
    let mut at = call;
    while let Some(p) = at.parent() {
        match p.kind() {
            Kind::AwaitExpression => return,
            Kind::MemberAccessExpression if p.name().is_some_and(|n| matches!(n.text(), "Wait" | "Result" | "GetAwaiter")) => return,
            Kind::MemberAccessExpression | Kind::InvocationExpression | Kind::ParenthesizedExpression => at = p,
            // Combined with other tasks, or handed on.
            Kind::Argument => return,
            _ => break,
        }
    }
    ctx.report("CA2025", e, format!("`{}` may be disposed before the task that uses it ends", local.name));
}

/// Methods of the type that run when it is disposed.
fn cleanup<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> Vec<Node<'a>> {
    let own: FxHashMap<MemberRef<'a>, Node<'a>> = t.members().all.iter().filter_map(|m| m.decl.map(|d| (m, d))).map(|(m, d)| (&**m, d)).collect();
    let mut seen: FxHashSet<MemberRef<'a>> = own.keys().copied().filter(|m| m.name.contains("Dispose") || m.name == "Close").collect();
    let mut queue: Vec<MemberRef<'a>> = seen.iter().copied().collect();
    let mut found = Vec::new();
    while let Some(m) = queue.pop() {
        let Some(decl) = own.get(&m) else { continue };
        found.push(*decl);
        for called in decl.find_all(Kind::InvocationExpression).chain(decl.descendants().filter(|n| n.is(Kind::InvocationExpression))) {
            if let Some(c) = ctx.model.call(called)
                && own.contains_key(&c)
                && seen.insert(c)
            {
                queue.push(c);
            }
        }
    }
    found
}

fn undisposed_fields<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| !t.is_static()) else { return };
    let implements = |name| ctx.project.implements(t.self_ty(), "System", name, 0).is_some();
    // Parts in other files cannot be seen from here.
    if !(implements("IDisposable") || implements("IAsyncDisposable")) || t.decls.get().is_none_or(|d| d.len() != 1) {
        return;
    }
    let fields: Vec<MemberRef<'a>> = t
        .members()
        .all
        .iter()
        .map(|m| &**m)
        .filter(|m| m.is_field() && !m.is_static() && !m.ty.is_value_type() && ctx.project.is_disposable(m.ty) && !is_exempt(m.ty))
        .collect();
    if fields.is_empty() {
        return;
    }
    let made = |ctx: &Ctx<'a, '_>, v: Node<'a>| {
        let v = v.unparen();
        v.is_any(CREATIONS) || makes_disposable(ctx, v)
    };
    let cleanup = cleanup(ctx, t);
    for f in fields {
        let Some(name) = f.decl.and_then(Node::name) else { continue };
        let owned = f.decl.and_then(|d| d.child(Field::Value)).is_some_and(|v| made(ctx, v))
            || node
                .descendants()
                .any(|n| n.is(Kind::AssignmentExpression) && n.right().is_some_and(|v| made(ctx, v)) && n.left().and_then(|l| ctx.model.member(l)) == Some(f));
        if !owned {
            continue;
        }
        let released = cleanup.iter().flat_map(|d| d.descendants()).any(|n| {
            if !n.is(Kind::Identifier) || ctx.model.member(n) != Some(f) {
                return false;
            }
            let whole = match n.parent() {
                Some(p) if p.is(Kind::MemberAccessExpression) && p.name() == Some(n) => p,
                _ => n,
            };
            let whole = carrier(whole);
            match accessed(whole) {
                Some((_, name)) => disposes(name),
                // Copied to a variable, or disposed by `using`.
                None => whole.parent().is_some_and(|p| {
                    p.is_any(&[Kind::UsingStatement, Kind::VariableDeclarator, Kind::IsPatternExpression])
                        || p.is(Kind::AssignmentExpression) && p.right() == Some(whole)
                        || p.is(Kind::Argument) && ctx.model.call(p.parent().and_then(Node::parent).unwrap_or(p)).is_some_and(|m| m.container.is_source())
                }),
            }
        });
        if !released {
            ctx.report("CA2213", name, format!("`Dispose` never disposes `{}`", f.name));
        }
    }
}

/// One run of a sequence.
#[derive(Clone, Copy)]
struct Run<'a> {
    /// Where the variable is mentioned.
    at: Node<'a>,
    /// What makes it run.
    site: Node<'a>,
}

fn is_lazy_type<'a>(ty: Ty<'a>) -> bool {
    let ty = ty.strip_nullable();
    ty.is_named("System.Collections", "IEnumerable", 0)
        || ty.is_named("System.Collections.Generic", "IEnumerable", 1)
        || ty.is_named("System.Linq", "IOrderedEnumerable", 1)
}

enum Use<'a> {
    /// Runs here.
    Runs(Node<'a>),
    /// Becomes the value of another variable, unchanged or as part of a query.
    Becomes(LocalRef<'a>, bool),
    Other,
}

fn follow<'a>(ctx: &Ctx<'a, '_>, reference: Node<'a>) -> Use<'a> {
    let mut node = reference;
    let mut query = false;
    loop {
        let Some(p) = node.parent() else { return Use::Other };
        match p.kind() {
            Kind::ParenthesizedExpression => node = p,
            Kind::ForeachStatement if p.expr() == Some(node) => return Use::Runs(p),
            Kind::FromClause if p.expr() == Some(node) => {
                let Some(q) = p.ancestor(Kind::QueryExpression) else { return Use::Other };
                query = true;
                node = q;
            }
            Kind::VariableDeclarator => return ctx.model.declared(p).map_or(Use::Other, |l| Use::Becomes(l, query)),
            Kind::MemberAccessExpression | Kind::Argument => {
                let call = if p.is(Kind::Argument) { p.parent().and_then(Node::parent) } else { p.parent() };
                let Some(call) = call else { return Use::Other };
                let Some(m) = ctx.model.call(call) else { return Use::Other };
                if call.is_any(CREATIONS) && p.is(Kind::Argument) && m.container.namespace == "System.Collections.Generic" {
                    return Use::Runs(call);
                }
                let runs_argument = m.container.is_named("System.Linq", "Enumerable")
                    || m.container.namespace == "System.Collections.Immutable" && m.name.starts_with("ToImmutable");
                if !call.is(Kind::InvocationExpression) || !runs_argument || m.name == "TryGetNonEnumeratedCount" {
                    return Use::Other;
                }
                if !is_lazy_type(ctx.model.ty(call)) {
                    return Use::Runs(call);
                }
                query = true;
                node = call;
            }
            _ => return Use::Other,
        }
    }
}

fn runs<'a>(ctx: &Ctx<'a, '_>, uses: &FxHashMap<LocalRef<'a>, Vec<Node<'a>>>, local: LocalRef<'a>, depth: usize) -> Vec<Run<'a>> {
    let mut found = Vec::new();
    let owner = function_of(local.decl);
    for &u in uses.get(&local).into_iter().flatten() {
        if function_of(u) != owner {
            continue;
        }
        match follow(ctx, u) {
            Use::Runs(site) => found.push(Run { at: u, site }),
            Use::Becomes(other, query) if depth < 8 && other != local && is_lazy_type(other.ty) => {
                found.extend(runs(ctx, uses, other, depth + 1).into_iter().map(|r| if query { Run { at: u, site: r.site } } else { r }));
            }
            _ => {}
        }
    }
    found
}

/// The statement leaves the part of the function around `outside`.
fn leaves<'a>(jump: Node<'a>, outside: Node<'a>) -> bool {
    match jump.kind() {
        Kind::ReturnStatement | Kind::ThrowStatement => true,
        Kind::BreakStatement | Kind::ContinueStatement => {
            let is_target = |a: &Node<'a>| LOOPS.contains(&a.kind()) || jump.is(Kind::BreakStatement) && a.is(Kind::SwitchStatement);
            jump.ancestors().find(is_target).is_some_and(|t| t.contains(outside))
        }
        _ => false,
    }
}

/// Whether one pass through the function can reach both.
fn both<'a>(a: Node<'a>, b: Node<'a>) -> bool {
    let (a, b) = if a.start() <= b.start() { (a, b) } else { (b, a) };
    let Some(common) = a.ancestors().find(|x| x.contains(b)) else { return false };
    let below = |n: Node<'a>| std::iter::once(n).chain(n.ancestors()).take_while(|x| *x != common).last();
    let exclusive = match common.kind() {
        Kind::IfStatement | Kind::ConditionalExpression => {
            let condition = common.child(Field::Condition);
            below(a) != condition && below(b) != condition && below(a) != below(b)
        }
        Kind::SwitchStatement | Kind::SwitchExpression => below(a).is_some_and(|x| x.is_any(&[Kind::SwitchSection, Kind::SwitchExpressionArm])),
        _ => false,
    };
    // `if (…) { a; return; } b;`
    let jumps = a.ancestors().take_while(|x| *x != common).any(|x| {
        let conditional = x.parent().is_some_and(|p| p.is(Kind::IfStatement) && p.child(Field::Condition) != Some(x)) || x.is(Kind::SwitchSection);
        let last = if x.is_any(&[Kind::Block, Kind::SwitchSection]) { x.named().last() } else { Some(x) };
        conditional && last.is_some_and(|l| leaves(l, common))
    });
    !exclusive && !jumps
}

/// Whether a loop inside the variable's scope repeats the call.
fn repeats<'a>(site: Node<'a>, scope: Node<'a>) -> bool {
    if site.is(Kind::ForeachStatement) {
        return false;
    }
    let mut inner = site;
    for a in site.ancestors().take_while(|a| *a != scope) {
        if a.is(Kind::Block) && a.named().last().is_some_and(|l| leaves(l, a) && !l.contains(site)) {
            return false;
        }
        let repeated = match a.kind() {
            Kind::WhileStatement | Kind::DoStatement => true,
            Kind::ForeachStatement => a.expr() != Some(inner),
            Kind::ForStatement => a.body() == Some(inner) || a.child(Field::Condition) == Some(inner),
            _ => false,
        };
        if repeated {
            return true;
        }
        inner = a;
    }
    false
}

fn repeated_enumeration<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut uses: FxHashMap<LocalRef<'a>, Vec<Node<'a>>> = FxHashMap::default();
    for (n, i) in ctx.model.nodes() {
        if let Sym::Local(l) = i.sym
            && n.is(Kind::Identifier)
            && is_lazy_type(l.ty)
            && l.decl.name() != Some(n)
        {
            uses.entry(l).or_default().push(n);
        }
    }
    // A variable with several values would need them told apart.
    uses.retain(|_, at| {
        at.sort_by_key(|n| n.start());
        !at.iter().any(|n| {
            n.parent().is_some_and(|p| {
                p.is(Kind::AssignmentExpression) && p.left() == Some(*n) || p.is(Kind::Argument) && (p.has_modifier("ref") || p.has_modifier("out"))
            })
        })
    });
    let mut reported: Vec<Node<'a>> = Vec::new();
    for &local in uses.keys() {
        let lazy = local.is_parameter()
            || local.decl.child(Field::Value).map(Node::unparen).is_some_and(|v| {
                v.is(Kind::QueryExpression)
                    || v.is(Kind::InvocationExpression) && is_lazy_type(ctx.model.ty(v))
                    || ctx.model.local(v).is_some_and(|l| is_lazy_type(l.ty))
            });
        let Some(owner) = function_of(local.decl).filter(|_| lazy) else { continue };
        let scope = if local.is_parameter() { owner } else { local.decl.ancestor(Kind::Block).unwrap_or(owner) };
        let runs = runs(ctx, &uses, local, 0);
        for (i, r) in runs.iter().enumerate() {
            if repeats(r.site, scope) || runs.iter().enumerate().any(|(j, o)| i != j && both(r.site, o.site)) {
                reported.push(r.at);
            }
        }
    }
    reported.sort_by_key(|n| n.start());
    reported.dedup();
    for at in reported {
        ctx.report("CA1851", at, format!("`{}` runs more than once; keep its results in a list", at.text()));
    }
}
