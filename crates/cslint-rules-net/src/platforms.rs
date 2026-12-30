//! `CA1416` and `CA1422`: calls that only work on some operating systems.
//!
//! A call is judged by the platforms its target names and by those the code around it can run on. The latter come
//! from the attributes of the enclosing members and from the conditions that hold at the call.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Attr, Const, MemberKind, MemberRef, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access, access_expression, access_of};
use cslint_lint::{Check, Ctx};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1416", "CA1422"], kinds: &[Kind::Identifier, Kind::GenericName], run: named },
    Check { ids: &["CA1416", "CA1422"], kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression], run: created },
];

/// The platforms analyzed when nothing narrows them; the SDK's `SupportedPlatform` items.
const TARGETS: &[&str] = &["linux", "macos", "windows"];

type Version = [u32; 4];

#[derive(Clone, Debug, PartialEq)]
struct Platform {
    name: String,
    version: Version,
}

impl Platform {
    /// `windows10.0.19041`
    fn parse(text: &str) -> Platform {
        let at = text.find(|c: char| c.is_ascii_digit()).unwrap_or(text.len());
        let mut name = text[..at].to_ascii_lowercase();
        if name == "osx" {
            name = "macos".into();
        }
        let mut version = Version::default();
        for (slot, part) in version.iter_mut().zip(text[at..].split('.')) {
            *slot = part.parse().unwrap_or(0);
        }
        Platform { name, version }
    }
}

#[derive(Default)]
struct Limits {
    supported: Vec<Platform>,
    unsupported: Vec<Platform>,
    obsolete: Vec<Platform>,
    /// Nothing below the assembly says anything.
    from_assembly: bool,
}

impl Limits {
    fn is_empty(&self) -> bool {
        self.supported.is_empty() && self.unsupported.is_empty() && self.obsolete.is_empty()
    }

    fn read<'a>(attributes: &[Attr<'a>]) -> Limits {
        let mut out = Limits::default();
        for a in attributes {
            let Some(d) = a.ty.def().filter(|d| d.namespace == "System.Runtime.Versioning") else { continue };
            let list = match d.name {
                "SupportedOSPlatformAttribute" => &mut out.supported,
                "UnsupportedOSPlatformAttribute" => &mut out.unsupported,
                "ObsoletedOSPlatformAttribute" => &mut out.obsolete,
                _ => continue,
            };
            list.extend(a.const_arg(0).and_then(Const::as_str).map(Platform::parse));
        }
        // Support that starts after a platform was ruled out is an exception and does not make a list of the only
        // platforms. Mac Catalyst counts as iOS.
        let ruled_out = |p: &Platform| {
            let family = if p.name == "maccatalyst" { "ios" } else { p.name.as_str() };
            out.unsupported.iter().any(|u| (u.name == p.name || u.name == family) && u.version <= p.version)
        };
        out.supported = std::mem::take(&mut out.supported).into_iter().filter(|p| !ruled_out(p)).collect();
        out
    }

    /// Limits written closer to the code replace those for the same platform further out.
    fn within(mut self, outer: Limits) -> Limits {
        if outer.is_empty() {
            return self;
        }
        if self.is_empty() {
            return outer;
        }
        // Inside a type the platform cannot get older again; a type may differ from its assembly.
        if !outer.from_assembly {
            for p in &mut self.supported {
                let same = outer.supported.iter().filter(|o| o.name == p.name).map(|o| o.version);
                p.version = same.fold(p.version, Version::max);
            }
        }
        let own: Vec<String> = self.supported.iter().chain(&self.unsupported).map(|p| p.name.clone()).collect();
        let other = |p: &Platform| !own.contains(&p.name);
        // A shorter list of platforms stays short.
        if self.supported.is_empty() {
            self.supported.extend(outer.supported.into_iter().filter(other));
        }
        self.unsupported.extend(outer.unsupported.into_iter().filter(other));
        self.obsolete.extend(outer.obsolete);
        self
    }
}

fn of_type<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> Limits {
    let own = Limits::read(t.attributes());
    match t.container {
        Some(c) => own.within(of_type(ctx, c)),
        None => own.within(of_assembly(ctx, t)),
    }
}

fn of_assembly<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> Limits {
    let mut limits = Limits::read(t.assembly.attributes());
    if std::ptr::eq(t.assembly, ctx.project.assembly) {
        limits.supported.extend(target_platform(ctx));
    }
    limits.from_assembly = true;
    limits
}

/// `net10.0-windows10.0.19041` promises that platform for the whole project.
fn target_platform<'a>(ctx: &Ctx<'a, '_>) -> Option<Platform> {
    let (_, platform) = ctx.project.info.target_framework.split_once('-')?;
    let mut platform = Platform::parse(platform);
    if platform.name == "windows" && platform.version == Version::default() {
        platform.version = [7, 0, 0, 0];
    }
    Some(platform)
}

fn of_member<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> Limits {
    Limits::read(m.attributes()).within(of_type(ctx, m.container))
}

/// Limits on the accessors that the access uses.
fn of_accessors<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>, access: Access) -> Limits {
    let (reads, writes) = match access {
        Access::Read => (true, false),
        Access::Write => (false, true),
        _ => (true, true),
    };
    let mut out = Limits::default();
    for a in [m.getter.as_ref().filter(|_| reads), m.setter.as_ref().filter(|_| writes)].into_iter().flatten() {
        let found = match (a.method, a.decl) {
            (Some(method), _) => Limits::read(method.attributes()),
            (None, Some(d)) if d.has(Kind::AttributeList) => {
                Limits::read(&cslint_lint::semantic::declare::attributes(&ctx.project.env(d, Some(m.container)), d, None))
            }
            _ => continue,
        };
        out.supported.extend(found.supported);
        out.unsupported.extend(found.unsupported);
        out.obsolete.extend(found.obsolete);
    }
    out
}

fn named<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member(node).filter(|m| m.kind != MemberKind::Constructor && m.decl.is_none_or(|d| !d.is(Kind::LocalFunctionStatement))) else {
        return;
    };
    if m.decl.is_some_and(|d| d.name() == Some(node)) {
        return;
    }
    let expression = access_expression(node);
    let mut limits = of_member(ctx, m);
    if m.is_property() || m.kind == MemberKind::Indexer {
        limits = of_accessors(ctx, m, access_of(expression)).within(limits);
    }
    if limits.is_empty() || expression.ancestors().any(|a| a.is_any(&[Kind::AttributeList, Kind::UsingDirective]) || is_nameof(a)) {
        return;
    }
    let whole = expression.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(expression)).unwrap_or(expression);
    check(ctx, whole, &limits, m.name);
}

fn is_nameof<'a>(n: Node<'a>) -> bool {
    n.is(Kind::InvocationExpression) && n.expr().is_some_and(|e| e.text() == "nameof")
}

fn created<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let mut limits = match (ctx.model.call(node), ty.def()) {
        (Some(m), _) => of_member(ctx, m),
        (None, Some(d)) => of_type(ctx, d),
        _ => return,
    };
    if limits.is_empty() {
        limits = type_arguments(ctx, ty);
    }
    if !limits.is_empty() {
        check(ctx, node, &limits, ty.def().map_or("", |d| d.name));
    }
}

fn type_arguments<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> Limits {
    let limited = |a: &Ty<'a>| a.def().map(|d| of_type(ctx, d)).filter(|l| !l.is_empty());
    ty.args().iter().find_map(limited).unwrap_or_default()
}

/// Where the code can run.
enum Reach {
    /// Everywhere but there.
    All(Vec<Platform>),
    Only(Vec<Platform>),
}

fn check<'a>(ctx: &mut Ctx<'a, '_>, at: Node<'a>, limits: &Limits, name: &str) {
    let Some(reach) = reach(ctx, at, limits) else { return };
    let covered = |p: &Platform| limits.supported.iter().any(|s| s.name == p.name && p.version >= s.version);
    let outside = !limits.supported.is_empty()
        && match &reach {
            Reach::All(_) => true,
            Reach::Only(on) => !on.iter().all(covered),
        };
    let reached = |p: &Platform| match &reach {
        Reach::All(but) => TARGETS.contains(&p.name.as_str()) && !but.iter().any(|b| b.name == p.name && b.version <= p.version),
        Reach::Only(on) => on.iter().any(|o| o.name == p.name),
    };
    if outside {
        let list: Vec<String> = limits.supported.iter().map(show).collect();
        ctx.report("CA1416", at, format!("`{name}` only works on {}", list.join(" and ")));
    } else if let Some(p) = limits.unsupported.iter().find(|p| TARGETS.contains(&p.name.as_str()) && reached(p)) {
        ctx.report("CA1416", at, format!("`{name}` does not work on {}", show(p)));
    }
    if let Some(p) = limits.obsolete.iter().find(|p| reached(p)) {
        ctx.report("CA1422", at, format!("`{name}` is obsolete on {}", show(p)));
    }
}

fn show(p: &Platform) -> String {
    let used = p.version.iter().rposition(|v| *v != 0).map_or(0, |i| i.max(1) + 1);
    let version: Vec<String> = p.version[..used].iter().map(u32::to_string).collect();
    format!("{} {}", p.name, version.join(".")).trim_end().to_string()
}

/// A platform the code is (`true`) or is not (`false`) running on.
type Fact = (Platform, bool);
/// Facts of which at least one holds.
type Clause = Vec<Fact>;

/// `None` when the code cannot run at all, or nothing is left to check.
fn reach<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, target: &Limits) -> Option<Reach> {
    let mut caller =
        ctx.model.enclosing_member(at).map(|m| of_member(ctx, m)).or_else(|| ctx.model.enclosing_type(at).map(|t| of_type(ctx, t))).unwrap_or_default();
    for inner in at.ancestors().filter(|a| a.is_any(&[Kind::AccessorDeclaration, Kind::LocalFunctionStatement]) && a.has(Kind::AttributeList)) {
        let env = ctx.project.env(inner, ctx.model.enclosing_type(at));
        caller = Limits::read(&cslint_lint::semantic::declare::attributes(&env, inner, None)).within(caller);
    }
    // A limit on the whole library is met by naming the platform, whatever the version.
    if target.from_assembly && caller.supported.iter().any(|c| target.supported.iter().any(|t| t.name == c.name)) {
        return None;
    }
    let clauses = holding(ctx, at, &mut Vec::new());
    let mut on: Option<Vec<Platform>> = None;
    for clause in clauses.iter().filter(|c| c.iter().all(|f| f.1)) {
        let named: Vec<Platform> = clause.iter().map(|f| f.0.clone()).collect();
        on = Some(match on {
            None => named,
            Some(before) => {
                let newer = |p: Platform| before.iter().find(|b| b.name == p.name).map(|b| Platform { version: p.version.max(b.version), name: p.name });
                named.into_iter().filter_map(newer).collect()
            }
        });
    }
    if !caller.supported.is_empty() {
        on = Some(match on {
            None => caller.supported,
            Some(on) => {
                let shared =
                    |p: Platform| caller.supported.iter().find(|c| c.name == p.name).map(|c| Platform { version: p.version.max(c.version), name: p.name });
                on.into_iter().filter_map(shared).collect()
            }
        });
    } else if target_platform(ctx).is_some_and(|t| caller.unsupported.iter().any(|u| u.name == t.name && u.version <= t.version)) {
        return None;
    }
    let mut excluded: Vec<Platform> = clauses.iter().filter_map(|c| if let [(p, false)] = &c[..] { Some(p.clone()) } else { None }).collect();
    let Some(mut on) = on else {
        excluded.extend(caller.unsupported);
        return Some(Reach::All(excluded));
    };
    on.retain(|p| !excluded.iter().any(|e| e.name == p.name && e.version <= p.version));
    (!on.is_empty()).then_some(Reach::Only(on))
}

/// What is known to hold where the node runs.
fn holding<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, visited: &mut Vec<Node<'a>>) -> Vec<Clause> {
    let mut out = Vec::new();
    let mut inner = at;
    while let Some(outer) = inner.parent() {
        let condition = |truth: bool| outer.condition().filter(|c| *c != inner).map(|c| facts(ctx, c, truth)).unwrap_or_default();
        match outer.kind() {
            Kind::IfStatement | Kind::ConditionalExpression => match inner.field() {
                Field::Consequence => out.extend(condition(true)),
                Field::Alternative => out.extend(condition(false)),
                _ => {}
            },
            Kind::WhileStatement | Kind::ForStatement if inner.field() == Field::Body => out.extend(condition(true)),
            Kind::BinaryExpression if inner.field() == Field::Right && matches!(outer.op(), "&&" | "||") => {
                out.extend(outer.left().map(|l| facts(ctx, l, outer.op() == "&&")).unwrap_or_default());
            }
            Kind::Block | Kind::SwitchSection | Kind::CompilationUnit => {
                let mut before = inner.prev_named();
                while let Some(s) = before {
                    out.extend(after(ctx, s));
                    before = s.prev_named();
                }
            }
            Kind::LocalFunctionStatement if inner.field() == Field::Body => {
                // The function knows what holds at every one of its calls.
                if let Some(at_calls) = called(ctx, outer, visited) {
                    out.extend(at_calls);
                    return out;
                }
            }
            k if k.is_member_declaration() || k.is_type_declaration() => break,
            _ => {}
        }
        inner = outer;
    }
    out
}

/// What holds at all calls of the local function; `None` without calls.
fn called<'a>(ctx: &Ctx<'a, '_>, function: Node<'a>, visited: &mut Vec<Node<'a>>) -> Option<Vec<Clause>> {
    if visited.contains(&function) {
        return None;
    }
    let name = function.name()?;
    visited.push(function);
    let scope = function.parent()?;
    let calls = scope.walk().filter(|n| n.is(Kind::Identifier) && *n != name && n.text() == name.text() && !function.contains(*n));
    let same = |n: &Node<'a>| matches!(ctx.model.sym(*n), Sym::Member(m) if m.decl == Some(function));
    let known = calls.filter(same).map(|c| holding(ctx, c, visited)).reduce(either);
    visited.pop();
    known
}

/// What holds behind a statement.
fn after<'a>(ctx: &Ctx<'a, '_>, statement: Node<'a>) -> Vec<Clause> {
    if statement.is(Kind::IfStatement) {
        let condition = |truth| statement.condition().map(|c| facts(ctx, c, truth)).unwrap_or_default();
        if statement.child(Field::Consequence).is_some_and(leaves) {
            return condition(false);
        }
        let other = statement.child(Field::Alternative).map(|a| a.body().unwrap_or(a));
        return if other.is_some_and(leaves) { condition(true) } else { Vec::new() };
    }
    let call = statement.expr().filter(|e| statement.is(Kind::ExpressionStatement) && e.is(Kind::InvocationExpression));
    let asserts =
        call.and_then(|c| ctx.model.call(c)).is_some_and(|m| m.is("System.Diagnostics", "Debug", "Assert") || m.is("System.Diagnostics", "Trace", "Assert"));
    call.filter(|_| asserts).and_then(|c| c.args().next()).and_then(Node::expr).map(|c| facts(ctx, c, true)).unwrap_or_default()
}

/// Whether control never gets past the statement.
fn leaves<'a>(s: Node<'a>) -> bool {
    match s.kind() {
        Kind::Block => s.last_named().is_some_and(leaves),
        Kind::ReturnStatement | Kind::ThrowStatement | Kind::ContinueStatement | Kind::BreakStatement | Kind::GotoStatement => true,
        Kind::IfStatement => s.child(Field::Consequence).is_some_and(leaves) && s.child(Field::Alternative).is_some_and(|a| leaves(a.body().unwrap_or(a))),
        _ => false,
    }
}

fn either(a: Vec<Clause>, b: Vec<Clause>) -> Vec<Clause> {
    a.iter().flat_map(|x| b.iter().map(move |y| x.iter().chain(y).cloned().collect())).collect()
}

/// What follows about the platform when the condition has the given value.
fn facts<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>, truth: bool) -> Vec<Clause> {
    let c = condition.unparen();
    match c.kind() {
        Kind::PrefixUnaryExpression if c.op() == "!" => c.expr().map(|e| facts(ctx, e, !truth)).unwrap_or_default(),
        Kind::BinaryExpression if matches!(c.op(), "&&" | "||") => {
            let side = |n: Option<Node<'a>>| n.map(|n| facts(ctx, n, truth)).unwrap_or_default();
            let (mut l, r) = (side(c.left()), side(c.right()));
            if (c.op() == "&&") == truth {
                l.extend(r);
                l
            } else {
                either(l, r)
            }
        }
        Kind::InvocationExpression => tested(ctx, c).map(|p| vec![vec![(p, truth)]]).unwrap_or_default(),
        Kind::Identifier | Kind::MemberAccessExpression => {
            if let Some(l) = ctx.model.local(c) {
                let writes = |(n, i): (Node<'a>, &cslint_lint::semantic::bind::Info<'a>)| {
                    i.sym == Sym::Local(l) && n.is(Kind::Identifier) && access_of(n) != Access::Read
                };
                let steady = !l.is_parameter() && !ctx.model.nodes().any(|x| Some(x.0) != l.decl.name() && writes(x));
                return l.decl.child(Field::Value).filter(|_| steady).map(|v| facts(ctx, v, truth)).unwrap_or_default();
            }
            ctx.model.member(c).map(|m| guarded(m, truth)).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// Members marked as guards of a platform.
fn guarded<'a>(m: MemberRef<'a>, truth: bool) -> Vec<Clause> {
    let named = |attribute: &str| -> Vec<Platform> {
        let marks = m.attributes().iter().filter(|a| a.is(attribute));
        marks.filter_map(|a| a.const_arg(0).and_then(Const::as_str).map(Platform::parse)).collect()
    };
    let on: Clause = named("SupportedOSPlatformGuardAttribute").into_iter().map(|p| (p, true)).collect();
    let off = named("UnsupportedOSPlatformGuardAttribute").into_iter().map(|p| vec![(p, false)]);
    if !truth {
        return on.into_iter().map(|(p, _)| vec![(p, false)]).collect();
    }
    Some(on).filter(|c| !c.is_empty()).into_iter().chain(off).collect()
}

/// The platform a call asks for.
fn tested<'a>(ctx: &Ctx<'a, '_>, call: Node<'a>) -> Option<Platform> {
    let m = ctx.model.call(call)?;
    let args: Vec<Node<'a>> = call.args().filter_map(Node::expr).collect();
    let version = |from: usize| {
        let mut v = Version::default();
        for (slot, a) in v.iter_mut().zip(args.get(from..).unwrap_or_default()) {
            *slot = ctx.model.constant(*a).and_then(Const::as_int).and_then(|n| u32::try_from(n).ok())?;
        }
        Some(v)
    };
    let text = |n: Node<'a>| ctx.model.constant(n).and_then(Const::as_str).map(Platform::parse);
    if m.container.is_named("System", "OperatingSystem") {
        return match m.name {
            "IsOSPlatform" => text(*args.first()?),
            "IsOSPlatformVersionAtLeast" => Some(Platform { version: version(1)?, ..text(*args.first()?)? }),
            name => {
                let name = name.strip_prefix("Is")?;
                let (name, at_least) = name.strip_suffix("VersionAtLeast").map_or((name, false), |n| (n, true));
                Some(Platform { name: name.to_ascii_lowercase(), version: if at_least { version(0)? } else { Version::default() } })
            }
        };
    }
    if m.is("System.Runtime.InteropServices", "RuntimeInformation", "IsOSPlatform") {
        let platform = args.first()?.unparen();
        if platform.is(Kind::InvocationExpression) {
            return text(platform.args().next()?.expr()?);
        }
        return platform.name().map(|n| Platform::parse(n.text()));
    }
    None
}
