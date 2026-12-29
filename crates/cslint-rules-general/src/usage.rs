//! Things that are declared or imported but not used.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{Access as SymAccess, Flags, MemberKind, MemberRef};
use cslint_lint::semantic::world::UsingTarget;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, insert, replace};
use cslint_rules_base::statements::whole_lines;
use rustc_hash::{FxHashMap, FxHashSet};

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
fn writes_only_through_out(ctx: &Ctx, local: LocalRef) -> bool {
    let mut uses = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !local.decl.contains(*n));
    uses.all(|(n, _)| n.outer_paren().parent().is_some_and(|p| p.is(Kind::Argument) && p.has_modifier("out")))
}

/// A write whose old and new value nobody looks at: `x = ...;`, `x++;` or `out x`.
fn is_pure_write(node: Node) -> bool {
    match access_of(node) {
        Access::Write if node.parent_kind() == Kind::Argument => true,
        Access::Write | Access::ReadWrite => node.parent().is_some_and(|p| p.parent_kind() == Kind::ExpressionStatement),
        _ => false,
    }
}

/// Removes a variable together with the constants assigned to it.
fn without_variable(ctx: &Ctx, local: LocalRef) -> Vec<cslint_lint::Edit> {
    let declaration = local.decl.parent().filter(|d| d.find_all(Kind::VariableDeclarator).count() == 1).and_then(Node::parent);
    let own = |s: Option<Node>, kind: Kind| s.filter(|s| s.is(kind) && s.parent_kind() == Kind::Block);
    let Some(declaration) = own(declaration, Kind::LocalDeclarationStatement) else { return vec![] };
    let mentions = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != local.decl.name());
    let statements: Option<Vec<Node>> = mentions.map(|(n, _)| own(n.parent().and_then(Node::parent), Kind::ExpressionStatement)).collect();
    statements.map_or(vec![], |all| all.into_iter().chain([declaration]).map(|s| delete(whole_lines(s))).collect())
}

/// Turns every write to an unused local into a discard.
fn discard_variable(ctx: &Ctx, local: LocalRef) -> Vec<cslint_lint::Edit> {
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
        Some(value) => edits.push(replace(declaration, format!("_ = {};", value.text()))),
        None => edits.push(delete(whole_lines(declaration))),
    }
    for (n, _) in ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && Some(*n) != local.decl.name()) {
        let Some(statement) = n.parent().and_then(Node::parent).filter(|p| p.is(Kind::ExpressionStatement)) else { return vec![] };
        let Some(expr) = statement.expr() else { return vec![] };
        if expr.is(Kind::AssignmentExpression) && expr.op() == "=" {
            let Some(right) = expr.right() else { return vec![] };
            edits.push(replace(statement, format!("_ = {};", right.text())));
        } else if expr.is_any(&[Kind::PostfixUnaryExpression, Kind::PrefixUnaryExpression]) && matches!(expr.op(), "++" | "--") {
            edits.push(delete(whole_lines(statement)));
        } else {
            return vec![];
        }
    }
    edits
}

fn variables(ctx: &mut Ctx, _: Node) {
    let mut writes: FxHashMap<LocalRef, usize> = FxHashMap::default();
    let mut reads: FxHashSet<LocalRef> = FxHashSet::default();
    for (node, info) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier)) {
        if let Sym::Local(l) = info.sym {
            if is_pure_write(node) {
                *writes.entry(l).or_default() += 1;
            } else {
                reads.insert(l);
            }
        }
    }
    let mut unused: Vec<LocalRef> = ctx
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
        let constant = |e: Node| {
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

fn local_functions(ctx: &mut Ctx, node: Node) {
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

fn labels(ctx: &mut Ctx, node: Node) {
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

fn usings(ctx: &mut Ctx, node: Node) {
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
    let mentioned = |ns: &str| ctx.project.namespace(ns).is_some_and(|n| docs.iter().any(|d| n.types.keys().any(|t| d.contains(t))));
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

fn duplicate_usings(ctx: &mut Ctx, node: Node) {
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
