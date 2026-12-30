//! ReSharper rules about what members promise: events nobody raises, hidden default implementations,
//! unused results, inferred nullability and the context a task continues on.
use cslint_lint::semantic::symbol::{Access, Const, MemberKind, MemberRef};
use cslint_lint::semantic::ty::{Ann, Ty};
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, insert, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["EventNeverInvoked.Global"], kinds: &[Kind::VariableDeclarator], run: silent_event },
    Check {
        ids: &[
            "CheckForReferenceEqualityInstead.1",
            "CheckForReferenceEqualityInstead.2",
            "CheckForReferenceEqualityInstead.3",
            "CheckForReferenceEqualityInstead.4",
        ],
        kinds: &[Kind::InvocationExpression],
        run: type_equality,
    },
    Check { ids: &["PolymorphicFieldLikeEventInvocation"], kinds: &[Kind::InvocationExpression], run: overridable_event },
    Check {
        ids: &["MemberHidesInterfaceMemberWithDefaultImplementation"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration],
        run: hidden_default,
    },
    Check { ids: &["UnusedTupleComponentInReturnValue"], kinds: &[Kind::MethodDeclaration], run: unused_component },
    Check { ids: &["RemoveToList.1", "RemoveToList.2"], kinds: &[Kind::InvocationExpression], run: needless_list },
    Check { ids: &["IntVariableOverflow"], kinds: &[Kind::InvocationExpression, Kind::BinaryExpression, Kind::AssignmentExpression], run: overflow },
    Check {
        ids: &["RedundantConfigureAwait", "UseConfigureAwaitFalse", "UseConfigureAwaitFalseForAsyncDisposable"],
        kinds: &[Kind::AwaitExpression, Kind::ForeachStatement, Kind::UsingStatement, Kind::LocalDeclarationStatement],
        run: context,
    },
    Check {
        ids: &["AnnotateCanBeNullParameter", "AnnotateNotNullParameter"],
        kinds: &[Kind::MethodDeclaration, Kind::ConstructorDeclaration],
        run: parameters,
    },
    Check {
        ids: &["AnnotateCanBeNullTypeMember", "AnnotateNotNullTypeMember"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration],
        run: results,
    },
];

fn silent_event<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.ancestors().take(2).any(|a| a.is(Kind::EventFieldDeclaration)) {
        return;
    }
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Event), node.name()) else { return };
    // Subscribing reads and writes the event.
    let raised = |ctx: &Ctx<'a, '_>, x: MemberRef<'a>| [ctx.usage.member(x), ctx.foreign.member(x)].iter().any(|u| u.reads > u.writes);
    if m.is_override() || !ctx.project.implemented(m).is_empty() || raised(ctx, m) {
        return;
    }
    let others: Vec<MemberRef<'a>> = if m.container.is_interface() {
        ctx.usage.implementations(m).to_vec()
    } else if m.is_overridable() {
        let types = m.container.assembly.types.get().into_iter().flatten();
        let own = types.flat_map(|t| t.members().named(m.name)).filter(|x| x.is_override());
        own.copied().filter(|x| ctx.project.base_chain(x.container.self_ty()).any(|b| b.def() == Some(m.container))).collect()
    } else {
        return;
    };
    // Without an implementation there is nothing that could raise the event yet.
    if (m.is_abstract() || m.container.is_interface()) && others.is_empty() || others.iter().any(|x| raised(ctx, x)) {
        return;
    }
    ctx.report("EventNeverInvoked.Global", name, format!("Nothing raises `{}`", name.text()));
}

/// `E()` in a class with an event that derived classes override: each class has a list of its own.
fn overridable_event<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(target) = node.expr().filter(|e| e.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])) else { return };
    let Some(m) = ctx.model.member(target).filter(|m| m.is_event() && m.is_overridable()) else { return };
    let field = m.decl.is_some_and(|d| d.is(Kind::VariableDeclarator));
    if field {
        ctx.report("PolymorphicFieldLikeEventInvocation", node, format!("This misses handlers that were added to an override of `{}`", m.name));
    }
}

/// Makes the member public so that the interface finds it.
fn make_public<'a>(ctx: &Ctx<'a, '_>, decl: Node<'a>) -> Vec<cslint_lint::Edit> {
    if !std::ptr::eq(decl.file(), ctx.file) {
        return vec![];
    }
    let access: Vec<Node<'a>> = decl.modifiers().filter(|x| matches!(x.text(), "public" | "private" | "protected" | "internal")).collect();
    if let Some(first) = access.first() {
        let mut edits = vec![replace(*first, "public")];
        edits.extend(access[1..].iter().map(|m| cslint_rules_base::edits::without_word(*m)));
        return edits;
    }
    let at = decl.ty().or_else(|| decl.name()).or_else(|| decl.children().find(|c| c.text() == "this")).unwrap_or(decl);
    vec![insert(at.start(), "public ")]
}

fn hidden_default<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| !t.interfaces().is_empty()) else { return };
    let own: Vec<MemberRef<'a>> = t.members().all.iter().copied().filter(|m| m.decl.is_some_and(|d| node.contains(d))).collect();
    let candidates = own.iter().copied().filter(|m| {
        let kind = matches!(m.kind, MemberKind::Method | MemberKind::Property | MemberKind::Indexer | MemberKind::Event);
        kind && m.access != Access::Public && !m.is_static() && m.explicit_interface.is_none() && !m.name.starts_with('.')
    });
    for m in candidates.collect::<Vec<_>>() {
        let mine = ctx.project.lookup(t.self_ty(), m.name).into_iter().find(|f| f.member == m);
        let Some(mine) = mine else { continue };
        for i in ctx.project.all_interfaces(t.self_ty()) {
            let hidden = ctx.project.lookup(i, m.name).into_iter().find(|f| {
                let x = f.member;
                let default = !x.is_abstract() && !x.is_static() && x.access == Access::Public && x.container.is_interface();
                default && x.kind == m.kind && f.ty().same(mine.ty()) && cslint_lint::semantic::relations::same_params(ctx.project.world, *f, mine)
            });
            let Some(hidden) = hidden else { continue };
            let short = |n: &str| n.rsplit('.').next() == Some(m.name);
            if own.iter().any(|x| x.explicit_interface.and_then(Ty::def) == Some(hidden.member.container) && short(x.name)) {
                continue;
            }
            let Some(d) = m.decl else { break };
            let at = d.name().or_else(|| d.children().find(|c| c.text() == "this")).unwrap_or(d);
            let text = format!("This does not implement `{}.{}`, whose default stays in use", hidden.member.container.name, m.name);
            let edits = make_public(ctx, d);
            ctx.report_fix("MemberHidesInterfaceMemberWithDefaultImplementation", at, text, Safety::Suggestion, edits);
            break;
        }
    }
}

fn unused_component<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(tuple) = node.ty().filter(|t| t.is(Kind::TupleType)) else { return };
    let Some(m) = ctx.model.member_at(node) else { return };
    let (inside, outside) = (ctx.usage.member(m), ctx.foreign.member(m));
    let taken_apart = inside.deconstructed + outside.deconstructed;
    if taken_apart == 0 || taken_apart != inside.results + outside.results || ctx.usage.may_mean(m.name) || ctx.project.is_contract(m) || m.is_overridable() {
        return;
    }
    let kept = inside.components | outside.components;
    for (i, part) in tuple.named().enumerate().filter(|(i, _)| *i < 64) {
        if kept & 1 << i == 0 {
            ctx.report("UnusedTupleComponentInReturnValue", part, "No caller uses this part of the result");
        }
    }
}

fn needless_list<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| {
        // `List<T>` has a `ToArray` of its own.
        m.container.is_named("System.Linq", "Enumerable") || m.container.is_named("System.Collections.Generic", "List") && m.name == "ToArray"
    }) else {
        return;
    };
    let id = match m.name {
        "ToArray" if node.args().next().is_none() => "RemoveToList.1",
        "Count" if node.args().any(|a| a.expr().is_some_and(|e| e.kind().is_lambda())) => "RemoveToList.2",
        _ => return,
    };
    let Some(list) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr).filter(|e| e.is(Kind::InvocationExpression)) else {
        return;
    };
    let Some(source) = list.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr) else { return };
    if ctx.model.call(list).is_some_and(|l| l.is("System.Linq", "Enumerable", "ToList")) && list.args().next().is_none() {
        ctx.report_fix(id, node, "The list is thrown away at once", Safety::Suggestion, vec![delete(source.end()..list.end())]);
    }
}

/// The value of an expression, also through a variable that has not changed since it was declared.
fn known<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<i128> {
    let e = e.unparen();
    if let Some(n) = ctx.model.constant(e).and_then(Const::as_int) {
        return Some(n);
    }
    let local = ctx.model.local(e)?;
    let declarator = Some(local.decl).filter(|d| d.is(Kind::VariableDeclarator))?;
    let value = declarator.expr().or_else(|| declarator.last_named())?;
    let n = ctx.model.constant(value).and_then(Const::as_int)?;
    let member = ctx.model.enclosing_member(e)?.decl?;
    // Loops and lambda expressions may run code before `e` that stands after it.
    let block = declarator.ancestor(Kind::Block)?;
    let straight = !e.ancestors().take_while(|a| *a != block).any(|a| a.kind().is_loop() || a.kind().is_function_boundary());
    let changed = member.walk().filter(|n| n.is(Kind::Identifier) && n.text() == local.name && (!straight || n.start() < e.start()));
    let changed = changed.filter(|n| ctx.model.local(*n) == Some(local) && access_of(*n) != Use::Read).any(|n| n != e);
    (!changed).then_some(n)
}

fn overflow<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let smallest = |ctx: &Ctx<'a, '_>, e: Node<'a>| {
        let low = ctx.model.ty(e).special().range().filter(|(low, _)| *low < 0).map(|r| r.0);
        low.is_some() && known(ctx, e) == low
    };
    let found = if node.is(Kind::InvocationExpression) {
        let abs = ctx.model.call(node).is_some_and(|m| m.is("System", "Math", "Abs"));
        abs && node.args().next().and_then(Node::expr).is_some_and(|e| smallest(ctx, e))
    } else {
        let divides = matches!(node.op(), "/" | "%" | "/=" | "%=");
        divides && node.left().is_some_and(|l| smallest(ctx, l)) && node.right().is_some_and(|r| known(ctx, r) == Some(-1))
    };
    if found {
        ctx.report("IntVariableOverflow", node, "The smallest number has no positive counterpart");
    }
}

fn context<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let library = match ctx.option("configure_await_analysis_mode") {
        Some("library") => true,
        Some("ui") => false,
        _ => return,
    };
    if !node.is(Kind::AwaitExpression) && !node.has(Kind::KwAwait) {
        return;
    }
    let disposed = node.is_any(&[Kind::UsingStatement, Kind::LocalDeclarationStatement]);
    let declaration = node.find(Kind::VariableDeclaration);
    let awaited: Vec<Node<'a>> = match declaration.filter(|_| disposed) {
        Some(d) => d.find_all(Kind::VariableDeclarator).filter_map(|v| v.expr().or_else(|| v.last_named().filter(|n| Some(*n) != v.name()))).collect(),
        None => node.expr().into_iter().collect(),
    };
    for e in awaited {
        if !library {
            captured_anyway(ctx, e);
            continue;
        }
        let ty = ctx.model.ty(e);
        if !ty.is_known() || ty.has_error() || ty.is_dynamic() {
            continue;
        }
        let configurable = if node.is(Kind::AwaitExpression) {
            ty.def().is_some_and(|d| d.namespace == "System.Threading.Tasks" && matches!(d.name, "Task" | "ValueTask"))
        } else if disposed {
            ctx.project.implements(ty, "System", "IAsyncDisposable", 0).is_some()
        } else {
            ctx.project.implements(ty, "System.Collections.Generic", "IAsyncEnumerable", 1).is_some()
        };
        if !configurable {
            continue;
        }
        if disposed {
            // `using var x = …` would change the type of `x`.
            let plain = node.is(Kind::UsingStatement) && declaration.is_none();
            let primary =
                [Kind::Identifier, Kind::InvocationExpression, Kind::MemberAccessExpression, Kind::ElementAccessExpression, Kind::ParenthesizedExpression];
            let mut edits = Vec::new();
            if plain {
                edits.push(insert(e.end(), if e.is_any(&primary) { ".ConfigureAwait(false)" } else { ").ConfigureAwait(false)" }));
                if !e.is_any(&primary) {
                    edits.push(insert(e.start(), "("));
                }
            }
            let message = "`DisposeAsync` continues on the captured context";
            ctx.report_fix("UseConfigureAwaitFalseForAsyncDisposable", e, message, Safety::Suggestion, edits);
            continue;
        }
        let primary =
            [Kind::Identifier, Kind::InvocationExpression, Kind::MemberAccessExpression, Kind::ElementAccessExpression, Kind::ParenthesizedExpression];
        let mut edits = vec![insert(e.end(), if e.is_any(&primary) { ".ConfigureAwait(false)" } else { ").ConfigureAwait(false)" })];
        if !e.is_any(&primary) {
            edits.push(insert(e.start(), "("));
        }
        ctx.report_fix("UseConfigureAwaitFalse", e, "This continues on the captured context", Safety::Suggestion, edits);
    }
}

/// `ConfigureAwait(true)` is what happens without it.
fn captured_anyway<'a>(ctx: &mut Ctx<'a, '_>, e: Node<'a>) {
    let Some(access) = e.expr().filter(|a| e.is(Kind::InvocationExpression) && a.is(Kind::MemberAccessExpression)) else { return };
    let (Some(source), Some(name)) = (access.expr(), access.name()) else { return };
    let Some(argument) = e.args().next().and_then(Node::expr).filter(|_| name.text() == "ConfigureAwait") else { return };
    let kept = match ctx.model.constant(argument) {
        Some(Const::Bool(b)) => *b,
        // `ConfigureAwaitOptions.ContinueOnCapturedContext`
        Some(Const::Int(n)) => *n == 1,
        _ => false,
    };
    if kept && ctx.model.call(e).is_some_and(|m| m.container.namespace.starts_with("System")) {
        let at = source.end()..e.end();
        ctx.report_fix("RedundantConfigureAwait", at.clone(), "Tasks continue on the captured context anyway", Safety::Safe, vec![delete(at)]);
    }
}

/// Whether an attribute from `JetBrains.Annotations` can be added where nullable types are not used.
fn unannotated<'a>(ctx: &Ctx<'a, '_>, ty: Node<'a>, declared: Node<'a>) -> bool {
    let t = ctx.model.ty(ty);
    let reference = t.is_reference_type() || t.is_type_param() && !t.is_value_type();
    let marked = declared.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| {
        let name = a.name().map_or("", Node::text);
        let name = name.rsplit('.').next().unwrap_or(name);
        matches!(name.strip_suffix("Attribute").unwrap_or(name), "NotNull" | "CanBeNull")
    });
    reference && t.ann == Ann::Oblivious && !t.is_void() && !marked && ctx.project.find_type("JetBrains.Annotations", "CanBeNullAttribute", 0).is_some()
}

/// The type without its type arguments, which is what ReSharper marks.
fn head<'a>(ty: Node<'a>) -> Node<'a> {
    if ty.is(Kind::GenericName) { ty.first_leaf() } else { ty }
}

fn annotate<'a>(ctx: &mut Ctx<'a, '_>, id: &'static str, ty: Node<'a>, declared: Node<'a>, can_be_null: bool) {
    let name = if can_be_null { "CanBeNull" } else { "NotNull" };
    let edits = vec![insert(declared.start(), format!("[JetBrains.Annotations.{name}] "))];
    ctx.report_fix(id, head(ty), format!("The code implies `[{name}]`"), Safety::Suggestion, edits);
}

fn parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body() else { return };
    let parameters: Vec<(Node<'a>, Node<'a>)> = node.params().filter_map(|p| Some((p, p.ty()?))).filter(|(p, t)| unannotated(ctx, *t, *p)).collect();
    for (p, ty) in parameters {
        let Some(name) = p.name().map(Node::text) else { continue };
        let uses: Vec<Node<'a>> =
            body.walk().filter(|n| n.is(Kind::Identifier) && n.text() == name && ctx.model.local(*n).is_some_and(|l| l.decl == p)).collect();
        let null_default = p.expr().or_else(|| p.last_named()).is_some_and(|d| d.is(Kind::NullLiteral));
        if null_default {
            annotate(ctx, "AnnotateCanBeNullParameter", ty, p, true);
            continue;
        }
        if p.has(Kind::Eq) || uses.iter().any(|u| access_of(*u) != Use::Read) {
            continue;
        }
        match uses.iter().find_map(|u| implied(ctx, *u, body)) {
            Some(true) => annotate(ctx, "AnnotateCanBeNullParameter", ty, p, true),
            Some(false) => annotate(ctx, "AnnotateNotNullParameter", ty, p, false),
            None => {}
        }
    }
}

/// What the use of a parameter says: it may be null, it must not be, or nothing.
fn implied<'a>(ctx: &Ctx<'a, '_>, name: Node<'a>, body: Node<'a>) -> Option<bool> {
    let whole = name.outer_paren();
    let parent = whole.parent()?;
    let throws = |n: Node<'a>| {
        n.is(Kind::ThrowExpression) || n.is(Kind::ThrowStatement) || n.is(Kind::Block) && n.first_named().is_some_and(|s| s.is(Kind::ThrowStatement))
    };
    let guards = |test: Node<'a>| {
        let branch = test.parent().filter(|i| i.is(Kind::IfStatement) && i.condition() == Some(test)).and_then(|i| i.nth_named(1));
        branch.is_some_and(throws)
    };
    let null = |n: Option<Node<'a>>| n.is_some_and(|n| n.unparen().is(Kind::NullLiteral));
    match parent.kind() {
        Kind::BinaryExpression if parent.op() == "??" && parent.left() == Some(whole) => return Some(!parent.right().is_some_and(throws)),
        Kind::BinaryExpression if matches!(parent.op(), "==" | "!=") && (null(parent.left()) || null(parent.right())) => return Some(!guards(parent)),
        Kind::ConditionalAccessExpression if parent.first_named() == Some(whole) => return Some(true),
        Kind::IsPatternExpression if parent.last_named().is_some_and(|p| matches!(p.text(), "null" | "not null")) => return Some(!guards(parent)),
        Kind::Argument => {
            let call = parent.ancestor(Kind::InvocationExpression)?;
            let m = ctx.model.call(call)?;
            if m.is("System", "String", "IsNullOrEmpty") || m.is("System", "String", "IsNullOrWhiteSpace") {
                return Some(true);
            }
            return (m.is("System", "ArgumentNullException", "ThrowIfNull") && unconditional(parent, body)).then_some(false);
        }
        _ => {}
    }
    let read = match parent.kind() {
        Kind::MemberAccessExpression if parent.expr() == Some(whole) => {
            let m = ctx.model.member(parent)?;
            !m.is_extension() || m.container.is_named("System.Linq", "Enumerable")
        }
        Kind::ElementAccessExpression | Kind::InvocationExpression | Kind::ForeachStatement | Kind::LockStatement => parent.expr() == Some(whole),
        _ => false,
    };
    (read && unconditional(parent, body)).then_some(false)
}

/// Whether an expression runs on every way through the body.
fn unconditional<'a>(e: Node<'a>, body: Node<'a>) -> bool {
    let mut below = e;
    for a in e.ancestors() {
        if a == body || a.is(Kind::ArrowExpressionClause) {
            // Nothing before it may leave the method.
            let before = body.named().take_while(|s| *s != below);
            let leaves = [Kind::IfStatement, Kind::SwitchStatement, Kind::TryStatement, Kind::WhileStatement, Kind::ForStatement, Kind::ReturnStatement];
            return !body.is(Kind::Block) || !before.into_iter().any(|s| s.is_any(&leaves));
        }
        let first = a.expr().or_else(|| a.condition()).or_else(|| a.left()).or_else(|| a.first_named()) == Some(below);
        let branches = match a.kind() {
            Kind::ConditionalExpression | Kind::IfStatement | Kind::SwitchStatement | Kind::ForeachStatement | Kind::LockStatement | Kind::UsingStatement => {
                !first
            }
            Kind::BinaryExpression if matches!(a.op(), "&&" | "||" | "??") => !first,
            Kind::ConditionalAccessExpression | Kind::SwitchExpression => !first,
            Kind::TryStatement => true,
            k => k.is_function_boundary() || k.is_loop(),
        };
        if branches {
            return false;
        }
        below = a;
    }
    true
}

fn results<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty().filter(|t| unannotated(ctx, *t, node)) else { return };
    let mut returned: Vec<Node<'a>> = Vec::new();
    let bodies = node.walk().filter(|n| n.is(Kind::AccessorDeclaration) && n.name().is_some_and(|n| n.text() == "get")).chain(Some(node));
    for owner in bodies.collect::<Vec<_>>() {
        let Some(body) = owner.body().or_else(|| owner.find(Kind::ArrowExpressionClause)) else { continue };
        if body.is(Kind::Block) {
            if body.walk_same_function().any(|n| n.is(Kind::YieldStatement)) || node.has_modifier("async") {
                return;
            }
            returned.extend(body.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).filter_map(Node::expr));
        } else {
            returned.extend(if body.is(Kind::ArrowExpressionClause) { body.expr().or_else(|| body.first_named()) } else { Some(body) });
        }
    }
    let known: Vec<Option<bool>> = returned.iter().map(|e| nullness(ctx, *e)).collect();
    if known.contains(&Some(true)) {
        annotate(ctx, "AnnotateCanBeNullTypeMember", ty, node, true);
    } else if !known.is_empty() && known.iter().all(|k| *k == Some(false)) {
        annotate(ctx, "AnnotateNotNullTypeMember", ty, node, false);
    }
}

/// Whether an expression may be null; nothing when it is not obvious.
fn nullness<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<bool> {
    let e = e.unparen();
    if ctx.model.ty(e).is_value_type() {
        return Some(false);
    }
    match e.kind() {
        Kind::NullLiteral | Kind::DefaultExpression | Kind::AsExpression => Some(true),
        Kind::StringLiteral
        | Kind::InterpolatedStringExpression
        | Kind::ObjectCreationExpression
        | Kind::ImplicitObjectCreationExpression
        | Kind::ArrayCreationExpression
        | Kind::ImplicitArrayCreationExpression
        | Kind::AnonymousObjectCreationExpression
        | Kind::TypeofExpression
        | Kind::This => Some(false),
        k if k.is_lambda() => Some(false),
        Kind::ConditionalExpression => {
            let branches: Vec<Option<bool>> = e.named().skip(1).map(|b| nullness(ctx, b)).collect();
            if branches.contains(&Some(true)) { Some(true) } else { branches.iter().all(|b| *b == Some(false)).then_some(false) }
        }
        Kind::BinaryExpression => match e.op() {
            "??" => e.right().and_then(|r| nullness(ctx, r)),
            "+" => Some(false),
            _ => None,
        },
        Kind::InvocationExpression => {
            let m = ctx.model.call(e).filter(|m| !m.is_source())?;
            match m.return_ann() {
                Ann::Nullable => Some(true),
                Ann::NotNull if !m.ty.is_type_param() => Some(false),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Each type has one `Type` object, so `==` is enough.
fn type_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(target) = node.expr() else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let is_type = |ctx: &Ctx<'a, '_>, e: Node<'a>| e.is(Kind::NullLiteral) || ctx.model.ty(e).is_named("System", "Type", 0);
    let (left, right, called_on) = match (target.kind(), &args[..]) {
        (Kind::MemberAccessExpression, [other]) if target.name().is_some_and(|n| n.text() == "Equals") => {
            let Some(on) = target.expr() else { return };
            if !ctx.model.call(node).is_some_and(|m| !m.is_static() && m.params.first().is_some_and(|p| p.ty.is_named("System", "Type", 0))) {
                return;
            }
            (on, *other, true)
        }
        (Kind::Identifier, [a, b])
            if target.text() == "Equals" && is_type(ctx, *a) && ctx.model.call(node).is_some_and(|m| m.is("System", "Object", "Equals")) =>
        {
            (*a, *b, false)
        }
        _ => return,
    };
    if !is_type(ctx, right) {
        return;
    }
    let loose = [
        Kind::ConditionalExpression,
        Kind::BinaryExpression,
        Kind::AssignmentExpression,
        Kind::LambdaExpression,
        Kind::IsPatternExpression,
        Kind::AsExpression,
        Kind::SwitchExpression,
        Kind::ThrowExpression,
    ];
    let operand = |e: Node<'a>| if e.is_any(&loose) { format!("({})", e.text()) } else { e.text().to_string() };
    let compare = |op: &str, at: Node<'a>| {
        let text = format!("{} {op} {}", operand(left), operand(right));
        // Tighter surroundings need parentheses.
        let tight = at.parent().is_some_and(|p| {
            let unary =
                [Kind::PrefixUnaryExpression, Kind::MemberAccessExpression, Kind::CastExpression, Kind::IsPatternExpression, Kind::ConditionalAccessExpression];
            p.is_any(&unary) || p.is(Kind::BinaryExpression) && !matches!(p.op(), "&&" | "||" | "??")
        });
        if tight { format!("({text})") } else { text }
    };
    let (plain, negated) = if called_on {
        ("CheckForReferenceEqualityInstead.1", "CheckForReferenceEqualityInstead.3")
    } else {
        ("CheckForReferenceEqualityInstead.2", "CheckForReferenceEqualityInstead.4")
    };
    const MESSAGE: &str = "`==` does the same for types";
    let whole = node.parent().filter(|p| p.is(Kind::PrefixUnaryExpression) && p.op() == "!");
    let edits = if node.has_comments() || whole.is_some() { vec![] } else { vec![replace(node, compare("==", node))] };
    ctx.report_fix(plain, node, MESSAGE, Safety::Suggestion, edits);
    if let Some(whole) = whole {
        let edits = if whole.has_comments() { vec![] } else { vec![replace(whole, compare("!=", whole))] };
        ctx.report_fix(negated, whole, MESSAGE, Safety::Suggestion, edits);
    }
}
