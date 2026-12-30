//! .NET analyzer rules about ASP.NET, Json.NET and the serializers that come with .NET Framework.
//! The libraries are recognized by their names alone, so nothing here runs without them.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Access, Const, MemberRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use cslint_rules_base::netsecurity::{local_of, receiver, single_result, stored};

const CREATIONS: &[Kind] = &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["CA2305", "CA2310", "CA2311", "CA2312", "CA2315", "CA2321", "CA2322", "CA2329", "CA5382", "CA5396"],
        kinds: &[Kind::InvocationExpression],
        run: calls,
    },
    Check {
        ids: &["CA3001", "CA3002", "CA3003", "CA3004", "CA3005", "CA3006", "CA3007", "CA3008", "CA3010", "CA3011", "CA3012"],
        kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
        run: injections,
    },
    Check { ids: &["CA3001", "CA3005", "CA3007", "CA3009"], kinds: &[Kind::AssignmentExpression], run: injected_properties },
    Check { ids: &["CA5375", "CA5376", "CA5377"], kinds: &[Kind::InvocationExpression], run: storage_signatures },
    Check { ids: &["CA5391", "CA5395"], kinds: &[Kind::ClassDeclaration], run: core_actions },
    Check {
        ids: &["CA3075", "CA3077"],
        kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::AssignmentExpression],
        run: framework_xml,
    },
    Check { ids: &["CA3077"], kinds: &[Kind::ConstructorDeclaration], run: framework_documents },
    Check { ids: &["CA2326"], kinds: &[Kind::MemberAccessExpression, Kind::CastExpression], run: type_names },
    Check { ids: &["CA2327"], kinds: CREATIONS, run: shared_settings },
    Check { ids: &["CA3147", "CA5363"], kinds: &[Kind::MethodDeclaration], run: actions },
    Check { ids: &["CA5365", "CA5396", "CA5404", "CA5405"], kinds: &[Kind::AssignmentExpression], run: assignments },
    Check { ids: &["CA5368"], kinds: &[Kind::ClassDeclaration], run: pages },
];

fn created<'a>(e: Option<Node<'a>>) -> Option<Node<'a>> {
    e.map(Node::unparen).filter(|e| e.is_any(CREATIONS))
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let target = receiver(node);
    match (m.container.namespace, m.container.name, m.name) {
        ("System.Web.UI", "LosFormatter", "Deserialize") => ctx.report("CA2305", node, "Reading untrusted data with `LosFormatter` can run any code"),
        ("System.Web.UI", "ObjectStateFormatter", "Deserialize") => {
            ctx.report("CA2315", node, "Reading untrusted data with `ObjectStateFormatter` can run any code");
        }
        ("System.Runtime.Serialization", "NetDataContractSerializer", "Deserialize" | "ReadObject") => {
            ctx.report("CA2310", node, "Reading untrusted data with `NetDataContractSerializer` can run any code");
            let local = target.and_then(|t| local_of(ctx, t));
            let fresh = local.is_some_and(|l| created(l.decl.child(Field::Value)).is_some());
            let binder = local.and_then(|l| stored(ctx, l, "Binder", node).pop());
            match binder.map(Node::unparen) {
                Some(b) if b.is_any(CREATIONS) => {}
                None if fresh => ctx.report("CA2311", node, "Without a binder every type is allowed"),
                Some(b) if ctx.model.constant(b) == Some(&Const::Null) => ctx.report("CA2311", node, "Without a binder every type is allowed"),
                _ => ctx.report("CA2312", node, "The binder may be missing here, which leaves every type allowed"),
            }
        }
        ("System.Web.Script.Serialization", "JavaScriptSerializer", "Deserialize" | "DeserializeObject") => {
            let creation = created(target).or_else(|| created(target.and_then(|t| local_of(ctx, t)).and_then(|l| l.decl.child(Field::Value))));
            let Some(creation) = creation else {
                ctx.report("CA2322", node, "The serializer may create any type if it was given a `SimpleTypeResolver`");
                return;
            };
            if creation.args().next().and_then(Node::expr).is_some_and(|r| may_resolve_all(ctx, r)) {
                ctx.report("CA2321", node, "With a `SimpleTypeResolver` the data can create any type");
            }
        }
        ("Newtonsoft.Json", "JsonSerializer", "Deserialize") => {
            let Some(local) = target.and_then(|t| local_of(ctx, t)).filter(|l| created(l.decl.child(Field::Value)).is_some()) else { return };
            let last = |p: &str| stored(ctx, local, p, node).pop();
            let open = last("TypeNameHandling").and_then(|v| ctx.model.constant(v)).and_then(Const::as_int).is_some_and(|v| v != 0);
            if open && last("SerializationBinder").is_none() && last("Binder").is_none() {
                ctx.report("CA2329", node, "The data chooses which types are created; set a binder or `TypeNameHandling.None`");
            }
        }
        ("System.Web", "HttpCookieCollection", "Add") => {
            let Some(cookie) = node.args().next().and_then(Node::expr) else { return };
            let local = local_of(ctx, cookie);
            let Some(made) = created(Some(cookie)).or_else(|| created(local.and_then(|l| l.decl.child(Field::Value)))) else { return };
            let set = match local {
                Some(l) => !stored(ctx, l, "HttpOnly", node).is_empty(),
                None => made.child(Field::Initializer).is_some_and(|i| i.text().contains("HttpOnly")),
            };
            if !set {
                ctx.report("CA5396", cookie, "Set `HttpOnly`, or scripts can read this cookie");
            }
        }
        ("Microsoft.AspNetCore.Http.Internal", "ResponseCookies", "Append") if m.params.len() == 2 => {
            ctx.report("CA5382", node, "Pass options with `Secure = true`, or the cookie also travels unencrypted");
        }
        _ => {}
    }
}

/// Whether the resolver is, or may be, a `SimpleTypeResolver`.
fn may_resolve_all<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> bool {
    let simple = |e: Node<'a>| ctx.model.ty(e).is_named("System.Web.Script.Serialization", "SimpleTypeResolver", 0);
    if simple(e) {
        return true;
    }
    let Some(local) = local_of(ctx, e) else { return false };
    let assigned = |(n, i): (Node<'a>, &cslint_lint::semantic::bind::Info<'a>)| {
        let target = n.parent().filter(|p| i.sym == Sym::Local(local) && p.is(Kind::AssignmentExpression) && p.left() == Some(n));
        target.and_then(Node::right).is_some_and(simple)
    };
    local.decl.child(Field::Value).is_some_and(simple) || ctx.model.nodes().any(assigned)
}

/// Whether request data reaches the value, through variables, text functions and arguments in this file.
fn is_input<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>, depth: u8) -> bool {
    let e = e.unparen();
    let request = |s: Node<'a>| matches!(ctx.model.ty(s).def().map(|d| (d.namespace, d.name)), Some(("System.Web", "HttpRequest" | "HttpRequestBase")));
    // Numbers and dates carry no markup or commands.
    if depth == 0 || ctx.model.ty(e).is_value_type() {
        return false;
    }
    let next = |e: Node<'a>| is_input(ctx, e, depth - 1);
    match e.kind() {
        Kind::MemberAccessExpression | Kind::ElementAccessExpression => {
            let Some(source) = e.expr() else { return false };
            let member = e.name().filter(|_| e.is(Kind::MemberAccessExpression));
            let known = member.is_none_or(|p| {
                matches!(
                    p.text(),
                    "Form"
                        | "Params"
                        | "Cookies"
                        | "Headers"
                        | "RawUrl"
                        | "QueryString"
                        | "Url"
                        | "UserAgent"
                        | "Path"
                        | "PathInfo"
                        | "UrlReferrer"
                        | "InputStream"
                )
            });
            if request(source) { known } else { next(source) }
        }
        Kind::InvocationExpression => {
            let target = receiver(e).filter(|r| !matches!(ctx.model.sym(*r), Sym::Type(_)));
            target.is_some_and(next) || e.args().filter_map(Node::expr).any(next)
        }
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => e.args().filter_map(Node::expr).any(next),
        Kind::BinaryExpression => e.left().is_some_and(next) || e.right().is_some_and(next),
        Kind::ConditionalExpression => e.named().skip(1).any(next),
        Kind::InterpolatedStringExpression => e.find_all(Kind::Interpolation).filter_map(Node::expr).any(next),
        Kind::CastExpression => e.expr().is_some_and(next),
        _ => {
            let Some(local) = local_of(ctx, e) else { return false };
            if !local.is_parameter() {
                return local.decl.child(Field::Value).is_some_and(next);
            }
            let Some(m) = local.function().and_then(|f| ctx.model.member_at(f)) else { return false };
            let Some(index) = m.params.iter().position(|p| p.name == local.name) else { return false };
            let calls = ctx.model.nodes().filter(|(n, _)| n.is(Kind::InvocationExpression) && ctx.model.call(*n) == Some(m));
            calls.filter_map(|(n, _)| n.args().nth(index)?.expr()).any(next)
        }
    }
}

const DEPTH: u8 = 6;

/// Text or details of an exception.
fn is_error_text<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> bool {
    let e = e.unparen();
    let source = match e.kind() {
        Kind::MemberAccessExpression if e.name().is_some_and(|n| matches!(n.text(), "Message" | "StackTrace")) => e.expr(),
        Kind::InvocationExpression if ctx.model.call(e).is_some_and(|m| m.name == "ToString") => receiver(e),
        _ => None,
    };
    source.is_some_and(|s| ctx.project.is_exception(ctx.model.ty(s)))
}

const REDIRECT: &str = "The request can send the user to any site; check the address first";
const XPATH: &str = "The request can change this query; check the input first";
const LDAP: &str = "The request can change this directory query; check the input first";
const SQL: &str = "The request can change this query; use parameters";

fn injections<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let owner = (m.container.namespace, m.container.name);
    let first = m.params.first().map_or("", |p| p.name);
    let (id, parameter, message) = match (owner.0, owner.1, m.name) {
        ("System.Web", "HttpResponse" | "HttpResponseBase", "Write") => {
            if node.args().filter_map(Node::expr).any(|e| is_error_text(ctx, e)) {
                ctx.report("CA3004", node, "Error details help attackers; log them instead");
            }
            ("CA3002", None, "Encode the input before it becomes part of the page")
        }
        ("System.Web", "HttpResponse" | "HttpResponseBase", "Redirect" | "RedirectPermanent") => ("CA3007", Some("url"), REDIRECT),
        ("System.IO", "File", _) => ("CA3003", Some("path"), "The request chooses this file; check the path first"),
        ("System.Diagnostics", "Process", "Start") => ("CA3006", None, "The request chooses which program runs"),
        ("System.Reflection", "Assembly", "LoadFrom" | "LoadFile" | "UnsafeLoadFrom") => ("CA3011", None, "The request chooses which code is loaded"),
        ("System.Text.RegularExpressions", "Regex", _) => ("CA3012", Some("pattern"), "The request can pass a pattern that never finishes; use `Regex.Escape`"),
        ("System.Xml", "XmlNode", "SelectNodes" | "SelectSingleNode") | ("System.Xml.XPath", "XPathNavigator" | "XPathExpression", _) => {
            ("CA3008", Some("xpath"), XPATH)
        }
        ("System.Windows.Markup", "XamlReader", "Load") => ("CA3010", None, "XAML from the request can create any object"),
        ("System.DirectoryServices", "DirectorySearcher", _) => ("CA3005", Some("filter"), LDAP),
        ("System.DirectoryServices", "DirectoryEntry", _) => ("CA3005", Some("path"), LDAP),
        _ if matches!(first, "cmdText" | "selectCommandText") && node.is_any(CREATIONS) => ("CA3001", Some(first), SQL),
        _ => return,
    };
    let reached = node.args().enumerate().any(|(i, a)| {
        let fits = parameter.is_none_or(|p| m.param_for(i).is_some_and(|x| x.name == p));
        fits && a.expr().is_some_and(|e| is_input(ctx, e, DEPTH))
    });
    if reached {
        ctx.report(id, node, message);
    }
}

fn injected_properties<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(m) = ctx.model.member(left).filter(|m| m.is_property()) else { return };
    let command = || ctx.project.implements(m.container.self_ty(), "System.Data", "IDbCommand", 0).is_some();
    let (id, message) = match (m.container.namespace, m.container.name, m.name) {
        ("System.Web", "HttpResponse" | "HttpResponseBase", "RedirectLocation") => ("CA3007", REDIRECT),
        ("System.DirectoryServices", "DirectorySearcher", "Filter") => ("CA3005", LDAP),
        ("System.Xml", "XmlDocument" | "XmlElement", "InnerXml") => ("CA3009", "The request can add elements of its own; use `InnerText`"),
        (_, _, "CommandText") if command() => ("CA3001", SQL),
        _ => return,
    };
    if is_input(ctx, right, DEPTH) {
        ctx.report(id, node, message);
    }
}

fn storage_signatures<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.name == "GetSharedAccessSignature" && m.container.namespace.starts_with("Microsoft.WindowsAzure.Storage"))
    else {
        return;
    };
    if m.container.name == "CloudStorageAccount" {
        ctx.report("CA5375", node, "This signature opens the whole account; sign access to one service");
        return;
    }
    let given = |name: &str| node.args().enumerate().find(|(i, _)| m.param_for(*i).is_some_and(|p| p.name == name)).and_then(|(_, a)| a.expr());
    // `HttpsOnly` is 1.
    if given("protocols").is_some_and(|p| ctx.model.constant(p).and_then(Const::as_int) != Some(1)) {
        ctx.report("CA5376", node, "Allow this signature over HTTPS only");
    }
    if given("groupPolicyIdentifier").is_some_and(|p| ctx.model.constant(p) == Some(&Const::Null)) {
        ctx.report("CA5377", node, "Name a stored access policy, so that the signature can be revoked");
    }
}

/// ASP.NET Core controllers in a file that knows about antiforgery tokens.
fn core_actions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let mvc = |a: &cslint_lint::semantic::symbol::Attr<'a>| a.ty.def().filter(|d| d.namespace == "Microsoft.AspNetCore.Mvc").map(|d| d.name);
    let checks = |n: &str| matches!(n, "ValidateAntiForgeryTokenAttribute" | "AutoValidateAntiforgeryTokenAttribute");
    let Some(controller) =
        ctx.project.base_chain(t.self_ty()).find(|b| b.is_named("Microsoft.AspNetCore.Mvc", "Controller", 0) && !b.def().is_some_and(|d| d.is_source()))
    else {
        return;
    };
    let used = ctx
        .model
        .declared_types()
        .any(|(_, x)| x.attributes().iter().filter_map(mvc).any(checks) || x.members().all.iter().any(|m| m.attributes().iter().filter_map(mvc).any(checks)));
    if !used || controller.def() == Some(t) || t.attributes().iter().filter_map(mvc).any(checks) {
        return;
    }
    let mut found = Vec::new();
    for m in t.members().all.iter().filter(|m| m.is_method() && m.access == Access::Public && !m.is_static() && !m.is_override()) {
        let Some(name) = m.decl.filter(|d| node.contains(*d)).and_then(Node::name) else { continue };
        let names: Vec<&str> = m.attributes().iter().filter_map(mvc).collect();
        if names.contains(&"NonActionAttribute") {
            continue;
        }
        let verb = names.iter().find_map(|n| n.strip_prefix("Http")?.strip_suffix("Attribute"));
        match verb {
            Some("Post" | "Put" | "Patch" | "Delete") if !names.iter().any(|n| checks(n)) => {
                found.push(("CA5391", name, "Other sites can send this request in the user's name; add `[ValidateAntiForgeryToken]`"));
            }
            None => found.push(("CA5395", name, "Say which kind of request this answers, such as `[HttpGet]`")),
            _ => {}
        }
    }
    for (id, at, message) in found {
        ctx.report(id, at, message);
    }
}

/// XML readers of .NET Framework that follow external references. Later versions are safe by default.
fn framework_xml<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let tfm = &ctx.project.info.target_framework;
    if !tfm.starts_with("net4") && !tfm.starts_with("v4") {
        return;
    }
    let message = "The document can name other files and addresses to read; pass an `XmlReader` without a resolver";
    if node.is(Kind::AssignmentExpression) {
        framework_xml_property(ctx, node, message);
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    let reader = m.params.first().is_some_and(|p| ctx.project.base_chain(p.ty).any(|b| b.is_named("System.Xml", "XmlReader", 0)));
    let within = |namespace: &str, name: &str| ctx.project.base_chain(m.container.self_ty()).any(|b| b.is_named(namespace, name, 0));
    let unsafe_call = match (m.container.namespace, m.name) {
        ("System.Xml", "Load" | "LoadXml") => within("System.Xml", "XmlDocument"),
        ("System.Data", "ReadXml" | "ReadXmlSchema") => true,
        ("System.Xml.Schema", "Read") => m.container.name == "XmlSchema",
        ("System.Xml.Serialization", "Deserialize") => true,
        ("System.Xml.XPath", _) => m.container.name == "XPathDocument" && node.is_any(CREATIONS),
        ("System.Xml", _) if m.container.name == "XmlTextReader" && node.is_any(CREATIONS) => {
            let local = node.parent().and_then(|p| ctx.model.declared(p));
            let safe = |property: &str, fits: &dyn Fn(Node<'a>) -> bool| match local {
                Some(l) => stored(ctx, l, property, node.ancestors().last().unwrap_or(node).last_leaf()).last().is_some_and(|v| fits(*v)),
                None => node
                    .child(Field::Initializer)
                    .into_iter()
                    .flat_map(|i| i.find_all(Kind::AssignmentExpression))
                    .any(|a| a.left().is_some_and(|l| l.text() == property) && a.right().is_some_and(fits)),
            };
            let refuses = safe("DtdProcessing", &|v| !v.text().ends_with("Parse"));
            let offline = safe("XmlResolver", &|v| ctx.model.constant(v) == Some(&Const::Null));
            !(refuses || offline)
        }
        _ => false,
    };
    if unsafe_call && !reader {
        ctx.report("CA3075", node, message);
    }
}

fn framework_xml_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, message: &str) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(m) = ctx.model.member(left).filter(|m| m.is_property()) else { return };
    let nothing = ctx.model.constant(right) == Some(&Const::Null);
    match (m.container.namespace, m.container.name, m.name) {
        ("System.Xml", "XmlDocument", "XmlResolver") if !nothing && node.parent_kind() == Kind::InitializerExpression => ctx.report("CA3075", node, message),
        ("System.Xml", "XmlDocument", "InnerXml") => ctx.report("CA3075", node, message),
        ("System.Data", "DataViewManager", "DataViewSettingCollectionString") => ctx.report("CA3075", node, message),
        ("System.Xml", "XmlTextReader", "DtdProcessing") if right.text().ends_with("Parse") => {
            let method = node.ancestors().find(|a| a.kind().is_member_declaration()).is_some_and(|a| a.is(Kind::MethodDeclaration));
            let derived = ctx.model.enclosing_type(node).is_some_and(|t| t.is_source() && ctx.project.derives_from(t.self_ty(), m.container.self_ty()));
            if method && derived && left.is(Kind::Identifier) {
                ctx.report("CA3077", node, message);
            }
        }
        _ => {}
    }
}

/// A document class whose constructor leaves the resolver in place.
fn framework_documents<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let tfm = &ctx.project.info.target_framework;
    let Some(name) = node.name().filter(|_| tfm.starts_with("net4") || tfm.starts_with("v4")) else { return };
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    if !ctx.project.base_chain(t.self_ty()).any(|b| b.is_named("System.Xml", "XmlDocument", 0)) {
        return;
    }
    let cleared = node.descendants().any(|n| {
        let resolver = n.is(Kind::AssignmentExpression) && n.left().is_some_and(|l| l.name().unwrap_or(l).text() == "XmlResolver");
        resolver && n.right().is_some_and(|r| ctx.model.constant(r) == Some(&Const::Null))
    });
    if !cleared {
        ctx.report("CA3077", name, "Set `XmlResolver` to null, or documents can name other files and addresses to read");
    }
}

fn is_json<'a>(ty: Ty<'a>, name: &str) -> bool {
    ty.is_named("Newtonsoft.Json", name, 0)
}

fn type_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if is_json(ctx.model.ty(node), "TypeNameHandling") && ctx.model.constant(node).and_then(Const::as_int).is_some_and(|v| v != 0) {
        ctx.report("CA2326", node, "With this the data chooses which types are created");
    }
}

/// Settings that leave the place where they are made without a binder.
fn shared_settings<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !is_json(ctx.model.ty(node), "JsonSerializerSettings") {
        return;
    }
    let set: Vec<(Node<'a>, Node<'a>)> =
        node.child(Field::Initializer).into_iter().flat_map(|i| i.find_all(Kind::AssignmentExpression)).filter_map(|a| Some((a.left()?, a.right()?))).collect();
    let open = set.iter().any(|(l, r)| l.text() == "TypeNameHandling" && ctx.model.constant(*r).and_then(Const::as_int).is_some_and(|v| v != 0));
    if !open || set.iter().any(|(l, _)| matches!(l.text(), "Binder" | "SerializationBinder")) {
        return;
    }
    let Some(parent) = node.outer_paren().parent() else { return };
    let at = if parent.is_any(&[Kind::LambdaExpression, Kind::ReturnStatement, Kind::ArrowExpressionClause]) {
        node.start()
    } else if ctx.model.member_at(parent).is_some_and(|m| m.is_field() || m.is_property()) {
        node.prev_leaf().map_or(node.start(), Node::start)
    } else {
        return;
    };
    ctx.report("CA2327", at..node.end(), "The data chooses which types are created; set a binder or `TypeNameHandling.None`");
}

fn assignments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(m) = ctx.model.member(left).filter(|m| m.is_property()) else { return };
    let off = ctx.model.constant(right) == Some(&Const::Bool(false));
    match (m.container.namespace, m.container.name, m.name) {
        ("System.Web.Configuration", "HttpRuntimeSection", "EnableHeaderChecking") if off => {
            ctx.report("CA5365", node, "Line breaks in a header let the input add headers of its own");
        }
        ("System.Web", "HttpCookie", "HttpOnly") if off => ctx.report("CA5396", node, "Scripts can read this cookie"),
        (
            "Microsoft.IdentityModel.Tokens",
            "TokenValidationParameters",
            "RequireExpirationTime" | "ValidateAudience" | "ValidateIssuer" | "ValidateLifetime",
        ) if off => ctx.report("CA5404", node, "This accepts tokens that were not meant to be valid here"),
        ("Microsoft.IdentityModel.Tokens", "TokenValidationParameters", "AudienceValidator" | "LifetimeValidator") => {
            let yes = |b: Node<'a>| single_result(b).and_then(|e| ctx.model.constant(e)) == Some(&Const::Bool(true));
            let body = if right.unparen().kind().is_lambda() {
                right.unparen().body()
            } else {
                ctx.model
                    .member(right)
                    .and_then(|f| f.decl)
                    .and_then(Node::body)
                    .map(|b| if b.is(Kind::ArrowExpressionClause) { b.expr().unwrap_or(b) } else { b })
            };
            if body.is_some_and(yes) {
                ctx.report("CA5405", right, "This accepts every token");
            }
        }
        _ => {}
    }
}

fn pages<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node)
        || !ctx.project.base_chain(t.self_ty()).any(|b| b.is_named("System.Web.UI", "Page", 0) && b.def() != Some(t))
    {
        return;
    }
    let keyed = t.decls.get().into_iter().flatten().flat_map(|d| d.walk()).filter(|n| n.is(Kind::MethodDeclaration)).any(|method| {
        let starts = method.name().is_some_and(|n| matches!(n.text(), "OnInit" | "Page_Init"));
        starts && method.walk().any(|n| n.is(Kind::AssignmentExpression) && n.left().is_some_and(|l| l.name().unwrap_or(l).text() == "ViewStateUserKey"))
    });
    if !keyed {
        ctx.report("CA5368", name, "Set `ViewStateUserKey` in `OnInit`, or other sites can send requests in the user's name");
    }
}

/// The `HttpVerbs` an MVC action answers to: GET 1, POST 2, PUT 4, DELETE 8, PATCH 32.
fn verbs<'a>(m: MemberRef<'a>) -> Option<i128> {
    let mut found = None;
    for a in m.attributes() {
        let Some(d) = a.ty.def().filter(|d| d.namespace == "System.Web.Mvc") else { continue };
        let bits = match d.name {
            "HttpGetAttribute" => 1,
            "HttpPostAttribute" => 2,
            "HttpPutAttribute" => 4,
            "HttpDeleteAttribute" => 8,
            "HttpPatchAttribute" => 32,
            "AcceptVerbsAttribute" => a.const_arg(0).and_then(Const::as_int).unwrap_or(0),
            _ => continue,
        };
        found = Some(found.unwrap_or(0) | bits);
    }
    found
}

fn actions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let controller = ctx.project.base_chain(m.container.self_ty()).any(|b| b.is_named("System.Web.Mvc", "Controller", 0));
    if !controller || m.access != Access::Public || m.is_static() {
        return;
    }
    let unchecked = |a: &cslint_lint::semantic::symbol::Attr<'a>| {
        a.ty.def().is_some_and(|d| d.is_named("System.Web.Mvc", "ValidateInputAttribute")) && a.const_arg(0) == Some(&Const::Bool(false))
    };
    if m.attributes().iter().any(unchecked) {
        ctx.report("CA5363", name, "Requests with markup in them reach this action unchecked");
    }
    if !ctx.project.base_chain(m.ty).any(|b| b.is_named("System.Web.Mvc", "ActionResult", 0)) {
        return;
    }
    let guarded = m.attribute("ValidateAntiForgeryTokenAttribute").is_some();
    let message = match (verbs(m), guarded) {
        (None, false) => "Without a verb this also answers to POST; add `[HttpGet]`, or a verb and `[ValidateAntiForgeryToken]`",
        (None, true) => "The token is only checked for a verb; add `[HttpPost]`",
        (Some(v), true) if v & 1 != 0 => "A GET request has no token to check",
        (Some(v), false) if v & !1 != 0 => "Other sites can send this request in the user's name; add `[ValidateAntiForgeryToken]`",
        _ => return,
    };
    ctx.report("CA3147", name, message);
}
