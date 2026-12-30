//! Things that are declared or imported but not used.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{Access as SymAccess, Attr, Const, Flags, MemberKind, MemberRef};
use cslint_lint::semantic::world::{Project, UsingTarget};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, insert};
use cslint_rules_base::statements::whole_lines;
use rustc_hash::{FxHashMap, FxHashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["CS0168", "CS0219", "UnusedVariable", "UnusedVariable.Compiler", "NotAccessedVariable", "NotAccessedVariable.Compiler"],
        kinds: &[Kind::CompilationUnit],
        run: variables,
    },
    Check { ids: &["CS8321"], kinds: &[Kind::CompilationUnit], run: local_functions },
    Check { ids: &["CS0164"], kinds: &[Kind::LabeledStatement], run: labels },
    Check { ids: &["RedundantUsingDirective", "RedundantUsingDirective.Global", "CS8019", "IDE0005", "CS8933"], kinds: &[Kind::CompilationUnit], run: usings },
    Check { ids: &["CS0105"], kinds: &[Kind::CompilationUnit], run: duplicate_usings },
    Check {
        ids: &["LocalizableElement"],
        kinds: &[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression, Kind::AssignmentExpression],
        run: localizable_element,
    },
    Check {
        ids: &["InheritdocConsiderUsage"],
        kinds: &[Kind::ConstructorDeclaration, Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration, Kind::EventDeclaration],
        run: inheritdoc_consider_usage,
    },
    Check {
        ids: &["InternalOrPrivateMemberNotDocumented"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::RecordDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::DelegateDeclaration,
            Kind::ConstructorDeclaration,
            Kind::MethodDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::EventDeclaration,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::VariableDeclarator,
        ],
        run: internal_private_documented,
    },
];

/// The name already says that nothing reads the variable: `_`, `dummy`, `unused1`.
fn named_unused(name: &str) -> bool {
    name == "dummy" || name.chars().all(|c| c == '_') || name.strip_prefix("unused").is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
}

/// Every use of the variable passes it as an `out` argument.
fn writes_only_through_out<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> bool {
    let mut uses = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !local.decl.contains(*n));
    uses.all(|(n, _)| n.outer_paren().parent().is_some_and(|p| p.is(Kind::Argument) && p.has_modifier("out")))
}

/// A write whose old and new value nobody looks at: `x = ...;`, `x++;` or `out x`.
fn is_pure_write<'a>(node: Node<'a>) -> bool {
    match access_of(node) {
        Access::Write if node.parent_kind() == Kind::Argument => true,
        Access::Write | Access::ReadWrite => node.parent().is_some_and(|p| p.parent_kind() == Kind::ExpressionStatement),
        _ => false,
    }
}

/// Removes a variable together with the constants assigned to it.
fn without_variable<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> Vec<cslint_lint::Edit> {
    let declaration = local.decl.parent().filter(|d| d.find_all(Kind::VariableDeclarator).count() == 1).and_then(Node::parent);
    let own = |s: Option<Node<'a>>, kind: Kind| s.filter(|s| s.is(kind) && s.parent_kind() == Kind::Block);
    let Some(declaration) = own(declaration, Kind::LocalDeclarationStatement) else { return vec![] };
    let mentions = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != local.decl.name());
    let statements: Option<Vec<Node<'a>>> = mentions.map(|(n, _)| own(n.parent().and_then(Node::parent), Kind::ExpressionStatement)).collect();
    statements.map_or(vec![], |all| all.into_iter().chain([declaration]).map(|s| delete(whole_lines(s))).collect())
}

/// Turns every write to an unused local into a discard.
fn discard_variable<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> Vec<cslint_lint::Edit> {
    let Some(declaration) = local
        .decl
        .parent()
        .filter(|d| d.find_all(Kind::VariableDeclarator).count() == 1)
        .and_then(Node::parent)
        .filter(|s| s.is(Kind::LocalDeclarationStatement) && s.find(Kind::AttributeList).is_none() && !s.has_modifier("using") && !s.has_modifier("ref"))
    else {
        return vec![];
    };
    let mut edits = Vec::new();
    match local.decl.child(Field::Value) {
        Some(value) => {
            let Some(edit) = cslint_rules_base::edits::discard(ctx, declaration, value) else { return vec![] };
            edits.push(edit);
        }
        None => edits.push(delete(whole_lines(declaration))),
    }
    for (n, _) in ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != local.decl.name()) {
        let Some(statement) = n.parent().and_then(Node::parent).filter(|p| p.is(Kind::ExpressionStatement)) else { return vec![] };
        let Some(expr) = statement.expr() else { return vec![] };
        if expr.is(Kind::AssignmentExpression) && expr.op() == "=" {
            let Some(right) = expr.right() else { return vec![] };
            let Some(edit) = cslint_rules_base::edits::discard(ctx, statement, right) else { return vec![] };
            edits.push(edit);
        } else if expr.is_any(&[Kind::PostfixUnaryExpression, Kind::PrefixUnaryExpression]) && matches!(expr.op(), "++" | "--") {
            edits.push(delete(whole_lines(statement)));
        } else {
            return vec![];
        }
    }
    edits
}

fn variables<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut writes: FxHashMap<LocalRef<'a>, usize> = FxHashMap::default();
    let mut reads: FxHashSet<LocalRef<'a>> = FxHashSet::default();
    for (node, info) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier)) {
        if let Sym::Local(l) = info.sym {
            if is_pure_write(node) {
                *writes.entry(l).or_default() += 1;
            } else {
                reads.insert(l);
            }
        }
    }
    let mut unused: Vec<LocalRef<'a>> = ctx
        .model
        .locals()
        .filter(|l| {
            matches!(
                l.kind,
                LocalKind::Local
                    | LocalKind::Const
                    | LocalKind::Pattern
                    | LocalKind::Deconstruction
                    | LocalKind::Foreach
                    | LocalKind::Using
                    | LocalKind::Out
                    | LocalKind::Catch
            ) && !reads.contains(l)
                && !l.decl.has_error()
        })
        .collect();
    unused.sort_by_key(|l| l.decl.id());
    for local in unused {
        let named = matches!(local.kind, LocalKind::Pattern | LocalKind::Deconstruction);
        if named {
            // `_` can take the name's place.
            let at = local.decl.name().unwrap_or(local.decl);
            if !writes.contains_key(&local) && at.is(Kind::Identifier) && !named_unused(local.name) {
                let edits = vec![cslint_lint::replace(at, "_")];
                ctx.report_fix("UnusedVariable", at, format!("The value of `{}` is never used", local.name), Safety::Safe, edits);
            }
            continue;
        }
        let Some(name) = local.decl.name().or(Some(local.decl).filter(|d| d.is(Kind::Identifier))) else { continue };
        if local.kind == LocalKind::Catch {
            for id in ["CS0168", "UnusedVariable.Compiler"] {
                let edits = name.prev_leaf().filter(|p| p.end() < name.start()).map(|p| delete(p.end()..name.end())).into_iter().collect();
                ctx.report_fix(id, name, format!("`{}` is never used", local.name), Safety::Safe, edits);
            }
            continue;
        }
        if matches!(local.kind, LocalKind::Foreach | LocalKind::Using | LocalKind::Out) {
            // `using var x = …;` needs its name.
            let needed = local.decl.parent().is_some_and(|d| d.parent().is_some_and(|s| s.is(Kind::LocalDeclarationStatement)));
            if !writes.contains_key(&local) && !named_unused(local.name) && !(needed && local.kind == LocalKind::Using) {
                let edits = if local.kind == LocalKind::Out { vec![cslint_lint::replace(name, "_")] } else { vec![] };
                ctx.report_fix("UnusedVariable", name, format!("The value of `{}` is never used", local.name), Safety::Safe, edits);
            }
            continue;
        }
        let value = local.decl.child(Field::Value);
        let written = writes.contains_key(&local);
        if value.is_none() && !written {
            let statement = local.decl.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement));
            let alone = statement.is_some_and(|s| s.descendants().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1);
            let edits = statement.filter(|_| alone).map(|s| delete(whole_lines(s))).into_iter().collect::<Vec<_>>();
            for id in ["CS0168", "UnusedVariable.Compiler"] {
                ctx.report_fix(id, name, format!("`{}` is never used", local.name), Safety::Safe, edits.clone());
            }
            continue;
        }
        // The compiler stays quiet unless every assigned value is a constant.
        let converts = local.ty.is_value_type() && local.ty.special().keyword().is_none() && !local.ty.is_enum() && local.ty.nullable_underlying().is_none();
        let constant = |e: Node<'a>| {
            let plain = e.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])
                && converts
                && e.args().next().is_none()
                && e.child(Field::Initializer).is_none()
                && ctx.model.call(e).is_none_or(|m| m.decl.is_none() && m.container.is_source());
            ctx.model.constant(e).is_some() && !converts || e.is(Kind::DefaultExpression) || plain
        };
        let assigned = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && is_pure_write(*n)).map(|(n, _)| n.parent().and_then(Node::right));
        if !local.ty.is_pointer()
            && !matches!(local.ty.kind, cslint_lint::semantic::ty::TyKind::FnPointer(_))
            && value.is_none_or(constant)
            && assigned.into_iter().all(|v| v.is_some_and(constant))
        {
            let edits = without_variable(ctx, local);
            for id in ["CS0219", "NotAccessedVariable.Compiler"] {
                ctx.report_fix(id, name, format!("`{}` is assigned but never read", local.name), Safety::Safe, edits.clone());
            }
        } else if value.is_none() && writes_only_through_out(ctx, local) {
            // `NotAccessedOutParameterVariable`.
        } else if written {
            let edits = discard_variable(ctx, local);
            ctx.report_fix("NotAccessedVariable", name, format!("`{}` is assigned but never read", local.name), Safety::Suggestion, edits);
        } else if !named_unused(local.name) {
            ctx.report("UnusedVariable", name, format!("The value of `{}` is never used", local.name));
        }
    }
}

fn local_functions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let used: FxHashSet<_> = ctx
        .model
        .nodes()
        .filter_map(|(n, i)| Some((n, i.sym.member()?)))
        // Recursion alone does not count as a use.
        .filter(|(n, m)| m.decl.is_some_and(|d| d.is(Kind::LocalFunctionStatement) && !d.contains(*n)))
        .map(|(_, m)| m)
        .collect();
    for f in node.descendants().filter(|n| n.is(Kind::LocalFunctionStatement)) {
        if let (Some(m), Some(name)) = (ctx.model.member_at(f), f.name()) {
            if !used.contains(&m) {
                ctx.report_fix("CS8321", name, format!("Local function `{}` is never called", m.name), Safety::Suggestion, vec![delete(whole_lines(f))]);
            }
        }
    }
}

fn labels<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let Some(function) = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::CompilationUnit)) else {
        return;
    };
    let used = function
        .descendants()
        .any(|n| n.is_any(&[Kind::GotoStatement, Kind::BreakStatement, Kind::ContinueStatement]) && n.name().is_some_and(|l| l.text() == name.text()));
    if !used {
        let end = node.body().map_or(node.end(), Node::start);
        ctx.report_fix("CS0164", name, format!("Nothing jumps to `{}`", name.text()), Safety::Safe, vec![delete(name.start()..end)]);
    }
}

fn usings<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // Unresolved names or crefs could come from any import, so stay silent when the file has some.
    let unresolved = ctx.model.nodes().any(|(n, i)| {
        i.sym == Sym::None
            && i.ty.is_error()
            && n.is_any(&[Kind::Identifier, Kind::GenericName])
            && !n.parent().is_some_and(|p| p.is(Kind::Argument) && p.name() == Some(n))
    });
    // Imports repeated by a global using are redundant whatever the file contains.
    let global =
        |ns: &str| ctx.project.global_usings.get().into_iter().flatten().any(|u| u.alias.is_none() && matches!(u.target, UsingTarget::Namespace(n) if n == ns));
    let docs: Vec<&str> = node.file().comments.iter().filter(|c| c.doc).map(|c| node.file().slice(c.start..c.end)).filter(|t| t.contains("cref=")).collect();
    let attributes: Vec<String> = node
        .file()
        .root()
        .walk()
        .filter(|n| n.is(Kind::Attribute))
        .filter_map(|a| {
            a.name().map(|n| {
                let name = n.text();
                let simple = name.rsplit('.').next().unwrap_or(name);
                if simple.ends_with("Attribute") { simple.to_string() } else { format!("{simple}Attribute") }
            })
        })
        .collect();
    let mentions_word = |text: &str, word: &str| {
        text.match_indices(word).any(|(i, _)| {
            let before = text[..i].chars().next_back();
            let after = text[i + word.len()..].chars().next();
            let ident = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !ident(before) && !ident(after)
        })
    };
    let mentioned = |ns: &str| {
        ctx.project.namespace(ns).is_some_and(|n| {
            docs.iter().any(|d| n.types.keys().any(|t| mentions_word(d, t))) || attributes.iter().any(|a| n.types.keys().any(|t| *t == a.as_str()))
        })
    };
    let mut found = Vec::new();
    for scope in ctx.project.scopes_of(node.file()) {
        for u in scope.usings.get().into_iter().flatten() {
            let idle = !unresolved && !u.is_used();
            let unused = match u.target {
                UsingTarget::Namespace(ns) => u.alias.is_none() && global(ns) || idle && !mentioned(ns),
                UsingTarget::Type(_) => !u.is_used() && docs.is_empty(),
                UsingTarget::Unresolved => false,
            };
            found.extend(u.node.filter(|_| unused));
        }
    }
    for u in ctx.project.global_usings.get().into_iter().flatten() {
        let Some(n) = u.node.filter(|n| std::ptr::eq(n.file(), node.file())) else { continue };
        let unused = match u.target {
            UsingTarget::Namespace(ns) => u.alias.is_none() && !u.is_used() && !mentioned(ns) && docs.is_empty(),
            UsingTarget::Type(_) => !u.is_used() && docs.is_empty(),
            UsingTarget::Unresolved => false,
        };
        if unused && !found.contains(&n) {
            found.push(n);
        }
    }
    for u in found {
        let repeated_global = u.name().is_none()
            && !u.has(Kind::KwStatic)
            && u.ty().is_some_and(|t| {
                let name: String = t.leaves().map(Node::text).collect();
                let name = name.strip_prefix("global::").unwrap_or(&name);
                ctx.project.global_usings.get().into_iter().flatten().any(|g| {
                    g.node.is_some_and(|n| std::ptr::eq(n.file(), node.file()))
                        && g.alias.is_none()
                        && matches!(g.target, UsingTarget::Namespace(ns) if ns == name)
                })
            });
        let ids: &[&str] = if u.has(Kind::KwGlobal) {
            &["RedundantUsingDirective.Global"]
        } else if repeated_global {
            &["RedundantUsingDirective", "CS8019", "IDE0005", "CS8933"]
        } else {
            &["RedundantUsingDirective", "CS8019", "IDE0005"]
        };
        let edits = if cslint_rules_base::edits::same_everywhere(ctx) { vec![delete(whole_lines(u))] } else { vec![] };
        for id in ids {
            ctx.report_fix(id, u, "Nothing in this file needs this import", Safety::Safe, edits.clone());
        }
    }
}

fn duplicate_usings<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut found = Vec::new();
    for scope in ctx.project.scopes_of(node.file()) {
        let mut seen: Vec<&str> = Vec::new();
        for u in scope.usings.get().into_iter().flatten().filter(|u| u.alias.is_none()) {
            if let (UsingTarget::Namespace(ns), Some(n)) = (u.target, u.node) {
                if seen.contains(&ns) { found.push((n, ns)) } else { seen.push(ns) }
            }
        }
    }
    for (n, ns) in found {
        ctx.report_fix("CS0105", n, format!("`{ns}` is already imported"), Safety::Safe, vec![delete(whole_lines(n))]);
    }
}

fn localizable_attr<'a>(attrs: &[Attr<'a>]) -> Option<bool> {
    let attr = attrs.iter().find(|a| a.is("LocalizableAttribute"))?;
    Some(attr.const_arg(0).and_then(Const::as_bool).unwrap_or(true))
}

fn localizable_member<'a>(m: MemberRef<'a>) -> Option<bool> {
    localizable_attr(m.attributes()).or_else(|| localizable_attr(m.container.attributes()))
}

fn external_localizable<'a>(m: MemberRef<'a>, param: &cslint_lint::semantic::symbol::Param<'a>) -> bool {
    if m.is_source() || !param.ty.is_string() {
        return false;
    }
    if m.container.is_named("System", "Console") {
        return true;
    }
    m.attribute("ConditionalAttribute").is_none() && matches!(param.name, "text" | "message" | "caption")
}

fn report_localizable_literal<'a>(ctx: &mut Ctx<'a, '_>, expr: Node<'a>) {
    let expr = expr.unparen();
    if !expr.is(Kind::StringLiteral) || expr.text().starts_with('@') || expr.text().starts_with('$') {
        return;
    }
    let Some(text) = ctx.model.constant(expr).and_then(Const::as_str) else { return };
    if text.is_empty() || !text.chars().any(char::is_alphabetic) {
        return;
    }
    ctx.report("LocalizableElement", expr, "Hard-coded text belongs in a resource");
}

fn has_resx(dir: &Path, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            if matches!(name.to_str(), Some("bin" | "obj" | ".git" | "node_modules")) {
                continue;
            }
            if has_resx(&path, depth + 1) {
                return true;
            }
        } else if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("resx")) {
            return true;
        }
    }
    false
}

fn project_localizable<'a>(project: &Project<'a>) -> bool {
    static CACHE: LazyLock<Mutex<FxHashMap<PathBuf, bool>>> = LazyLock::new(|| Mutex::new(FxHashMap::default()));
    let key = project.info.path.clone().unwrap_or_else(|| project.info.dir.clone());
    if let Some(value) = CACHE.lock().ok().and_then(|c| c.get(&key).copied()) {
        return value;
    }
    let explicit = project.info.properties.get("localizable").map(|v| v.trim().to_ascii_lowercase());
    let localizable = match explicit.as_deref() {
        Some("yes" | "true") => true,
        Some("no" | "false") => false,
        _ => has_resx(&project.info.dir, 0) || project.projects.iter().any(|p| has_resx(&p.info.dir, 0)),
    };
    if let Ok(mut c) = CACHE.lock() {
        c.insert(key, localizable);
    }
    localizable
}

fn localizable_element<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::AssignmentExpression) {
        if node.op() != "=" {
            return;
        }
        let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
        let Some(m) = ctx.model.member(left).filter(|m| m.is_property() || m.is_field()) else { return };
        if localizable_member(m) == Some(true) && project_localizable(ctx.project) {
            report_localizable_literal(ctx, right);
        }
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    let exception = ctx.project.is_exception(m.container.self_ty());
    for (i, arg) in node.args().enumerate() {
        let Some(expr) = arg.expr() else { continue };
        let param = arg.name().and_then(|n| m.params.iter().find(|p| p.name == n.text())).or_else(|| m.param_for(i));
        let Some(param) = param else { continue };
        let decided = match localizable_attr(param.attributes) {
            Some(value) => Some(value),
            None => localizable_member(m),
        };
        let localizable = match decided {
            Some(value) => value,
            None => !exception && external_localizable(m, param),
        };
        if localizable && project_localizable(ctx.project) {
            report_localizable_literal(ctx, expr);
        }
    }
}

/// The doc comment block directly before a declaration, if any.
fn doc_block<'a>(ctx: &Ctx<'a, '_>, decl: Node<'a>) -> Option<(u32, u32)> {
    if !std::ptr::eq(decl.file(), ctx.file) {
        return None;
    }
    let mut cursor = decl.start();
    let mut first = None;
    let mut last_end = None;
    for c in ctx.file.comments.iter().rev() {
        if c.end > cursor {
            continue;
        }
        let gap = &ctx.file.text[c.end as usize..cursor as usize];
        if !gap.trim().is_empty() || gap.matches('\n').count() > 1 {
            break;
        }
        if !c.doc {
            break;
        }
        first = Some(c.start);
        last_end.get_or_insert(c.end);
        cursor = c.start;
    }
    Some((first?, last_end?))
}

fn documented_member<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    if !m.is_source() {
        return true;
    }
    m.decl.is_some_and(|d| doc_block(ctx, d).is_some())
}

fn matching_base_constructors<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> Vec<MemberRef<'a>> {
    let mut out = Vec::new();
    let Some(base) = m.container.base() else { return out };
    for ty in ctx.project.base_chain(base) {
        let Some(d) = ty.def() else { continue };
        if d.is_named("System", "Object") {
            break;
        }
        for c in d.members().named(".ctor") {
            if c.params.len() != m.params.len() {
                continue;
            }
            let fits = c.params.iter().zip(m.params).all(|(base, own)| ctx.project.implicit(own.ty, None, base.ty).is_some());
            if fits && !out.contains(c) {
                out.push(*c);
            }
        }
    }
    out
}

fn inheritdoc_consider_usage<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.file.generated {
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    let Some((first, last)) = doc_block(ctx, node) else { return };
    let text = ctx.file.slice(first..last);
    if text.contains("<inheritdoc") {
        return;
    }
    let candidates: Vec<MemberRef<'a>> = if m.kind == MemberKind::Constructor {
        matching_base_constructors(ctx, m)
    } else {
        ctx.project.overridden(m).map(|f| f.member).into_iter().chain(ctx.project.implemented(m).into_iter().map(|f| f.member)).collect()
    };
    let documented: Vec<MemberRef<'a>> = candidates.into_iter().filter(|c| documented_member(ctx, c)).collect();
    if documented.is_empty() {
        return;
    }
    let Some(at) = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()) else { return };
    let line = ctx.file.line_col(first).0;
    let line_start = ctx.file.line_range(line).start;
    let alone = ctx.file.slice(line_start..first).trim().is_empty();
    let edits = if alone {
        let indent = ctx.file.indent_at(first);
        vec![insert(line_start, format!("{indent}/// <inheritdoc />{}", ctx.file.newline()))]
    } else {
        vec![]
    };
    ctx.report_fix("InheritdocConsiderUsage", at, "Use `<inheritdoc />` to inherit documentation from the base member", Safety::Suggestion, edits);
}

fn internal_or_private(access: SymAccess) -> bool {
    matches!(access, SymAccess::Private | SymAccess::ProtectedAndInternal | SymAccess::Internal)
}

fn documented_here<'a>(ctx: &Ctx<'a, '_>, decl: Node<'a>) -> bool {
    cslint_rules_base::compiler::has_doc_comment(ctx, decl)
}

fn internal_private_documented<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.documentation || ctx.file.generated {
        return;
    }
    let (at, decl, visible): (Node<'a>, Node<'a>, bool) = if node.is(Kind::VariableDeclarator) {
        let Some(parent) = node
            .parent()
            .filter(|p| p.is_any(&[Kind::FieldDeclaration, Kind::EventFieldDeclaration]))
            .or_else(|| node.parent().and_then(Node::parent).filter(|p| p.is_any(&[Kind::FieldDeclaration, Kind::EventFieldDeclaration])))
        else {
            return;
        };
        let Some(m) = ctx.model.member_at(node) else { return };
        if m.flags.has(Flags::SYNTHESIZED) {
            return;
        }
        let Some(name) = node.name() else { return };
        (name, parent, internal_or_private(m.access.min(m.container.effective_access())))
    } else if let Some(t) = ctx.model.type_at(node).filter(|_| node.kind().is_type_declaration()) {
        if !t.is_source() {
            return;
        }
        let documented = t.decls.get().is_some_and(|ds| ds.iter().any(|d| std::ptr::eq(d.file(), ctx.file) && documented_here(ctx, *d)));
        if documented {
            return;
        }
        let Some(name) = node.name() else { return };
        (name, node, internal_or_private(t.effective_access()))
    } else if let Some(m) = ctx.model.member_at(node) {
        if m.flags.has(Flags::SYNTHESIZED) || m.kind == MemberKind::Destructor || m.is_override() || m.explicit_interface.is_some() {
            return;
        }
        if m.container.is_interface() {
            return;
        }
        let Some(name) = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()) else { return };
        (name, node, internal_or_private(m.access.min(m.container.effective_access())))
    } else {
        return;
    };
    if !visible || documented_here(ctx, decl) {
        return;
    }
    let line = ctx.file.line_col(decl.start()).0;
    let line_start = ctx.file.line_range(line).start;
    let indent = ctx.file.indent_at(decl.start());
    let alone = ctx.file.slice(line_start..decl.start()).trim().is_empty();
    let single = !node.is(Kind::VariableDeclarator) || decl.find_all(Kind::VariableDeclarator).count() == 1;
    let edits = if alone && single {
        let nl = ctx.file.newline();
        vec![insert(decl.start(), format!("/// <summary>{nl}{indent}/// {nl}{indent}/// </summary>{nl}{indent}"))]
    } else {
        vec![]
    };
    ctx.report_fix("InternalOrPrivateMemberNotDocumented", at, format!("`{}` has no XML documentation", at.text()), Safety::Safe, edits);
}
