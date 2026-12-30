//! .NET analyzer rules about serialization, XML, certificates and cryptography.
use cslint_lint::semantic::bind::{LocalRef, Sym};
use cslint_lint::semantic::symbol::{Const, MemberKind, MemberRef, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};

const CREATIONS: &[Kind] = &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "CA2300", "CA2301", "CA2302", "CA2350", "CA2351", "CA3076", "CA5361", "CA5366", "CA5369", "CA5371", "CA5373", "CA5378", "CA5380", "CA5381",
            "CA5387", "CA5388", "CA2354", "CA5389", "CA5401", "CA5402", "CA2361",
        ],
        kinds: &[Kind::InvocationExpression],
        run: calls,
    },
    Check {
        ids: &["CA2100", "CA2355", "CA5370", "CA5372", "CA5374", "CA5379", "CA5385", "CA5389", "CA2328", "CA2330", "CA5383"],
        kinds: CREATIONS,
        run: creations,
    },
    Check { ids: &["CA2352", "CA2353", "CA2362", "CA5367"], kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration], run: serialized_members },
    Check { ids: &["CA5358", "CA5364", "CA5386", "CA5397", "CA5398"], kinds: &[Kind::MemberAccessExpression, Kind::CastExpression], run: weak_values },
    Check { ids: &["CA5359"], kinds: &[Kind::LambdaExpression, Kind::AnonymousMethodExpression], run: accepting_callback },
    Check { ids: &["CA5360"], kinds: &[Kind::MethodDeclaration, Kind::DestructorDeclaration], run: dangerous_callback },
    Check { ids: &["CA5390", "CA2100"], kinds: &[Kind::AssignmentExpression], run: assignments },
    Check { ids: &["CA5393"], kinds: &[Kind::MethodDeclaration], run: search_path },
    Check { ids: &["CA2356"], kinds: &[Kind::MethodDeclaration], run: web_method_data },
];

fn is_xml_reader<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> bool {
    ctx.project.base_chain(ty).any(|b| b.is_named("System.Xml", "XmlReader", 0))
}

fn is_data<'a>(ty: Ty<'a>) -> bool {
    let ty = ty.strip_nullable();
    ty.is_named("System.Data", "DataSet", 0) || ty.is_named("System.Data", "DataTable", 0)
}

pub fn receiver<'a>(call: Node<'a>) -> Option<Node<'a>> {
    call.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr).map(Node::unparen)
}

pub fn local_of<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<LocalRef<'a>> {
    ctx.model.local(e.unparen())
}

/// Which of the values, in source order, may still hold at `at`, and whether each one was set on every path.
pub fn possible_values<'a>(values: Vec<Node<'a>>, at: Node<'a>) -> Vec<(Node<'a>, bool)> {
    let mut found: Vec<(Node<'a>, bool)> = Vec::new();
    for v in values {
        let block = v.ancestors().find(|a| a.is_any(&[Kind::Block, Kind::IfStatement, Kind::SwitchSection, Kind::GlobalStatement]));
        let certain = block.is_none_or(|b| b.contains(at));
        if certain {
            found.clear();
        }
        found.push((v, certain));
    }
    found
}

/// What an argument may be: itself, or the values of a variable.
fn argument_values<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Vec<Node<'a>> {
    let Some(local) = local_of(ctx, e).filter(|l| !l.is_parameter()) else { return vec![e] };
    let assigned = ctx
        .model
        .nodes()
        .filter(|(n, i)| i.sym == Sym::Local(local) && n.start() < e.start())
        .filter_map(|(n, _)| n.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.op() == "=" && p.left() == Some(n)).and_then(Node::right));
    let mut all: Vec<Node<'a>> = local.decl.child(Field::Value).into_iter().chain(assigned).collect();
    all.sort_by_key(|n| n.start());
    possible_values(all, e).into_iter().map(|(v, _)| v).collect()
}

/// Whether the type is a data set, or serializes one along with it.
fn holds_data<'a>(ty: Ty<'a>, depth: u8) -> bool {
    is_data(ty)
        || depth > 0
            && ty
                .def()
                .filter(|d| d.is_source())
                .is_some_and(|d| d.members().all.iter().any(|m| !m.is_static() && (m.is_field() || m.is_property()) && holds_data(m.ty, depth - 1)))
}

/// What was stored in a property of the variable, in source order, up to the node.
pub fn stored<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>, property: &str, before: Node<'a>) -> Vec<Node<'a>> {
    let initial = local.decl.child(Field::Value).and_then(|v| v.child(Field::Initializer)).into_iter().flat_map(|i| i.find_all(Kind::AssignmentExpression));
    let mut found: Vec<Node<'a>> = initial.filter(|a| a.left().is_some_and(|l| l.text() == property)).filter_map(Node::right).collect();
    let mut later: Vec<Node<'a>> = ctx
        .model
        .nodes()
        .filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n.start() < before.start())
        .filter_map(|(n, _)| n.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(n) && p.name().is_some_and(|m| m.text() == property)))
        .filter_map(|p| p.parent().filter(|a| a.is(Kind::AssignmentExpression) && a.left() == Some(p)))
        .filter_map(Node::right)
        .collect();
    later.sort_by_key(|n| n.start());
    found.extend(later);
    found
}

fn web_method_data<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.attribute("WebMethodAttribute").is_none() && m.attribute("OperationContractAttribute").is_none() {
        return;
    }
    if m.params.iter().any(|p| holds_data(p.ty, 3)) {
        ctx.report("CA2356", node.name().unwrap_or(node), "A web method parameter can carry a `DataSet` or `DataTable`");
    }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.container.is_source() && !m.container.is_named("System.Security.Cryptography", "SymmetricAlgorithm") {
        return;
    }
    let owner = (m.container.namespace, m.container.name);
    let first = node.args().next().and_then(Node::expr);
    match (owner, m.name) {
        (("System.Runtime.Serialization.Formatters.Binary", "BinaryFormatter"), "Deserialize") => {
            ctx.report("CA2300", node, "Reading untrusted data with `BinaryFormatter` can run any code");
            let local = receiver(node).and_then(|r| local_of(ctx, r)).filter(|l| l.decl.child(Field::Value).is_some_and(|v| v.is_any(CREATIONS)));
            if receiver(node).is_some_and(|r| r.is_any(CREATIONS) && r.child(Field::Initializer).is_none()) {
                ctx.report("CA2301", node, "Without a binder every type is allowed");
                let cast = node.outer_paren().parent().filter(|p| p.is(Kind::CastExpression));
                if let Some(cast) = cast.filter(|c| holds_data(ctx.model.ty(*c), 3)) {
                    ctx.report("CA2354", cast, "Untrusted data can make the data set in this type create objects of its choice");
                }
            }
            let Some(local) = local else { return };
            match stored(ctx, local, "Binder", node).last() {
                Some(b) if b.unparen().is_any(CREATIONS) => {}
                Some(b) if ctx.model.constant(*b) != Some(&Const::Null) => {
                    ctx.report("CA2302", node, "The binder may be missing here, which leaves every type allowed")
                }
                _ => ctx.report("CA2301", node, "Without a binder every type is allowed"),
            }
        }
        (("System.Data", "DataTable"), "ReadXml") => ctx.report("CA2350", node, "Untrusted XML can make a `DataTable` create objects of its choice"),
        (("System.Data", "DataSet"), "ReadXml" | "ReadXmlSchema") => {
            if m.name == "ReadXml" {
                ctx.report("CA2351", node, "Untrusted XML can make a `DataSet` create objects of its choice");
                let generated = node
                    .ancestors()
                    .find(|a| a.is(Kind::MethodDeclaration))
                    .and_then(|d| ctx.model.member_at(d))
                    .filter(|d| d.name == "ReadXmlSerializable" && d.attribute("DebuggerNonUserCodeAttribute").is_some())
                    .is_some_and(|d| d.container.attribute("DesignerCategoryAttribute").is_some());
                if generated {
                    ctx.report("CA2361", node, "This generated `ReadXml` reads XML that may be untrusted");
                }
            }
            if !first.is_some_and(|e| is_xml_reader(ctx, ctx.model.ty(e))) {
                ctx.report("CA5366", node, "Pass an `XmlReader`, which can refuse document type definitions");
            }
        }
        (("System.Xml.Xsl", "XslCompiledTransform"), "Load") => {
            let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
            let [_, settings, resolver] = args[..] else { return };
            let trusted = settings.unparen().is(Kind::MemberAccessExpression) && settings.unparen().name().is_some_and(|n| n.text() == "TrustedXslt");
            if trusted && ctx.model.constant(resolver) != Some(&Const::Null) {
                ctx.report("CA3076", node, "Trusted settings with a resolver let the stylesheet run scripts and read files");
            }
        }
        (("System", "AppContext"), "SetSwitch") => {
            let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
            let [name, value] = args[..] else { return };
            if ctx.model.constant(value) != Some(&Const::Bool(true)) {
                return;
            }
            match ctx.model.constant(name).and_then(Const::as_str) {
                Some("Switch.System.Net.DontEnableSchUseStrongCrypto") => ctx.report("CA5361", node, "This switch turns strong TLS versions off"),
                Some(
                    "Switch.System.ServiceModel.DisableUsingServicePointManagerSecurityProtocols"
                    | "Switch.System.ServiceModel.DontEnableSystemDefaultTlsVersions",
                ) => {
                    ctx.report("CA5378", node, "This switch limits the program to outdated TLS versions");
                }
                _ => {}
            }
        }
        (("System.Xml.Serialization", "XmlSerializer"), "Deserialize") if !first.is_some_and(|e| is_xml_reader(ctx, ctx.model.ty(e))) => {
            ctx.report("CA5369", node, "Pass an `XmlReader`, which can refuse document type definitions");
        }
        (("System.Xml.Schema", "XmlSchema"), "Read") if !first.is_some_and(|e| is_xml_reader(ctx, ctx.model.ty(e))) => {
            ctx.report("CA5371", node, "Pass an `XmlReader`, which can refuse document type definitions");
        }
        (("System.Security.Cryptography", "Rfc2898DeriveBytes" | "PasswordDeriveBytes"), "CryptDeriveKey") => {
            ctx.report("CA5373", node, "This way of deriving a key is outdated; use `Rfc2898DeriveBytes.Pbkdf2`");
        }
        (("System.Security.Cryptography.X509Certificates", "X509Store"), "Add") => {
            let creation = receiver(node).and_then(|r| local_of(ctx, r)).and_then(|l| l.decl.child(Field::Value)).filter(|v| v.is_any(CREATIONS));
            let Some(store) = creation.and_then(|c| c.args().next()).and_then(Node::expr) else { return };
            let is_root = |a: &Node<'a>| {
                a.unparen().text().ends_with("StoreName.Root") || ctx.model.constant(*a).and_then(Const::as_str).is_some_and(|s| s.eq_ignore_ascii_case("root"))
            };
            let stores = argument_values(ctx, store);
            if stores.iter().all(is_root) {
                ctx.report("CA5380", node, "Everyone who trusts this machine now trusts the certificate");
            } else if stores.iter().any(is_root) {
                ctx.report("CA5381", node, "On some paths this trusts the certificate for the whole machine");
            }
        }
        (("System.Security.Cryptography", "Rfc2898DeriveBytes"), "GetBytes") => {
            let Some(local) = receiver(node).and_then(|r| local_of(ctx, r)) else { return };
            let Some(creation) = local.decl.child(Field::Value).filter(|v| v.is_any(CREATIONS)) else { return };
            let Some(made) = ctx.model.call(creation) else { return };
            let given = creation.args().enumerate().find(|(i, a)| {
                let name = a.name().map(Node::text).or_else(|| made.param_for(*i).map(|p| p.name));
                name == Some("iterations")
            });
            if !stored(ctx, local, "IterationCount", node).is_empty() {
                return;
            }
            // The default is 1000.
            let values = given.and_then(|(_, a)| a.expr()).map(|e| argument_values(ctx, e)).unwrap_or_default();
            let low = |v: &Node<'a>| ctx.model.constant(*v).and_then(Const::as_int).is_some_and(|n| n < 100_000);
            if values.iter().all(low) {
                ctx.report("CA5387", node, "Use at least 100,000 iterations to slow down guessing");
            } else if values.iter().any(low) {
                ctx.report("CA5388", node, "On some paths this uses fewer than 100,000 iterations");
            }
        }
        (("System.IO.Compression", "ZipFileExtensions"), "ExtractToFile") => archive_path(ctx, node),
        (("System.IO", "File"), "Open" | "OpenWrite" | "Create") => archive_path(ctx, node),
        (("System.Security.Cryptography", _), "CreateEncryptor") => {
            let chosen = receiver(node).and_then(|r| local_of(ctx, r)).is_some_and(|l| !stored(ctx, l, "IV", node).is_empty());
            if node.args().count() == 2 || chosen {
                ctx.report("CA5401", node, "A chosen initialization vector may repeat; keep the generated one");
            }
            if node.args().nth(1).and_then(Node::expr).is_some_and(|iv| iv.is(Kind::Identifier)) {
                ctx.report("CA5402", node, "This initialization vector may repeat; keep the generated one");
            }
        }
        _ => {}
    }
}

/// The name of an archive entry used as the path of a new file.
fn archive_path<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let raw = node.args().take(2).filter_map(Node::expr).flat_map(Node::walk).any(|n| {
        n.is(Kind::MemberAccessExpression)
            && ctx.model.member(n).is_some_and(|m| m.name == "FullName" && m.container.is_named("System.IO.Compression", "ZipArchiveEntry"))
    });
    if raw {
        ctx.report("CA5389", node, "The archive decides this path and may point outside the target folder");
    }
}

fn creations<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let first = node.args().next().and_then(Node::expr);
    let Some(d) = ty.def() else { return };
    let json = d.namespace == "Newtonsoft.Json" && matches!(d.name, "JsonSerializerSettings" | "JsonSerializer");
    let cookie = d.namespace == "Microsoft.AspNetCore.Http" && d.name == "CookieOptions";
    if d.is_source() && !(json || cookie) {
        return;
    }
    let query = ctx.model.call(node).and_then(|m| m.params.first()).is_some_and(|p| matches!(p.name, "cmdText" | "selectCommandText"));
    if query && first.is_some_and(|e| !is_settled(ctx, e)) {
        ctx.report("CA2100", node, "Make sure that no user input ends up in this query; use parameters");
    }
    match (d.namespace, d.name) {
        ("Microsoft.AspNetCore.Http", "CookieOptions") => {
            if let Some(init) = node.walk().find(|n| n.is(Kind::InitializerExpression)) {
                let insecure = init.walk().any(|n| {
                    n.is(Kind::AssignmentExpression)
                        && n.parent_kind() == Kind::InitializerExpression
                        && n.left().is_some_and(|l| l.text().trim() == "Secure")
                        && n.right().is_some_and(|r| ctx.model.constant(r) == Some(&Const::Bool(false)))
                });
                if insecure {
                    ctx.report("CA5383", node, "Cookies should be marked `Secure`");
                }
            }
        }
        ("Newtonsoft.Json", "JsonSerializerSettings" | "JsonSerializer") => {
            let id = if d.name == "JsonSerializerSettings" { "CA2328" } else { "CA2330" };
            if let Some(init) = node.walk().find(|n| n.is(Kind::InitializerExpression)) {
                let mut insecure = false;
                let mut binder = false;
                for assign in init.walk().filter(|n| n.is(Kind::AssignmentExpression) && n.parent_kind() == Kind::InitializerExpression) {
                    let Some(left) = assign.left() else { continue };
                    match left.text().trim() {
                        "SerializationBinder" => binder = true,
                        "TypeNameHandling" => {
                            let none = assign.right().is_some_and(|r| {
                                r.is(Kind::MemberAccessExpression) && r.name().is_some_and(|n| n.text() == "None")
                                    || ctx.model.constant(r).and_then(Const::as_int) == Some(0)
                            });
                            insecure = !none;
                        }
                        _ => {}
                    }
                }
                if insecure && !binder {
                    ctx.report(id, node, "Deserializing type names without a binder lets data choose any type");
                }
            }
        }
        ("System.IO", "FileStream") => archive_path(ctx, node),
        ("System.Xml.Xsl", "XslTransform") => ctx.report("CA5374", node, "Use `XslCompiledTransform`, which can be told not to read other files"),
        ("System.Runtime.Serialization", "DataContractSerializer")
        | ("System.Xml.Serialization", "XmlSerializer")
        | ("System.Runtime.Serialization.Json", "DataContractJsonSerializer") => {
            let data = first.map(Node::unparen).filter(|e| e.is(Kind::TypeofExpression) && e.ty().is_some_and(|t| holds_data(ctx.model.ty(t), 3)));
            if let Some(e) = data {
                ctx.report("CA2355", e, "Untrusted data can make this type create objects of its choice");
            }
        }
        ("System.Xml", "XmlValidatingReader") if !first.is_some_and(|e| is_xml_reader(ctx, ctx.model.ty(e))) => {
            ctx.report("CA5370", node, "Pass an `XmlReader`, which can refuse document type definitions");
        }
        ("System.Xml.XPath", "XPathDocument") if !first.is_some_and(|e| is_xml_reader(ctx, ctx.model.ty(e))) => {
            ctx.report("CA5372", node, "Pass an `XmlReader`, which can refuse document type definitions");
        }
        ("System.Security.Cryptography", "Rfc2898DeriveBytes") => {
            let algorithm = node.args().filter_map(Node::expr).find(|e| ctx.model.ty(*e).is_named("System.Security.Cryptography", "HashAlgorithmName", 0));
            let weak = algorithm.is_none_or(|a| a.unparen().name().is_some_and(|n| matches!(n.text(), "SHA1" | "MD5")));
            if weak {
                ctx.report("CA5379", node, "Choose SHA256 or stronger for the key derivation");
            }
        }
        ("System.Security.Cryptography", "RSACryptoServiceProvider" | "RSACng" | "RSAOpenSsl") => {
            if first.and_then(|e| ctx.model.constant(e)).and_then(Const::as_int).is_some_and(|n| n < 2048) {
                ctx.report("CA5385", node, "RSA keys need at least 2048 bits");
            }
        }
        _ => {}
    }
}

fn serialized_members<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if m.is_static() || !(m.is_field() || m.is_property()) {
        return;
    }
    let owner = m.container;
    let serializable = owner.attribute("SerializableAttribute").is_some();
    if serializable && m.is_field() && m.ty.is_pointer() {
        ctx.report("CA5367", name, "A deserialized pointer refers to memory of the sender's choice");
    }
    if !is_data(m.ty) || m.attribute("NonSerializedAttribute").is_some() {
        return;
    }
    if serializable {
        let id = if owner.attribute("DesignerCategoryAttribute").is_some() { "CA2362" } else { "CA2352" };
        ctx.report(id, if m.is_property() { node } else { name }, "Untrusted data can make this type create objects of its choice");
        return;
    }
    let xml = |x: &cslint_lint::semantic::symbol::Attr<'a>| {
        x.ty.def().is_some_and(|d| d.namespace == "System.Xml.Serialization" || matches!(d.name, "DataContractAttribute" | "DataMemberAttribute"))
    };
    if owner.attributes().iter().any(xml) || m.attributes().iter().any(xml) {
        let whole = if node.is(Kind::VariableDeclarator) { node.parent().and_then(Node::parent).unwrap_or(node) } else { node };
        ctx.report("CA2353", whole, "Untrusted data can make this type create objects of its choice");
    }
}

fn weak_values<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let Some(d) = ty.def().filter(|d| d.is_enum() && !d.is_source()) else { return };
    let Some(value) = ctx.model.constant(node).and_then(Const::as_int) else { return };
    let named = node.is(Kind::MemberAccessExpression);
    let name = node.name().map_or("", Node::text);
    match (d.namespace, d.name) {
        ("System.Security.Cryptography", "CipherMode") if matches!(name, "ECB" | "OFB" | "CFB") => {
            ctx.report("CA5358", node, format!("`{name}` reveals patterns or lacks integrity; prefer CBC with authentication, or GCM"));
        }
        // SSL 3 is 48, TLS 1.0 is 192 and TLS 1.1 is 768.
        ("System.Net", "SecurityProtocolType") if value & (48 | 192 | 768) != 0 => {
            ctx.report("CA5364", node, "This protocol version is no longer safe");
        }
        ("System.Net", "SecurityProtocolType") if named && matches!(name, "Tls12" | "Tls13") => {
            ctx.report("CA5386", node, "Let the operating system choose the version, which keeps up with new ones");
        }
        ("System.Security.Authentication", "SslProtocols") if value & (12 | 48 | 192 | 768) != 0 => {
            ctx.report("CA5397", node, "This protocol version is no longer safe");
        }
        ("System.Security.Authentication", "SslProtocols") if named && matches!(name, "Tls12" | "Tls13") => {
            ctx.report("CA5398", node, "Let the operating system choose the version, which keeps up with new ones");
        }
        _ => {}
    }
}

/// The only value a function body can return.
pub fn single_result<'a>(body: Node<'a>) -> Option<Node<'a>> {
    if !body.is(Kind::Block) {
        return Some(body);
    }
    let statements: Vec<Node<'a>> = body.named().collect();
    match statements[..] {
        [only] if only.is(Kind::ReturnStatement) => only.expr(),
        _ => None,
    }
}

fn accepting_callback<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.converted(node).is_named("System.Net.Security", "RemoteCertificateValidationCallback", 0) {
        return;
    }
    if node.body().and_then(single_result).and_then(|e| ctx.model.constant(e)) == Some(&Const::Bool(true)) {
        ctx.report("CA5359", node, "This accepts every certificate, so the connection proves nothing");
    }
}

/// Calls that damage the machine when an attacker chooses their arguments.
fn is_dangerous<'a>(m: MemberRef<'a>) -> bool {
    match (m.container.namespace, m.container.name) {
        ("System.IO", "File") => {
            matches!(m.name, "Copy" | "Create" | "Delete" | "Move" | "Replace") || m.name.starts_with("Write") || m.name.starts_with("Append")
        }
        ("System.IO", "Directory") => matches!(m.name, "Delete" | "Move" | "CreateDirectory"),
        ("System.IO", "FileInfo" | "DirectoryInfo" | "FileSystemInfo") => matches!(m.name, "Delete" | "MoveTo" | "CopyTo" | "Create"),
        ("System.Reflection", "Assembly") => m.name.starts_with("Load") || m.name.starts_with("UnsafeLoad"),
        _ => false,
    }
}

fn dangerous_callback<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.enclosing_type(node), node.name()) else { return };
    if t.attribute("SerializableAttribute").is_none() {
        return;
    }
    let attributed = || {
        let called = ["OnDeserializedAttribute", "OnDeserializingAttribute"];
        ctx.model.member_at(node).is_some_and(|m| called.iter().any(|a| m.attribute(a).is_some()))
    };
    let implements = |interface: &str| t.interfaces().iter().any(|i| i.def().is_some_and(|d| d.name == interface));
    let runs = node.is(Kind::DestructorDeclaration)
        || name.text() == "OnDeserialization" && implements("IDeserializationCallback")
        || name.text() == "Dispose" && implements("IDisposable")
        || attributed();
    if runs && node.walk().any(|n| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(is_dangerous)) {
        ctx.report("CA5360", name, "Deserializing the object runs this, with data the sender chose");
    }
}

/// The text is a constant, or a variable that starts as one.
fn is_settled<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> bool {
    let fixed = |e: Node<'a>| ctx.model.constant(e).is_some();
    fixed(e) || local_of(ctx, e).is_some_and(|l| l.decl.child(Field::Value).is_some_and(fixed) && !l.is_parameter())
}

fn assignments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(m) = ctx.model.member(left).filter(|m| m.kind == MemberKind::Property) else { return };
    let within = |namespace: &str, name: &str| ctx.project.base_chain(m.container.self_ty()).any(|b| b.is_named(namespace, name, 0));
    if m.name == "Key" && within("System.Security.Cryptography", "SymmetricAlgorithm") {
        let written = right.walk().any(|n| {
            let Some(c) = ctx.model.call(n).filter(|_| n.is(Kind::InvocationExpression)) else { return false };
            let decodes =
                c.name == "GetBytes" && c.container.namespace == "System.Text" || c.name.starts_with("From") && c.container.is_named("System", "Convert");
            decodes && n.args().next().and_then(Node::expr).is_some_and(|a| ctx.model.constant(a).is_some())
        });
        if written {
            ctx.report("CA5390", node, "Everyone with the program has this key");
        }
    }
    if m.name == "CommandText" && within("System.Data.Common", "DbCommand") {
        if !is_settled(ctx, right) && ctx.model.ty(right).is(Special::String) {
            ctx.report("CA2100", node, "Make sure that no user input ends up in this query; use parameters");
        }
    }
}

fn search_path<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let paths = m.attribute("DefaultDllImportSearchPathsAttribute").and_then(|a| a.const_arg(0)).and_then(Const::as_int);
    // `AssemblyDirectory`, `UseDllDirectoryForDependencies`, `ApplicationDirectory`, `UserDirectories` or none at all.
    if paths.is_some_and(|p| p == 0 || p & (0x2 | 0x100 | 0x200 | 0x400) != 0) {
        ctx.report("CA5393", name, "Someone else may be able to put a library into this folder");
    }
}
