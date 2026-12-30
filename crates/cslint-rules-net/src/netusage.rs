//! .NET analyzer rules about type design, faster library calls and library features that are easy to misuse.
use cslint_lint::semantic::symbol::{Access, Const, Flags, MemberKind, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, replace};
use cslint_rules_base::compiler_signatures::attribute_is;
use rustc_hash::FxHashSet;

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration, Kind::DelegateDeclaration];
const CREATIONS: &[Kind] = &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1005", "CA1060", "CA1501", "CA2216", "CA2256", "CA2257"], kinds: TYPES, run: types },
    Check { ids: &["CA2260"], kinds: TYPES, run: self_types },
    Check { ids: &["CA1061"], kinds: &[Kind::MethodDeclaration], run: methods },
    Check {
        ids: &["CA1502"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::DestructorDeclaration,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::AccessorDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
        ],
        run: complexity,
    },
    Check { ids: &["CA1419", "CA2207"], kinds: &[Kind::ConstructorDeclaration], run: constructors },
    Check { ids: &["CA1511", "CA2028"], kinds: &[Kind::IfStatement], run: conditions },
    Check { ids: &["CA1828"], kinds: &[Kind::BinaryExpression], run: count_async },
    Check { ids: &["CA1855", "CA1863", "CA1871", "CA1877", "CA2027", "CA2261", "CA3061"], kinds: &[Kind::InvocationExpression], run: calls },
    Check { ids: &["CA2252"], kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression], run: preview },
    Check { ids: &["CA1856", "IncorrectConstantExpectedAnnotation"], kinds: &[Kind::Attribute], run: constant_expected },
    Check { ids: &["CA1876"], kinds: &[Kind::ForeachStatement], run: parallel_loop },
    Check { ids: &["CA2246", "CA2262"], kinds: &[Kind::AssignmentExpression], run: assignments },
    Check { ids: &["CA5362"], kinds: &[Kind::VariableDeclarator], run: reference_cycle },
    Check { ids: &["CA5384", "CA5403"], kinds: CREATIONS, run: creations },
];

fn is_imported<'a>(m: MemberRef<'a>) -> bool {
    m.flags.has(Flags::EXTERN) && m.attribute("DllImportAttribute").is_some()
}

fn first_declaration<'a>(t: TypeRef<'a>, node: Node<'a>) -> bool {
    t.decls.get().and_then(|d| d.first()) == Some(&node)
}

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if !first_declaration(t, node) {
        return;
    }
    if t.type_params.get().is_some_and(|p| p.len() > 2) && t.is_externally_visible() {
        ctx.report("CA1005", name, "Callers have to keep this many type parameters apart; try to do with two");
    }
    if t.is_delegate() {
        return;
    }
    let members = &t.members().all;
    if members.iter().any(|m| is_imported(m)) && !matches!(t.name, "NativeMethods" | "SafeNativeMethods" | "UnsafeNativeMethods") {
        ctx.report("CA1060", name, "Keep imported functions together in a class called `NativeMethods`");
    }
    if t.is_class() {
        let inherited = ctx.project.base_chain(t.self_ty()).filter(|b| b.def().is_some_and(|d| d.is_source() && d.self_ty() != t.self_ty())).count();
        if inherited > 5 {
            ctx.report("CA1501", name, format!("`{}` has {inherited} base classes in this project", t.name));
        }
        let disposable = t.interfaces().iter().any(|i| i.is_named("System", "IDisposable", 0));
        if disposable && !node.walk().any(|n| n.is(Kind::DestructorDeclaration)) && keeps_handle(ctx, node) {
            ctx.report("CA2216", name, "Without a finalizer the native handle leaks when nobody calls `Dispose`");
        }
    }
    if t.is_interface() && t.attribute("DynamicInterfaceCastableImplementationAttribute").is_some() {
        castable(ctx, node, t, name);
    }
}

/// Whether a field takes a handle from an imported function.
fn keeps_handle<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    node.walk().filter(|n| n.is(Kind::AssignmentExpression)).any(|a| {
        let field = a.left().and_then(|l| ctx.model.member(l)).filter(|m| m.is_field() && !m.is_static());
        let handle = field.is_some_and(|m| matches!(m.ty.def().map(|d| (d.namespace, d.name)), Some(("System", "IntPtr" | "UIntPtr"))));
        handle && a.right().map(Node::unparen).filter(|r| r.is(Kind::InvocationExpression)).and_then(|r| ctx.model.call(r)).is_some_and(is_imported)
    })
}

fn castable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>, name: Node<'a>) {
    for d in node
        .children()
        .chain(node.child(Field::Body).into_iter().flat_map(Node::children))
        .filter(|d| d.is_any(&[Kind::MethodDeclaration, Kind::PropertyDeclaration]))
    {
        let Some(m) = ctx.model.member_at(d).filter(|m| !m.is_static()) else { continue };
        if m.explicit_interface.is_none() {
            let at = d.name().unwrap_or(d);
            let has_body = d.body().is_some()
                || d.find(Kind::ArrowExpressionClause).is_some()
                || d.walk().any(|n| n.is(Kind::AccessorDeclaration) && (n.body().is_some() || n.find(Kind::ArrowExpressionClause).is_some()));
            let edits = if has_body && std::ptr::eq(d.file(), ctx.file) { vec![cslint_lint::insert(d.start(), "static ")] } else { vec![] };
            ctx.report_fix(
                "CA2257",
                at,
                "The cast object does not have this member; make it `static` or implement one of a base interface",
                Safety::Suggestion,
                edits,
            );
        }
    }
    let written: Vec<MemberRef<'a>> = t.members().all.clone();
    let mut missing = false;
    let mut additions: Vec<String> = Vec::new();
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for i in ctx.project.all_interfaces(t.self_ty()) {
        let Some(d) = i.def().filter(|d| *d != t) else { continue };
        for m in d.members().all.iter().filter(|m| m.is_abstract() && !m.is_static() && (m.is_method() || m.is_property())) {
            let own = |x: &MemberRef<'a>| x.explicit_interface.is_some() && x.name.rsplit('.').next() == Some(m.name) && x.params.len() == m.params.len();
            if written.iter().any(own) {
                continue;
            }
            missing = true;
            let simple = d.arity == 0 && d.container.is_none() && m.type_params.is_empty() && !m.params.iter().any(|p| p.by_ref() || p.is_params());
            if simple && !seen.contains(&(m.name, m.params.len())) {
                seen.push((m.name, m.params.len()));
                let ty = cslint_rules_base::edits::spell_type(ctx, node, m.ty);
                if m.is_property() {
                    let mut accessors = String::new();
                    if m.getter.is_some() {
                        accessors.push_str("get => throw new System.NotImplementedException(); ");
                    }
                    if m.setter.is_some() {
                        accessors.push_str("set => throw new System.NotImplementedException(); ");
                    }
                    additions.push(format!("{ty} {}.{} {{ {accessors}}}", d.name, m.name));
                } else if m.is_method() {
                    let params: Vec<String> =
                        m.params.iter().map(|p| format!("{} {}", cslint_rules_base::edits::spell_type(ctx, node, p.ty), p.name)).collect();
                    let body = if m.ty.is_void() { " { }".to_string() } else { " => throw new System.NotImplementedException();".to_string() };
                    additions.push(format!("{ty} {}.{}({}){}", d.name, m.name, params.join(", "), body));
                }
            }
        }
    }
    if missing {
        let edits = if additions.is_empty() { vec![] } else { cslint_rules_base::edits::new_members(ctx, node, &additions) };
        ctx.report_fix("CA2256", name, "A cast to this interface fails unless it implements every inherited member", Safety::Suggestion, edits);
    }
}

/// `struct A : IParsable<B>` breaks the promise that the argument is the type itself.
fn self_types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| !t.is_delegate()) else { return };
    let Some(bases) = node.find(Kind::BaseList) else { return };
    for list in bases.walk().filter(|n| n.is(Kind::TypeArgumentList)) {
        let Some(interface) = list.parent().filter(|p| p.kind().is_type()).map(|p| ctx.model.ty(p)) else { continue };
        let Some(d) = interface.def().filter(|d| d.is_interface() && !d.is_source() && matches!(d.namespace, "System" | "System.Numerics")) else { continue };
        let recursive = d.type_params.get().and_then(|p| p.first()).is_some_and(|p| p.constraints().types.iter().any(|c| c.def() == Some(d)));
        let (Some(at), Some(given)) = (list.first_named(), interface.args().first()) else { continue };
        if recursive && !given.is_type_param() && given.def() != Some(t) {
            ctx.report("CA2260", at, format!("This has to be `{}` itself", t.name));
        }
    }
}

fn methods<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if hides_specific(ctx, m) {
        ctx.report("CA1061", name, "The base class has this method for a more specific type; calls through this class no longer reach it");
    }
}

fn complexity<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // Accessors with a body are looked at on their own.
    let arrow = node.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]).then(|| node.find(Kind::ArrowExpressionClause));
    let Some(body) = arrow.unwrap_or_else(|| node.body()) else { return };
    let paths = 1 + body.walk().map(|n| branches(ctx, n)).sum::<usize>();
    if paths > 25 {
        let at = match node.kind() {
            Kind::PropertyDeclaration | Kind::IndexerDeclaration => body.expr().unwrap_or(body),
            Kind::OperatorDeclaration => node.operator().or_else(|| node.name()).unwrap_or(node),
            Kind::ConversionOperatorDeclaration => node.ty().unwrap_or(node),
            _ => node.name().unwrap_or(node),
        };
        ctx.report("CA1502", at, format!("There are {paths} paths through this code; split it up"));
    }
}

fn branches<'a>(ctx: &Ctx<'a, '_>, n: Node<'a>) -> usize {
    match n.kind() {
        Kind::IfStatement | Kind::ConditionalExpression | Kind::ConditionalAccessExpression => 1,
        k if k.is_loop() => 1,
        Kind::CaseLabel | Kind::DefaultLabel => 1,
        Kind::BinaryExpression => usize::from(matches!(n.op(), "&&" | "||" | "&" | "|") && ctx.model.ty(n).is_bool() || n.op() == "??"),
        _ => 0,
    }
}

fn hides_specific<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    if m.is_static() || m.is_override() || m.params.is_empty() || m.explicit_interface.is_some() {
        return false;
    }
    ctx.project.base_chain(m.container.self_ty()).filter(|b| b.def() != Some(m.container)).any(|base| {
        let Some(d) = base.def() else { return false };
        d.members().named(m.name).iter().any(|b| {
            if !b.is_method() || b.is_static() || b.is_overridable() || b.access == Access::Private || b.params.len() != m.params.len() || !b.ty.same(m.ty) {
                return false;
            }
            let wider = |own: Ty<'a>, inherited: Ty<'a>| {
                inherited.is_reference_type() && own.is_reference_type() && ctx.project.implicit(inherited, None, own).is_some()
            };
            let mut pairs = m.params.iter().zip(b.params.iter());
            pairs.clone().any(|(o, i)| !o.ty.same(i.ty)) && pairs.all(|(o, i)| o.ty.same(i.ty) || wider(o.ty, i.ty))
        })
    })
}

fn constructors<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.enclosing_type(node), node.name()) else { return };
    if node.has_modifier("static") {
        let fields = node.body().into_iter().flat_map(Node::walk).filter(|n| n.is(Kind::AssignmentExpression));
        let sets = fields.filter_map(Node::left).any(|l| ctx.model.member(l).is_some_and(|m| m.is_field() && m.is_static() && m.container == t));
        if t.is_struct() && sets {
            ctx.report("CA2207", name, "Set the static fields where they are declared; the runtime may skip this constructor");
        }
        return;
    }
    let handle = !t.is_abstract() && ctx.project.base_chain(t.self_ty()).any(|b| b.is_named("System.Runtime.InteropServices", "SafeHandle", 0));
    if !handle || node.params().next().is_some() {
        return;
    }
    let visible = t.is_externally_visible();
    let narrower =
        ctx.model.member_at(node).is_some_and(|m| if visible { m.access != Access::Public } else { !matches!(m.access, Access::Public | Access::Internal) });
    if narrower {
        let access: Vec<Node<'a>> = node.modifiers().filter(|m| matches!(m.text(), "private" | "protected" | "internal")).collect();
        let edits = match access[..] {
            [one] => vec![replace(one, if visible { "public" } else { "internal" })],
            _ => vec![],
        };
        ctx.report_fix("CA1419", name, "Marshalling creates the handle and needs a visible constructor", Safety::Suggestion, edits);
    }
}

/// The only statement of a branch.
fn only<'a>(body: Option<Node<'a>>) -> Option<Node<'a>> {
    let body = body?;
    if !body.is(Kind::Block) {
        return Some(body);
    }
    let mut statements = body.named();
    statements.next().filter(|_| statements.next().is_none())
}

fn conditions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(condition) = node.condition().map(Node::unparen).filter(|c| c.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(condition) else { return };
    if m.is("System.Text.RegularExpressions", "Regex", "IsMatch") {
        let same = |n: Node<'a>| {
            let receiver = |c: Node<'a>| c.expr().and_then(Node::expr);
            let (Some(a), Some(b)) = (receiver(n), receiver(condition)) else { return false };
            let (x, y): (Vec<Node<'a>>, Vec<Node<'a>>) = (n.args().collect(), condition.args().collect());
            a.same_code(b) && x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.same_code(q))
        };
        let repeated: Vec<Node<'a>> = node
            .child(Field::Consequence)
            .into_iter()
            .flat_map(Node::walk)
            .filter(|n| {
                n.is(Kind::InvocationExpression) && ctx.model.call(*n).is_some_and(|c| c.is("System.Text.RegularExpressions", "Regex", "Match")) && same(*n)
            })
            .collect();
        if !repeated.is_empty() {
            let name = cslint_rules_base::edits::fresh_name(condition, &format!("match{}", condition.start()));
            let call = format!("{} is {{ Success: true }} {name}", repeated[0].text());
            let mut edits = vec![replace(condition, call)];
            edits.extend(repeated.iter().map(|n| replace(*n, name.as_str())));
            ctx.report_fix("CA2028", condition, "Call `Match` once and look at its `Success`", Safety::Suggestion, edits);
        }
    }
    if !m.is("System", "String", "IsNullOrEmpty") || node.child(Field::Alternative).is_some() {
        return;
    }
    let Some(value) = condition.args().next().and_then(Node::expr).filter(|v| ctx.model.local(*v).is_some_and(|l| l.is_parameter())) else { return };
    let thrown = only(node.child(Field::Consequence)).filter(|s| s.is(Kind::ThrowStatement)).and_then(Node::expr);
    let Some(created) = thrown.filter(|e| e.is_any(CREATIONS) && ctx.model.ty(*e).is_named("System", "ArgumentException", 0)) else { return };
    let args: Vec<Node<'a>> = created.args().filter_map(Node::expr).collect();
    let [message, parameter] = args[..] else { return };
    let text = |n: Node<'a>| ctx.model.constant(n).and_then(Const::as_str);
    if text(message) == Some("") && text(parameter) == Some(value.text()) && created.child(Field::Initializer).is_none() {
        let helper = ctx.model.ty(created).def().is_some_and(|d| !d.members().named("ThrowIfNullOrEmpty").is_empty());
        if helper {
            let spelled = created.ty().map_or("ArgumentException", Node::text);
            let edits = if node.has_comments() { vec![] } else { vec![replace(node, format!("{spelled}.ThrowIfNullOrEmpty({});", value.text()))] };
            ctx.report_fix("CA1511", node, "Use the throw helper", Safety::Suggestion, edits);
        }
    }
}

fn count_async<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let counted = |e: Node<'a>| {
        let call = e.unparen().expr().filter(|_| e.unparen().is(Kind::AwaitExpression)).map(Node::unparen)?;
        let m = ctx.model.call(call).filter(|m| matches!(m.name, "CountAsync" | "LongCountAsync"))?;
        matches!(
            (m.container.namespace, m.container.name),
            ("Microsoft.EntityFrameworkCore", "EntityFrameworkQueryableExtensions") | ("System.Data.Entity", "QueryableExtensions")
        )
        .then_some(call)
    };
    let number = |e: Node<'a>| ctx.model.constant(e).and_then(Const::as_int);
    let (call, op, n) = match (counted(l), counted(r)) {
        (Some(c), None) => (c, node.op(), number(r)),
        (None, Some(c)) => {
            let flipped = match node.op() {
                "<" => ">",
                ">" => "<",
                "<=" => ">=",
                ">=" => "<=",
                o => o,
            };
            (c, flipped, number(l))
        }
        _ => return,
    };
    let any = match (op, n) {
        (">" | "!=", Some(0)) | (">=", Some(1)) => true,
        ("==" | "<=", Some(0)) | ("<", Some(1)) => false,
        _ => return,
    };
    let Some(name) = call.expr().and_then(Node::name) else { return };
    let text = format!("{}{}", &call.text()[..(name.start() - call.start()) as usize], "AnyAsync") + &call.text()[(name.end() - call.start()) as usize..];
    let edits = vec![replace(node, format!("{}await {text}", if any { "" } else { "!" }))];
    ctx.report_fix("CA1828", node, "`AnyAsync` stops at the first row", Safety::Suggestion, edits);
}

/// Whether the expression is the value all-zero memory stands for.
fn is_default<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>, ty: Ty<'a>) -> bool {
    let e = e.unparen();
    if e.is(Kind::DefaultExpression) {
        return true;
    }
    let nullable = ty.nullable_underlying().is_some();
    match ctx.model.constant(e) {
        Some(Const::Null) => true,
        Some(c) if !nullable && !ty.is_string() => c.is_zero() && !e.text().starts_with('-') || c.as_bool() == Some(false),
        _ => false,
    }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    match (m.container.namespace, m.container.name, m.name) {
        ("System", "Span", "Fill") => {
            let Some(access) = node.expr() else { return };
            let element = access.expr().and_then(|r| ctx.model.ty(r).args().first().copied()).unwrap_or_else(|| Ty::error(ctx.project.world));
            if !args.first().is_some_and(|a| is_default(ctx, *a, element)) {
                return;
            }
            let edits = access.name().map(|n| Edit { range: n.start()..node.end(), text: "Clear()".into() }).into_iter().collect();
            ctx.report_fix("CA1855", node, "`Clear` does the same faster", Safety::Safe, edits);
        }
        ("System", "String", "Format") | ("System.Text", "StringBuilder", "AppendFormat") => {
            let Some(format) = m.params.iter().position(|p| p.name == "format").and_then(|i| args.get(i)) else { return };
            // A literal is parsed as well, but a shared format is where keeping the result is easy.
            if ctx.model.member(*format).is_some_and(|f| (f.is_field() || f.is_property()) && (f.is_static() || f.is_const())) {
                ctx.report("CA1863", *format, "Parse the format once with `CompositeFormat.Parse` and keep the result");
            }
        }
        ("System", "ArgumentNullException", "ThrowIfNull") => {
            let Some(value) = args.first().filter(|a| ctx.model.ty(**a).nullable_underlying().is_some()) else { return };
            let statement = node.parent().filter(|s| s.is(Kind::ExpressionStatement) && value.is(Kind::Identifier));
            let exception = node.expr().and_then(Node::expr).map_or("ArgumentNullException", Node::text);
            let edits = statement.map(|s| replace(s, format!("if (!{0}.HasValue) throw new {exception}(nameof({0}));", value.text()))).into_iter().collect();
            ctx.report_fix("CA1871", node, "This boxes the value; test `HasValue` instead", Safety::Safe, edits);
        }
        ("System.IO", "Path", "Combine" | "Join") => {
            let nested = |n: Node<'a>| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(|c| c.container == m.container && c.name == m.name);
            let within = node.outer_paren().parent().filter(|p| p.is(Kind::Argument)).and_then(|p| p.ancestor(Kind::InvocationExpression));
            if within.is_some_and(nested) || !args.iter().any(|a| nested(a.unparen())) {
                return;
            }
            let mut parts = Vec::new();
            let plain = flatten(node, &nested, &mut parts);
            let edits = match node.child(Field::Arguments).filter(|_| plain && !node.has_comments()) {
                Some(list) => vec![replace(list, format!("({})", parts.join(", ")))],
                None => vec![],
            };
            ctx.report_fix("CA1877", node, format!("One call of `{}` takes all the parts", m.name), Safety::Safe, edits);
        }
        ("System.Threading.Tasks", "Task", "WhenAny") => {
            let delay = |a: &&Node<'a>| {
                let call = ctx.model.call(a.unparen()).filter(|_| a.unparen().is(Kind::InvocationExpression));
                call.is_some_and(|c| {
                    c.is("System.Threading.Tasks", "Task", "Delay") && !c.params.iter().any(|p| p.ty.is_named("System.Threading", "CancellationToken", 0))
                })
            };
            for d in args.iter().filter(delay) {
                ctx.report("CA2027", *d, "The timer keeps running after another task has finished; use `WaitAsync`, or cancel the delay");
            }
        }
        ("System.Threading.Tasks", "Task", "ConfigureAwait") if m.container.arity == 1 => {
            let suppresses = |a: &&Node<'a>| {
                ctx.model.ty(**a).is_named("System.Threading.Tasks", "ConfigureAwaitOptions", 0)
                    && ctx.model.constant(**a).and_then(Const::as_int).is_some_and(|v| v & 2 != 0)
            };
            if let Some(a) = args.first().filter(suppresses) {
                ctx.report("CA2261", *a, "Without the exception there is no result to return, so this throws");
            }
        }
        ("System.Xml.Schema", "XmlSchemaCollection", "Add") if m.params.len() == 2 && m.params.iter().all(|p| p.ty.is_string()) => {
            ctx.report("CA3061", node, "This overload follows references to other files; pass an `XmlReader`");
        }
        _ => {}
    }
}

/// Collects the arguments of nested calls in order; `false` when an argument is named or an array.
fn flatten<'a>(call: Node<'a>, nested: &dyn Fn(Node<'a>) -> bool, out: &mut Vec<&'a str>) -> bool {
    call.args().all(|a| {
        let Some(e) = a.expr().filter(|_| a.name().is_none()) else { return false };
        if nested(e.unparen()) {
            return flatten(e.unparen(), nested, out);
        }
        out.push(e.text());
        true
    }) && call.args().count() > 1
}

fn preview<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    const NAME: &str = "RequiresPreviewFeaturesAttribute";
    let Some(m) = ctx.model.call(node).filter(|m| m.attribute(NAME).is_some() || m.container.attribute(NAME).is_some()) else { return };
    let mut enclosing = ctx.model.enclosing_type(node);
    let mut accepted = ctx.model.enclosing_member(node).is_some_and(|e| e.attribute(NAME).is_some());
    while let Some(t) = enclosing {
        accepted |= t.attribute(NAME).is_some();
        enclosing = t.container;
    }
    if !accepted && !ctx.project.info.properties.get("enablepreviewfeatures").is_some_and(|v| v.eq_ignore_ascii_case("true")) {
        ctx.report("CA2252", node, format!("`{}` is a preview feature, which the project does not enable", m.name));
    }
}

fn constant_expected<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !attribute_is(node, "ConstantExpected") {
        return;
    }
    let Some(parameter) = node.ancestor(Kind::Parameter) else { return };
    let Some(ty) = parameter.ty().map(|t| ctx.model.ty(t)).filter(|t| t.is_known() && !t.has_error()) else { return };
    let base = if ty.is_enum() { ty.def().map_or(Special::None, |d| d.enum_underlying()) } else { ty.special() };
    let known = base.is_numeric() || matches!(base, Special::Boolean | Special::Char | Special::String) || ty.is_type_param();
    const RESHARPER: &str = "IncorrectConstantExpectedAnnotation";
    let supported = known && !matches!(base, Special::Boolean | Special::Decimal | Special::IntPtr | Special::UIntPtr);
    if !supported {
        ctx.report(RESHARPER, node, format!("`{}` has no constants", ty.display()));
    }
    if !known {
        ctx.report("CA1856", node, format!("`{}` has no constants", ty.display()));
        return;
    }
    if ty.is_type_param() {
        for a in node.walk().filter(|n| n.is(Kind::AttributeArgument)) {
            ctx.report(RESHARPER, a, format!("This is no `{}`", ty.display()));
        }
        return;
    }
    let mut bounds = [None, None];
    let mut broken = false;
    for a in node.walk().filter(|n| n.is(Kind::AttributeArgument)) {
        let Some(slot) = a.text().split('=').next().map(str::trim).and_then(|k| ["Min", "Max"].iter().position(|n| *n == k)) else { continue };
        let Some(value) = a.expr().or_else(|| a.last_named()).and_then(|v| ctx.model.constant(v)).filter(|v| **v != Const::Null) else { continue };
        let number = value.as_int();
        if matches!(base, Special::String | Special::Boolean) || value.as_str().is_some() || value.as_bool().is_some() {
            if !(base == Special::Boolean && value.as_bool().is_some()) {
                broken = true;
                ctx.report("CA1856", a, format!("This is no `{}`", ty.display()));
                if supported {
                    ctx.report(RESHARPER, a, format!("This is no `{}`", ty.display()));
                }
            }
        } else if let (Some(n), Some((low, high))) = (number, base.range()) {
            if n < low || n > high {
                broken = true;
                for id in ["CA1856", RESHARPER] {
                    ctx.report(id, a, format!("A `{}` reaches from {low} to {high}", ty.display()));
                }
            }
            bounds[slot] = Some(n);
        }
    }
    if let ([Some(low), Some(high)], false) = (bounds, broken) {
        if low > high {
            ctx.report("CA1856", node, "`Min` is greater than `Max`");
            ctx.report(RESHARPER, node, "`Min` is greater than `Max`");
        }
    }
}

fn parallel_loop<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(source) = node.expr().map(Node::unparen).filter(|e| e.is(Kind::InvocationExpression)) else { return };
    if ctx.model.call(source).is_some_and(|m| m.is("System.Linq", "ParallelEnumerable", "AsParallel")) {
        let receiver = source.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr).filter(|_| source.args().next().is_none());
        let edits = receiver.filter(|_| !source.has_comments()).map(|r| delete(r.end()..source.end())).into_iter().collect();
        ctx.report_fix("CA1876", source, "The loop still handles one element after the other", Safety::Suggestion, edits);
    }
}

fn assignments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    // `a.Next = a = b` sets `Next` of the old `a`.
    let owner = left.expr().filter(|_| left.is(Kind::MemberAccessExpression)).and_then(|e| ctx.model.local(e));
    if let Some(owner) = owner.filter(|l| l.ty.is_reference_type() && node.op() == "=") {
        let mut inner = right.unparen();
        while inner.is(Kind::AssignmentExpression) {
            if inner.left().and_then(|l| ctx.model.local(l)) == Some(owner) {
                ctx.report("CA2246", node, format!("This sets the member of the previous `{}`; use two statements", owner.name));
                break;
            }
            let Some(next) = inner.right() else { break };
            inner = next.unparen();
        }
    }
    if left.name().unwrap_or(left).text() == "MaxResponseHeadersLength" {
        let handler = ctx.model.member(left).is_some_and(|m| m.kind == MemberKind::Property && m.container.namespace == "System.Net.Http");
        // The setting counts kilobytes.
        if handler && ctx.model.constant(right).and_then(Const::as_int).is_some_and(|n| n >= 128) {
            ctx.report("CA2262", node, "This is a number of kilobytes, not bytes");
        }
    }
}

/// Source types a value of the type can hold directly or in a collection.
fn mentioned<'a>(ty: Ty<'a>, out: &mut Vec<TypeRef<'a>>) {
    if let Some(e) = ty.element() {
        mentioned(e, out);
    }
    out.extend(ty.def().filter(|d| d.is_source() && !d.is_enum()));
    ty.args().iter().for_each(|a| mentioned(*a, out));
}

fn reference_cycle<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_field() && !m.is_static()) else { return };
    let serializable = |t: TypeRef<'a>| t.attribute("SerializableAttribute").is_some();
    if !serializable(m.container) {
        return;
    }
    let mut open = Vec::new();
    mentioned(m.ty, &mut open);
    let mut seen = FxHashSet::default();
    while let Some(t) = open.pop() {
        if t == m.container {
            ctx.report("CA5362", node.name().unwrap_or(node), "The sender can make these objects refer to each other in a circle");
            return;
        }
        if seen.insert(t.self_ty()) && serializable(t) {
            t.members().all.iter().filter(|f| f.is_field() && !f.is_static()).for_each(|f| mentioned(f.ty, &mut open));
        }
    }
}

fn creations<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    if ctx.project.base_chain(ty).any(|b| b.is_named("System.Security.Cryptography", "DSA", 0)) {
        ctx.report("CA5384", node, "DSA is outdated; use RSA with at least 2048 bits, or ECDSA");
    }
    if ctx.project.base_chain(ty).any(|b| b.is_named("System.Security.Cryptography.X509Certificates", "X509Certificate", 0)) {
        let bytes = node.args().next().and_then(Node::expr).map(Node::unparen);
        let written = bytes.is_some_and(|b| {
            b.is_any(&[Kind::ArrayCreationExpression, Kind::ImplicitArrayCreationExpression])
                && b.walk()
                    .find(|n| n.is(Kind::InitializerExpression))
                    .is_some_and(|i| i.named().next().is_some() && i.named().all(|v| ctx.model.constant(v).is_some()))
        });
        if written {
            ctx.report("CA5403", node, "Everyone with the program has this certificate");
        }
    }
}
