//! The analyzers that ship with ASP.NET Core.
use cslint_lint::semantic::symbol::{Attr, AttrValue, Const, MemberRef, TypeRef};
use cslint_lint::semantic::ty::{Ann, Ty};
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::compiler_signatures::attribute_is;
use cslint_rules_base::routes::{Template, is_controller, parse};
use std::ops::Range;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["ASP0003", "ASP0004", "ASP0005", "ASP0007", "ASP0017", "ASP0018", "ASP0020", "ASP0024"],
        kinds: &[Kind::InvocationExpression],
        run: handlers,
    },
    Check {
        ids: &["ASP0008", "ASP0009", "ASP0010", "ASP0011", "ASP0012", "ASP0013", "ASP0014", "ASP0019", "ASP0025", "ASP0028"],
        kinds: &[Kind::InvocationExpression],
        run: hosting,
    },
    Check { ids: &["ASP0015"], kinds: &[Kind::ElementAccessExpression], run: known_header },
    Check { ids: &["ASP0016"], kinds: &[Kind::LambdaExpression, Kind::Identifier, Kind::MemberAccessExpression], run: discarded_result },
    Check { ids: &["ASP0022"], kinds: &[Kind::Block, Kind::CompilationUnit], run: conflicting_handlers },
    Check { ids: &["ASP0017", "ASP0018", "ASP0023"], kinds: &[Kind::ClassDeclaration], run: conflicting_actions },
    Check { ids: &["ASP0026"], kinds: &[Kind::ClassDeclaration, Kind::MethodDeclaration], run: overridden_authorization },
    Check { ids: &["ASP0027"], kinds: &[Kind::ClassDeclaration], run: public_program },
    Check { ids: &["ASP0021"], kinds: &[Kind::MethodDeclaration], run: bind_async },
    Check { ids: &["ResourceItemNotResolved", "ResourceNotResolved"], kinds: &[Kind::InvocationExpression], run: resources },
    Check { ids: &["FormatStringPlaceholdersMismatch"], kinds: &[Kind::CompilationUnit], run: resource_placeholders },
];

fn bind_async<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.name != "BindAsync" || !m.is_static() {
        return;
    }
    if !m.params.iter().any(|p| p.ty.is_named("Microsoft.AspNetCore.Http", "HttpContext", 0)) {
        return;
    }
    if !m.ty.is_named("System.Threading.Tasks", "ValueTask", 1) {
        ctx.report("ASP0021", node.name().unwrap_or(node), "`BindAsync` must return `ValueTask<T>`");
    }
}

const MVC: &str = "Microsoft.AspNetCore.Mvc";

/// `app.MapGet("/", handler)`
fn is_endpoint<'a>(m: MemberRef<'a>) -> bool {
    m.name.starts_with("Map") && m.name != "MapGroup" && m.container.is_named("Microsoft.AspNetCore.Builder", "EndpointRouteBuilderExtensions")
}

/// A parameter of a route handler.
struct Input<'a> {
    node: Node<'a>,
    name: &'a str,
    ty: Ty<'a>,
}

fn attributes<'a>(node: Node<'a>) -> impl Iterator<Item = Node<'a>> {
    node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute))
}

fn has_attribute<'a>(node: Node<'a>, name: &str) -> bool {
    attributes(node).any(|a| attribute_is(a, name))
}

fn handlers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.call(node).is_some_and(is_endpoint) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).map(Node::unparen).collect();
    let Some(handler) = args.last().filter(|_| args.len() >= 2).copied() else { return };
    let method = ctx.model.member(handler).filter(|m| m.is_method() && !handler.is(Kind::LambdaExpression)).and_then(|m| m.decl);
    let Some(function) = Some(handler).filter(|h| h.is(Kind::LambdaExpression)).or(method) else { return };
    let inputs: Vec<Input<'a>> = if function == handler {
        handler.params().filter_map(|p| Some(Input { node: p, name: p.name()?.text(), ty: ctx.model.declared(p)?.ty })).collect()
    } else {
        ctx.model.member(handler).into_iter().flat_map(|m| m.params).filter_map(|p| Some(Input { node: p.decl?, name: p.name, ty: p.ty })).collect()
    };
    // Methods in other files are looked at with other types in scope.
    if std::ptr::eq(function.file(), node.file()) {
        results(ctx, function);
    }
    if handler.is(Kind::LambdaExpression) {
        authorization_of_body(ctx, handler);
    }
    for p in inputs.iter().filter(|p| has_attribute(p.node, "Bind")) {
        report_near(ctx, node, "ASP0003", p.node, "`[Bind]` is for models of controllers");
    }
    let bodies: Vec<&Input<'a>> = inputs.iter().filter(|p| has_attribute(p.node, "FromBody")).collect();
    if bodies.len() > 1 {
        for p in bodies {
            report_near(ctx, node, "ASP0024", p.node, "The body can only be read into one parameter");
        }
    }
    let Some(route) = args.first().and_then(|a| parse(*a)) else { return };
    malformed(ctx, &route);
    let mut seen: Vec<&str> = Vec::new();
    for p in route.parameters() {
        if p.text.is_empty() || seen.contains(&p.text) {
            continue;
        }
        seen.push(p.text);
        let Some(input) = inputs.iter().find(|i| from_route(i.node, i.ty) && i.name.eq_ignore_ascii_case(p.text)) else {
            if !inputs.iter().any(|i| takes(i.node, i.ty, p.text)) {
                let at = route.place(&p.range);
                let message = format!("The handler has no parameter `{}`", p.text);
                let edits = if handler.is(Kind::LambdaExpression)
                    && std::ptr::eq(handler.file(), node.file())
                    && !inputs.iter().any(|i| i.name.eq_ignore_ascii_case(p.text))
                {
                    let list = handler.child(cslint_lint::syntax::Field::Parameters).filter(|l| l.is(Kind::ParameterList));
                    let typed = handler.params().all(|param| param.ty().is_some())
                        && !handler.params().any(|param| param.has_modifier("params") || param.has_modifier("ref") || param.has_modifier("out"));
                    list.filter(|_| typed)
                        .map(|list| {
                            let constraint = p.constraints.iter().find_map(|c| match c.name {
                                "int" => Some("int"),
                                "long" => Some("long"),
                                "bool" => Some("bool"),
                                "decimal" => Some("decimal"),
                                "double" => Some("double"),
                                "float" => Some("float"),
                                "guid" => Some("System.Guid"),
                                "datetime" => Some("System.DateTime"),
                                _ => None,
                            });
                            let ty = constraint.unwrap_or("string");
                            let value_type = !matches!(ty, "string" | "System.Guid" | "System.DateTime");
                            let optional = p.optional && (value_type || ctx.model.nullable_at(handler).annotations);
                            let ty = if optional { format!("{ty}?") } else { ty.to_string() };
                            let comma = if inputs.is_empty() { "" } else { ", " };
                            vec![insert(list.end() - 1, format!("{comma}{ty} {}", p.text))]
                        })
                        .unwrap_or_default()
                } else {
                    vec![]
                };
                ctx.report_fix("ASP0018", at, message, Safety::Suggestion, edits);
            }
            continue;
        };
        let default = input.node.has(Kind::Eq) || input.node.expr().is_some();
        let nullable = input.ty.nullable_underlying().is_some() || input.ty.ann == Ann::Nullable;
        let required = !default && !nullable && (input.ty.is_value_type() || input.ty.ann == Ann::NotNull);
        if p.optional && required && !input.ty.is_type_param() {
            let edits = input.node.ty().map(|t| insert(t.end(), "?")).into_iter().collect();
            let message = format!("`{}` is optional in the route, but required here", p.text);
            if std::ptr::eq(input.node.file(), node.file()) {
                ctx.report_fix("ASP0007", input.node, message, Safety::Suggestion, edits);
            }
        }
        if !parsable(ctx, input.ty.strip_nullable()) {
            report_near(ctx, node, "ASP0020", input.node, "A route parameter needs a type with `TryParse`");
        }
    }
}

/// Whether a parameter may come from the route at all.
fn from_route<'a>(node: Node<'a>, ty: Ty<'a>) -> bool {
    let special = ["HttpContext", "HttpRequest", "HttpResponse", "CancellationToken", "ClaimsPrincipal", "Stream", "PipeReader"];
    let elsewhere = ["FromServices", "FromKeyedServices", "FromBody", "FromQuery", "FromHeader", "FromForm"];
    !ty.def().is_some_and(|d| special.contains(&d.name)) && !elsewhere.iter().any(|a| has_attribute(node, a))
}

/// Whether a parameter reads the route parameter `name` under another name, or as part of an object.
fn takes<'a>(node: Node<'a>, ty: Ty<'a>, name: &str) -> bool {
    let quoted = format!("\"{name}\"").to_ascii_lowercase();
    if attributes(node).any(|a| attribute_is(a, "FromRoute") && a.text().to_ascii_lowercase().contains(&quoted)) {
        return true;
    }
    if !has_attribute(node, "AsParameters") {
        return false;
    }
    let Some(d) = ty.def() else { return true };
    let renamed = |m: MemberRef<'a>| m.attributes().iter().find(|a| a.is("FromRouteAttribute")).and_then(|a| a.named_arg("Name"));
    let mut members = d.members().all.iter().filter(|m| m.is_property());
    members.any(|m| match renamed(m) {
        Some(AttrValue::Const(Const::Str(n))) => n.eq_ignore_ascii_case(name),
        _ => m.name.eq_ignore_ascii_case(name),
    })
}

/// Findings<'a> can only point into the file that is looked at.
fn report_near<'a>(ctx: &mut Ctx<'a, '_>, call: Node<'a>, id: &'static str, at: Node<'a>, message: &'static str) {
    if std::ptr::eq(call.file(), at.file()) {
        ctx.report(id, at, message);
    }
}

fn parsable<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> bool {
    if ty.is_string() || ty.is_object() || ty.is_enum() || ty.is_type_param() || !ty.is_known() || ty.has_error() || ty.special().is_numeric() {
        return true;
    }
    if ty.element().is_some() {
        return false;
    }
    let own = |t: Ty<'a>, name: &str| ctx.project.lookup(t, name).into_iter().any(|f| f.member.is_static() && f.member.is_method());
    let Some(d) = ty.def() else { return true };
    own(ty, "TryParse") || own(ty, "BindAsync") || d.namespace == "System" || d.namespace.starts_with("Microsoft.AspNetCore")
}

fn malformed<'a>(ctx: &mut Ctx<'a, '_>, route: &Template) {
    let mut found: Vec<(Range<usize>, &str)> = Vec::new();
    let end = route.text.len();
    let last = route.segments.len().saturating_sub(1);
    let mut names: Vec<&str> = Vec::new();
    for (i, segment) in route.segments.iter().enumerate() {
        for (k, p) in segment.parameters.iter().enumerate() {
            let closed = route.text[p.range.clone()].ends_with('}') && p.range.len() > 1;
            if !closed {
                if let Some(slash) = route.text[p.range.clone()].find('/') {
                    found.push((p.range.start + 1..p.range.start + slash + 1, "A parameter name cannot contain a slash"));
                }
                found.push((end..end, "The last parameter is not closed"));
            } else if p.range.len() == 2 {
                found.push((p.range.start + 1..p.range.end, "The parameter has no name"));
            } else if k > 0 && segment.parameters[k - 1].range.end == p.range.start {
                found.push((p.range.clone(), "Two parameters need some text between them"));
            } else if p.catch_all && i < last {
                found.push((p.range.clone(), "Only the last segment can take the rest of the path"));
            } else if names.iter().any(|n| n.eq_ignore_ascii_case(p.text)) {
                found.push((p.range.clone(), "The route has another parameter of this name"));
            }
            names.push(p.text);
        }
        let text = &route.text[segment.range.clone()];
        let outside = |c: char| text.find(c).map(|at| segment.range.start + at).filter(|at| !segment.parameters.iter().any(|p| p.range.contains(at)));
        if outside('?').is_some() {
            found.push((segment.range.clone(), "`?` starts the query, which is not part of a route"));
        } else if let Some(at) = outside('}').filter(|at| !route.text[*at..].starts_with("}}") && !route.text[..*at].ends_with('}')) {
            found.push((at..at + 1, "Nothing opens this parameter"));
        }
    }
    found.extend(route.text.match_indices("//").map(|(at, _)| (at..at + 2, "Two slashes in a row are not allowed")));
    for (at, message) in found {
        ctx.report("ASP0017", route.place(&at), message);
    }
}

/// The values a function returns, with the statements that return them.
fn returned<'a>(function: Node<'a>) -> Vec<(Node<'a>, Node<'a>)> {
    let Some(body) = function.body() else { return Vec::new() };
    if !body.is(Kind::Block) {
        let e = if body.is(Kind::ArrowExpressionClause) { body.expr().or_else(|| body.first_named()) } else { Some(body) };
        return e.map(|e| (e, e)).into_iter().collect();
    }
    body.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).filter_map(|s| Some((s, s.expr()?))).collect()
}

fn results<'a>(ctx: &mut Ctx<'a, '_>, function: Node<'a>) {
    for (at, value) in returned(function) {
        let ty = ctx.model.ty(value);
        let action = ctx.project.implements(ty, MVC, "IActionResult", 0).is_some() || ty.is_named(MVC, "IActionResult", 0);
        if action && ctx.project.implements(ty, "Microsoft.AspNetCore.Http", "IResult", 0).is_none() {
            ctx.report("ASP0004", at, "Handlers write action results as JSON; return an `IResult`");
        }
    }
}

/// `[Authorize]` on a method does nothing when a lambda expression calls it.
fn authorization_of_body<'a>(ctx: &mut Ctx<'a, '_>, lambda: Node<'a>) {
    let Some(body) = lambda.body() else { return };
    let statements = body.named().filter(|s| body.is(Kind::Block) && s.is_any(&[Kind::ReturnStatement, Kind::ExpressionStatement])).filter_map(Node::expr);
    let calls: Vec<Node<'a>> = statements.chain(Some(body)).filter(|c| c.is(Kind::InvocationExpression)).collect();
    let endpoint = |a: &Attr<'a>| a.ty.def().is_some_and(|d| d.namespace.starts_with("Microsoft.AspNetCore"));
    let called = calls.into_iter().filter_map(|c| ctx.model.call(c)).find(|m| m.attributes().iter().any(endpoint));
    if let Some(called) = called {
        ctx.report("ASP0005", lambda, format!("The attributes of `{}` have no effect here; put them on the lambda expression", called.name));
    }
}

fn hosting<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(access) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name)) = (access.expr(), access.name()) else { return };
    let simple = name.first_leaf().text();
    let names = [
        "Add",
        "AddAuthorization",
        "Configure",
        "ConfigureAppConfiguration",
        "ConfigureHostConfiguration",
        "ConfigureLogging",
        "ConfigureServices",
        "ConfigureWebHost",
        "Listen",
        "UseEndpoints",
        "UseStartup",
    ];
    if !names.contains(&simple) {
        return;
    }
    let ty = ctx.model.ty(receiver);
    let at = name.start()..node.end();
    let builder = "Microsoft.AspNetCore.Builder";
    let host = ty.is_named(builder, "ConfigureHostBuilder", 0);
    let web = ty.is_named(builder, "ConfigureWebHostBuilder", 0);
    if host || web {
        let app = receiver.expr().filter(|_| receiver.is(Kind::MemberAccessExpression)).map(Node::text);
        let direct = |property: &str| inlined(ctx, node, app?, property);
        match simple {
            "ConfigureWebHost" if host => ctx.report("ASP0008", at, "`WebApplicationBuilder` sets up the web host itself; this throws"),
            "Configure" if web => ctx.report("ASP0009", at, "Add middleware to the application after `Build()`; this throws"),
            "UseStartup" if web => ctx.report("ASP0010", at, "`WebApplicationBuilder` has no startup class; this throws"),
            "ConfigureLogging" => {
                let edits = direct("Logging").into_iter().collect();
                ctx.report_fix("ASP0011", at, "`builder.Logging` is simpler", Safety::Suggestion, edits);
            }
            "ConfigureServices" if node.args().next().and_then(Node::expr).is_none_or(|l| l.params().count() < 2) => {
                let edits = direct("Services").into_iter().collect();
                ctx.report_fix("ASP0012", at, "`builder.Services` is simpler", Safety::Suggestion, edits);
            }
            "ConfigureAppConfiguration" | "ConfigureHostConfiguration" => {
                let edits = direct("Configuration").into_iter().collect();
                ctx.report_fix("ASP0013", at, "`builder.Configuration` is simpler", Safety::Suggestion, edits);
            }
            _ => {}
        }
        return;
    }
    match simple {
        "UseEndpoints" if ty.is_named(builder, "WebApplication", 0) => {
            let Some(lambda) = node.args().next().and_then(Node::expr).filter(|l| l.is(Kind::LambdaExpression)) else { return };
            let maps = lambda.walk().filter(|n| n.is(Kind::InvocationExpression)).any(|n| {
                let on = n.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr);
                on.is_some_and(|o| ctx.model.ty(o).is_named("Microsoft.AspNetCore.Routing", "IEndpointRouteBuilder", 0))
            });
            if maps {
                ctx.report("ASP0014", at, "Routes can be added to the application directly");
            }
        }
        "Add" if ty.is_named("Microsoft.AspNetCore.Http", "IHeaderDictionary", 0) && node.args().count() == 2 => {
            let message = "This throws when the header exists; append to it or set it";
            ctx.report_fix("ASP0019", node, message, Safety::Suggestion, vec![replace(name, "Append")]);
        }
        "AddAuthorization" => authorization_options(ctx, node, name),
        "Listen" if ty.is_named("Microsoft.AspNetCore.Server.Kestrel.Core", "KestrelServerOptions", 0) => {
            let Some(address) = node.args().next().and_then(Node::expr) else { return };
            let any = ctx.model.member(address).is_some_and(|m| m.is("System.Net", "IPAddress", "Any"));
            if any {
                let next = node.args().nth(1).map_or(address.end(), Node::start);
                let edits = vec![replace(name, "ListenAnyIP"), delete(address.start()..next)];
                ctx.report_fix("ASP0028", address, "This leaves out IPv6; `ListenAnyIP` covers both", Safety::Suggestion, edits);
            }
        }
        _ => {}
    }
}

/// `b.Host.ConfigureLogging(l => l.AddConsole())` as `b.Logging.AddConsole()`.
fn inlined<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, app: &str, property: &str) -> Option<Edit> {
    let mut args = node.args();
    let lambda = args.next().and_then(Node::expr).filter(|l| l.is(Kind::LambdaExpression) && args.next().is_none())?;
    let mut parameters = lambda.params();
    let parameter = parameters.next().filter(|_| parameters.next().is_none())?;
    let body = lambda.body().filter(|b| b.is(Kind::InvocationExpression) && node.parent_kind() == Kind::ExpressionStatement)?;
    let name = parameter.name()?.text();
    let first = body.first_leaf();
    let uses = body.walk().filter(|n| n.is(Kind::Identifier) && n.text() == name && ctx.model.local(*n).is_some()).count();
    (uses == 1 && first.text() == name && !node.has_comments()).then(|| replace(node, format!("{app}.{property}{}", ctx.file.slice(first.end()..body.end()))))
}

fn authorization_options<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, name: Node<'a>) {
    let services = ctx.model.call(node).is_some_and(|m| m.container.is_named("Microsoft.Extensions.DependencyInjection", "PolicyServiceCollectionExtensions"));
    let mut args = node.args();
    let Some(lambda) = args.next().and_then(Node::expr).filter(|l| services && l.is(Kind::LambdaExpression) && args.next().is_none()) else { return };
    let (Some(parameter), Some(body)) = (lambda.params().next().and_then(Node::name).map(Node::text), lambda.body()) else { return };
    let statements: Vec<Node<'a>> =
        if body.is(Kind::Block) { body.named().map(|s| if s.is(Kind::ExpressionStatement) { s.expr().unwrap_or(s) } else { s }).collect() } else { vec![body] };
    let on_options = |e: Node<'a>| e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|o| o.text() == parameter);
    let mut chain = String::from("AddAuthorizationBuilder()");
    for s in &statements {
        let step = match s.kind() {
            Kind::InvocationExpression => s
                .expr()
                .filter(|e| on_options(*e))
                .and_then(Node::name)
                .filter(|n| n.text() == "AddPolicy")
                .map(|n| ctx.file.slice(n.start()..s.end()).to_string()),
            Kind::AssignmentExpression if s.op() == "=" => s.left().filter(|l| on_options(*l)).and_then(Node::name).and_then(|n| {
                let value = s.right()?.text();
                matches!(n.text(), "DefaultPolicy" | "FallbackPolicy" | "InvokeHandlersAfterFailure").then(|| format!("Set{}({value})", n.text()))
            }),
            _ => None,
        };
        let Some(step) = step else { return };
        chain.push('.');
        chain.push_str(&step);
    }
    if statements.is_empty() {
        return;
    }
    let edits = if node.parent_kind() == Kind::ExpressionStatement { vec![Edit { range: name.start()..node.end(), text: chain }] } else { vec![] };
    ctx.report_fix("ASP0025", node, "`AddAuthorizationBuilder` is made for this", Safety::Suggestion, edits);
}

fn known_header<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(headers) = node.expr() else { return };
    let ty = ctx.model.ty(headers);
    let Some(d) = ty.def().filter(|d| d.is_named("Microsoft.AspNetCore.Http", "IHeaderDictionary")) else { return };
    let Some(literal) = node.args().next().and_then(Node::expr).filter(|e| e.kind().is_string_literal()) else { return };
    let Some(header) = ctx.model.constant(literal).and_then(Const::as_str) else { return };
    let plain = header.replace('-', "");
    // `ContentType` is `Content-Type`, not `contenttype`.
    let words = |name: &str| name.as_bytes().windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase());
    let text = |t: Ty<'a>| t.is_named("Microsoft.Extensions.Primitives", "StringValues", 0);
    let mut properties = d.members().all.iter().filter(|m| m.is_property() && text(m.ty) && (header.contains('-') || !words(m.name)));
    let known = properties.find(|m| m.name.eq_ignore_ascii_case(&plain) && m.name != "DNT").map(|m| m.name);
    if let Some(name) = known {
        let edits = vec![Edit { range: headers.end()..node.end(), text: format!(".{name}") }];
        ctx.report_fix("ASP0015", node, format!("`{name}` is the property for this header"), Safety::Safe, edits);
    }
}

fn discarded_result<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let target = ctx.model.converted(node);
    if !target.is_named("Microsoft.AspNetCore.Http", "RequestDelegate", 0) {
        return;
    }
    let value = |t: Ty<'a>| t.is_named("System.Threading.Tasks", "Task", 1);
    let wasted = if node.is(Kind::LambdaExpression) {
        !node.has_modifier("async") && returned(node).iter().any(|(_, e)| value(ctx.model.ty(*e)))
    } else {
        ctx.model.member(node).is_some_and(|m| m.is_method() && value(m.ty))
            && !node.parent().is_some_and(|p| p.name() == Some(node))
            && !node.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression))
    };
    if wasted {
        ctx.report("ASP0016", node, "The result of the task is not written to the response");
    }
}

/// The template with everything left out that does not decide which requests match.
fn shape(route: &Template) -> Option<String> {
    let mut out = String::new();
    for (i, segment) in route.segments.iter().enumerate() {
        if i > 0 {
            out.push('/');
        }
        let mut at = segment.range.start;
        for p in &segment.parameters {
            if p.range.len() < 3 || !route.text[p.range.clone()].ends_with('}') {
                return None;
            }
            out.push_str(&route.text[at..p.range.start].to_ascii_lowercase());
            out.push_str(if p.catch_all { "{*" } else { "{" });
            for c in &p.constraints {
                out.push(':');
                out.push_str(&route.text[c.range.clone()]);
            }
            out.push('}');
            at = p.range.end;
        }
        out.push_str(&route.text[at..segment.range.end].to_ascii_lowercase());
    }
    Some(if out == "/" { out } else { out.trim_start_matches('/').to_string() })
}

fn conflicting_handlers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut known: Vec<(String, String, &'a str, Node<'a>)> = Vec::new();
    for s in node.named().map(|s| if s.is(Kind::GlobalStatement) { s.first_named().unwrap_or(s) } else { s }) {
        let value = match s.kind() {
            Kind::ExpressionStatement => s.expr(),
            Kind::LocalDeclarationStatement => s.walk().find(|n| n.is(Kind::VariableDeclarator)).and_then(|v| v.expr().or_else(|| v.last_named())),
            _ => None,
        };
        let Some(mut call) = value else { continue };
        // `.WithName("x")` does not change which requests match.
        let mut limited = false;
        while !ctx.model.call(call).is_some_and(is_endpoint) {
            let inner = call.expr().filter(|e| call.is(Kind::InvocationExpression) && e.is(Kind::MemberAccessExpression));
            let Some(before) = inner.and_then(Node::expr).filter(|b| b.is(Kind::InvocationExpression)) else { break };
            limited |= inner.and_then(Node::name).is_some_and(|n| matches!(n.text(), "RequireHost" | "WithOrder" | "WithMetadata" | "Add"));
            call = before;
        }
        if limited {
            continue;
        }
        let Some(m) = Some(call).filter(|c| c.is(Kind::InvocationExpression)).and_then(|c| ctx.model.call(c)).filter(|m| is_endpoint(m)) else { continue };
        if !matches!(m.name, "Map" | "MapGet" | "MapPost" | "MapPut" | "MapDelete" | "MapPatch") {
            continue;
        }
        let Some(on) = call.expr().and_then(Node::expr) else { continue };
        let Some(literal) = call.args().next().and_then(Node::expr) else { continue };
        let Some(route) = parse(literal).and_then(|t| shape(&t)) else { continue };
        known.push((on.text().to_string(), route, m.name, literal));
    }
    for (i, (on, route, method, literal)) in known.iter().enumerate() {
        let same =
            |(j, k): (usize, &(String, String, &str, Node<'a>))| j != i && k.0 == *on && k.1 == *route && (k.2 == *method || k.2 == "Map" || *method == "Map");
        if known.iter().enumerate().any(same) {
            ctx.report("ASP0022", *literal, "Another handler takes the same requests");
        }
    }
}

fn conflicting_actions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| is_controller(ctx, t)) else { return };
    let mut known: Vec<(String, Vec<&'a str>, MemberRef<'a>, Node<'a>)> = Vec::new();
    let actions = t.members().all.iter().filter(|m| m.is_method() && m.attribute("NonActionAttribute").is_none());
    for m in actions.map(|m| &**m) {
        let provided = m.attributes().iter().filter_map(|a| Some((a, a.ty.def().filter(|d| d.namespace == MVC)?.name)));
        let templates: Vec<(&Attr<'a>, &str)> = provided.filter(|(_, n)| *n == "RouteAttribute" || n.starts_with("Http")).collect();
        let methods: Vec<&'a str> = templates.iter().map(|(_, n)| *n).filter(|n| *n != "RouteAttribute").collect();
        for (a, _) in templates {
            let Some(literal) = a.decl.and_then(|d| d.args().find(|x| x.name().is_none())).and_then(Node::expr) else { continue };
            let Some(route) = parse(literal.unparen()) else { continue };
            if node.contains(literal) {
                malformed(ctx, &route);
                // Objects may have a property for the parameter.
                let simple = m.params.iter().all(|p| p.ty.is_string() || p.ty.is_value_type() || p.decl.is_some_and(|d| !from_route(d, p.ty)));
                for p in route.parameters().filter(|_| simple) {
                    let bound =
                        |x: &cslint_lint::semantic::symbol::Param<'a>| x.name.eq_ignore_ascii_case(p.text) || x.decl.is_some_and(|d| takes(d, x.ty, p.text));
                    if p.range.len() > 2 && !m.params.iter().any(bound) {
                        ctx.report("ASP0018", route.place(&p.range), format!("The action has no parameter `{}`", p.text));
                    }
                }
            }
            if route.text.contains('[') {
                continue;
            }
            let absolute = if route.text.starts_with(['/', '~']) { "/" } else { "" };
            if let Some(shape) = shape(&route) {
                known.push((format!("{absolute}{shape}"), methods.clone(), m, literal));
            }
        }
    }
    for (i, (route, methods, m, literal)) in known.iter().enumerate() {
        let overlap = |other: &[&str]| methods.is_empty() || other.is_empty() || other.iter().any(|x| methods.contains(x));
        let same = known.iter().enumerate().any(|(j, k)| j != i && k.2 != *m && k.0 == *route && overlap(&k.1));
        if same && node.contains(*literal) {
            ctx.report("ASP0023", *literal, "Another action takes the same requests");
        }
    }
}

fn overridden_authorization<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let interface = |ctx: &Ctx<'a, '_>, a: &Attr<'a>, name: &str| ctx.project.implements(a.ty, "Microsoft.AspNetCore.Authorization", name, 0).is_some();
    let open = |ctx: &Ctx<'a, '_>, attributes: &'a [Attr<'a>]| attributes.iter().any(|a| interface(ctx, a, "IAllowAnonymous"));
    let (own, first): (&'a [Attr<'a>], Option<TypeRef<'a>>) = if node.is(Kind::MethodDeclaration) {
        let Some(m) = ctx.model.member_at(node) else { return };
        (m.attributes(), Some(m.container))
    } else {
        let Some(t) = ctx.model.type_at(node) else { return };
        (t.attributes(), t.base().and_then(Ty::def))
    };
    if own.is_empty() || open(ctx, own) || !ctx.model.enclosing_type(node).or(ctx.model.type_at(node)).is_some_and(|t| is_controller(ctx, t)) {
        return;
    }
    let Some(first) = first else { return };
    let farther = ctx.project.base_chain(first.self_ty()).filter_map(Ty::def).find(|t| t.is_source() && open(ctx, t.attributes()));
    let Some(farther) = farther else { return };
    for a in own {
        if !interface(ctx, a, "IAuthorizeData") {
            continue;
        }
        if let Some(at) = a.decl.filter(|d| node.contains(*d)) {
            ctx.report("ASP0026", at, format!("`[AllowAnonymous]` on `{}` switches this off", farther.name));
        }
    }
}

fn public_program<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let root = ctx.file.root();
    let empty = !node.find(Kind::DeclarationList).is_some_and(|l| l.named().next().is_some());
    let program = node.name().is_some_and(|n| n.text() == "Program") && node.parent() == Some(root);
    let plain = node.has_modifier("public") && node.has_modifier("partial") && !node.has(Kind::BaseList) && !node.has(Kind::AttributeList);
    if !(program && empty && plain && root.has(Kind::GlobalStatement)) {
        return;
    }
    let version = ctx.project.info.target_framework.strip_prefix("net").and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u32>().ok());
    if version.is_some_and(|v| v >= 10) && ctx.project.find_type("Microsoft.AspNetCore.Builder", "WebApplication", 0).is_some() {
        ctx.report_fix("ASP0027", node, "The generated class is public already", Safety::Safe, vec![delete(node.range())]);
    }
}

fn resources<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named("System.ComponentModel", "ComponentResourceManager")) else { return };
    let key_index = usize::from(m.name == "ApplyResources");
    let Some(e) = node.args().nth(key_index).and_then(Node::expr).map(Node::unparen).filter(|e| e.is(Kind::StringLiteral)) else { return };
    let Some(key) = ctx.model.constant(e).and_then(Const::as_str) else { return };
    let Some(receiver) = node.expr().and_then(Node::expr) else { return };
    let type_name = receiver
        .text()
        .find("typeof(")
        .and_then(|at| receiver.text()[at + 7..].split(')').next())
        .map(|n| n.trim().rsplit('.').next().unwrap_or(n).to_string())
        .or_else(|| ctx.model.enclosing_type(node).map(|t| t.name.to_string()));
    let Some(type_name) = type_name else { return };
    let Some(dir) = ctx.file.path.parent() else { return };
    let path = dir.join(format!("{type_name}.resx"));
    if !path.is_file() {
        ctx.report("ResourceNotResolved", e.range(), format!("There is no resource file for `{type_name}`"));
        return;
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let quoted = [format!("name=\"{key}\""), format!("name='{key}'")];
    if !quoted.iter().any(|q| text.contains(q)) {
        ctx.report("ResourceItemNotResolved", e.range(), format!("The resource file has no item `{key}`"));
    }
}

fn placeholders(text: &str) -> std::collections::BTreeSet<u32> {
    let mut out = std::collections::BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if bytes.get(i + 1) == Some(&b'{') {
                i += 2;
                continue;
            }
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && bytes.get(j).is_some_and(|b| matches!(b, b'}' | b',' | b':')) {
                if let Ok(n) = text[i + 1..j].parse::<u32>() {
                    out.insert(n);
                }
            }
        }
        i += 1;
    }
    out
}

fn resx_values(path: &std::path::Path) -> Option<std::collections::HashMap<String, String>> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut reader = quick_xml::Reader::from_str(text.trim_start_matches('\u{feff}'));
    let mut values = std::collections::HashMap::new();
    let mut key: Option<String> = None;
    let mut in_value = false;
    let mut value = String::new();
    loop {
        match reader.read_event().ok()? {
            quick_xml::events::Event::Eof => break,
            quick_xml::events::Event::Start(e) if e.local_name().as_ref() == b"data" => {
                key = e.attributes().flatten().find(|a| a.key.local_name().as_ref() == b"name").and_then(|a| a.unescape_value().ok().map(|v| v.into_owned()));
            }
            quick_xml::events::Event::Start(e) if e.local_name().as_ref() == b"value" => {
                in_value = true;
                value.clear();
            }
            quick_xml::events::Event::Text(t) if in_value => {
                value.push_str(&t.decode().unwrap_or_default());
            }
            quick_xml::events::Event::End(e) if e.local_name().as_ref() == b"value" => {
                in_value = false;
            }
            quick_xml::events::Event::End(e) if e.local_name().as_ref() == b"data" => {
                if let Some(k) = key.take() {
                    values.insert(k, std::mem::take(&mut value));
                }
            }
            _ => {}
        }
    }
    Some(values)
}

fn resx_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "obj" || n == "bin" || n == "Library" || n == "Temp") {
                    continue;
                }
                pending.push(path);
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("resx")) {
                files.push(path);
            }
        }
    }
    files
}

fn resource_placeholders<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let files = resx_files(&ctx.project.info.dir);
    let mut bases: std::collections::HashMap<String, Vec<std::path::PathBuf>> = std::collections::HashMap::new();
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        let base = name.split('.').next().map(|s| format!("{s}.resx")).unwrap_or_else(|| name.to_string());
        bases.entry(base).or_default().push(path);
    }
    for (base_name, paths) in bases {
        let Some(base) = paths.iter().find(|p| p.file_name().and_then(|n| n.to_str()) == Some(base_name.as_str())) else { continue };
        let Some(base_values) = resx_values(base) else { continue };
        for localized in paths.iter().filter(|p| *p != base) {
            let Some(values) = resx_values(localized) else { continue };
            for (key, value) in &values {
                if let Some(original) = base_values.get(key) {
                    if placeholders(original) != placeholders(value) {
                        ctx.report(
                            "FormatStringPlaceholdersMismatch",
                            node.first_leaf().range(),
                            format!("Format placeholders for `{key}` do not match the base culture"),
                        );
                        return;
                    }
                }
            }
        }
    }
}
