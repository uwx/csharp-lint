//! ReSharper's suggestions for shorter LINQ queries, and string calls that depend on the culture.
use cslint_lint::semantic::symbol::{Const, MemberRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "ReplaceWithSingleCallToAny",
            "ReplaceWithSingleCallToCount",
            "ReplaceWithSingleCallToFirst",
            "ReplaceWithSingleCallToFirstOrDefault",
            "ReplaceWithSingleCallToLast",
            "ReplaceWithSingleCallToLastOrDefault",
            "ReplaceWithSingleCallToSingle",
            "ReplaceWithSingleCallToSingleOrDefault",
            "ReplaceWithOfType.Any.1",
            "ReplaceWithOfType.Any.2",
            "ReplaceWithOfType.Count.1",
            "ReplaceWithOfType.Count.2",
            "ReplaceWithOfType.First.1",
            "ReplaceWithOfType.First.2",
            "ReplaceWithOfType.FirstOrDefault.1",
            "ReplaceWithOfType.FirstOrDefault.2",
            "ReplaceWithOfType.Last.1",
            "ReplaceWithOfType.Last.2",
            "ReplaceWithOfType.LastOrDefault.1",
            "ReplaceWithOfType.LastOrDefault.2",
            "ReplaceWithOfType.LongCount",
            "ReplaceWithOfType.Single.1",
            "ReplaceWithOfType.Single.2",
            "ReplaceWithOfType.SingleOrDefault.1",
            "ReplaceWithOfType.SingleOrDefault.2",
            "ReplaceWithOfType.Where",
            "UseArrayCreationExpression.1",
            "UseArrayCreationExpression.2",
        ],
        kinds: &[Kind::InvocationExpression],
        run: calls,
    },
    Check {
        ids: &[
            "InvertCondition.1",
            "ReplaceWithFirstOrDefault.1",
            "ReplaceWithFirstOrDefault.2",
            "ReplaceWithFirstOrDefault.3",
            "ReplaceWithFirstOrDefault.4",
            "ReplaceWithLastOrDefault.1",
            "ReplaceWithLastOrDefault.2",
            "ReplaceWithLastOrDefault.3",
            "ReplaceWithLastOrDefault.4",
            "ReplaceWithSingleOrDefault.1",
            "ReplaceWithSingleOrDefault.2",
            "ReplaceWithSingleOrDefault.3",
            "ReplaceWithSingleOrDefault.4",
        ],
        kinds: &[Kind::ConditionalExpression],
        run: guarded_element,
    },
    Check { ids: &["UseMethodAny.0", "UseMethodAny.1", "UseMethodAny.2", "UseMethodAny.3", "UseMethodAny.4"], kinds: &[Kind::BinaryExpression], run: counted },
];

/// The call of a query operator, `source.Name(…)`.
struct Operator<'a> {
    node: Node<'a>,
    source: Node<'a>,
    name: Node<'a>,
    method: MemberRef<'a>,
    args: Vec<Node<'a>>,
    _marker: std::marker::PhantomData<&'a ()>,
}

fn operator<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<Operator<'a>> {
    let callee = node.expr().filter(|c| node.is(Kind::InvocationExpression) && c.is(Kind::MemberAccessExpression))?;
    let method = ctx.model.call(node)?;
    let linq = method.container.namespace == "System.Linq" && matches!(method.container.name, "Enumerable" | "Queryable" | "ParallelEnumerable");
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let (source, name) = (callee.expr()?, callee.name()?);
    // `Enumerable.Any(source)`
    let extension = !matches!(ctx.model.sym(source), cslint_lint::semantic::bind::Sym::Type(_));
    (linq && extension).then_some(Operator { node, source, name, method, args, _marker: std::marker::PhantomData })
}

/// A lambda with one parameter and an expression for a body.
fn simple_lambda<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let node = node.unparen();
    let mut params = node.params();
    let (param, None) = (params.next()?, params.next()) else { return None };
    let body = node.body().filter(|b| node.is(Kind::LambdaExpression) && !b.is(Kind::Block))?;
    Some((param, body))
}

fn is_param<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, param: Node<'a>) -> bool {
    ctx.model.local(node.unparen()).is_some_and(|l| Some(l) == ctx.model.declared(param))
}

/// `x != null`
fn tests_param<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, param: Node<'a>) -> bool {
    let node = node.unparen();
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return false };
    let null = |n: Node<'a>| n.is(Kind::NullLiteral);
    node.is(Kind::BinaryExpression) && node.op() == "!=" && (null(r) && is_param(ctx, l, param) || null(l) && is_param(ctx, r, param))
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    array_creation(ctx, node);
    let Some(outer) = operator(ctx, node) else { return };
    let Some(inner) = operator(ctx, outer.source) else { return };
    let name = outer.method.name;
    let terminal = matches!(name, "Any" | "Count" | "First" | "FirstOrDefault" | "Last" | "LastOrDefault" | "Single" | "SingleOrDefault");
    if terminal && outer.args.is_empty() && inner.method.name == "Where" {
        let [predicate] = inner.args[..] else { return };
        if simple_lambda(predicate).is_none() {
            return;
        }
        let edits = vec![replace(inner.name, outer.name.text()), cslint_lint::delete(inner.node.end()..node.end())];
        ctx.report_fix(&format!("ReplaceWithSingleCallTo{name}"), node, format!("`{name}` takes the condition itself"), Safety::Safe, edits);
        return;
    }
    if inner.method.name != "Select" || !(terminal || matches!(name, "LongCount" | "Where")) {
        return;
    }
    // `Select(x => x as T).Any(x => x != null)`
    let ([select], [test]) = (&inner.args[..], &outer.args[..]) else { return };
    let (Some((param, cast)), Some((tested, condition))) = (simple_lambda(*select), simple_lambda(*test)) else { return };
    let cast = cast.unparen();
    if !cast.is(Kind::AsExpression) || !cast.left().or_else(|| cast.expr()).is_some_and(|e| is_param(ctx, e, param)) {
        return;
    }
    let Some(target) = cast.right().or_else(|| cast.ty()) else { return };
    let condition = condition.unparen();
    let rest = if tests_param(ctx, condition, tested) {
        None
    } else if condition.is(Kind::BinaryExpression) && condition.op() == "&&" {
        let (Some(l), Some(r)) = (condition.left(), condition.right()) else { return };
        match (tests_param(ctx, l, tested), tests_param(ctx, r, tested)) {
            (true, _) => Some(r),
            (_, true) => Some(l),
            _ => return,
        }
    } else {
        return;
    };
    let id = match (name, rest.is_some()) {
        ("Where", true) => "ReplaceWithOfType.Where".to_string(),
        ("LongCount", false) => "ReplaceWithOfType.LongCount".to_string(),
        ("Where" | "LongCount", _) => return,
        (_, more) => format!("ReplaceWithOfType.{name}.{}", if more { 2 } else { 1 }),
    };
    let argument = rest.map_or(String::new(), |r| format!("{} => {}", tested.text(), r.text()));
    let text = format!("OfType<{}>().{name}({argument})", target.text());
    // `OfType<int?>` yields nothing useful, and providers translate the two forms differently.
    let safe = ctx.model.ty(cast).is_reference_type() && inner.method.container.name == "Enumerable";
    let edits = if safe { vec![Edit { range: inner.name.start()..node.end(), text }] } else { vec![] };
    ctx.report_fix(&id, node, "`OfType` finds the elements of a type", Safety::Safe, edits);
}

fn array_creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.name == "CreateInstance" && m.container.is_named("System", "Array")) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let Some(element) = args.first().map(|a| a.unparen()).filter(|a| a.is(Kind::TypeofExpression)).and_then(Node::ty) else { return };
    let id = match args.len() {
        2 if m.params.len() == 2 && !m.params[1].ty.element().is_some_and(|_| ctx.model.ty(args[1]).element().is_some()) => "UseArrayCreationExpression.1",
        3 => "UseArrayCreationExpression.2",
        _ => return,
    };
    let sizes: Vec<&str> = args[1..].iter().map(|a| a.text()).collect();
    // The first rank of `new int[2][]` is the outer one.
    let plain = ctx.model.ty(element).element().is_none();
    let edits = if plain { vec![replace(node, format!("new {}[{}]", element.text(), sizes.join(", ")))] } else { vec![] };
    ctx.report_fix(id, node, "The type is known; create the array with `new`", Safety::Safe, edits);
}

/// `source.Any(p) ? source.First(p) : null`, possibly guarded by `guard &&`.
fn guarded_element<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(condition), Some(mut found), Some(mut other)) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative)) else {
        return;
    };
    let condition_node = condition;
    let mut condition = condition.unparen();
    let inverted = condition.is(Kind::PrefixUnaryExpression) && condition.op() == "!";
    if inverted {
        let Some(inner) = condition.expr() else { return };
        condition = inner.unparen();
        std::mem::swap(&mut found, &mut other);
    }
    // `guard && source.Any(p) ? source.First(p) : null`: the guard stays in front of the result.
    let guard = if !inverted && condition.is(Kind::BinaryExpression) && condition.op() == "&&" {
        let (Some(left), Some(right)) = (condition.left(), condition.right()) else { return };
        condition = right.unparen();
        Some(left)
    } else {
        None
    };
    let (Some(any), Some(element)) = (operator(ctx, condition), operator(ctx, found.unparen())) else { return };
    let name = element.method.name;
    if any.method.name != "Any" || !matches!(name, "First" | "Last" | "Single") {
        return;
    }
    let ([a], [b]) = (&any.args[..], &element.args[..]) else { return };
    if a.text() != b.text() || any.source.text() != element.source.text() || simple_lambda(*a).is_none() {
        return;
    }
    let other = other.unparen();
    let form = match other.kind() {
        Kind::NullLiteral => 1,
        Kind::DefaultExpression if other.ty().is_some_and(|t| ctx.model.ty(t).same(ctx.model.ty(found))) => 3,
        _ => return,
    };
    if inverted {
        let turned = format!("{} ? {} : {}", condition.text(), found.text(), other.text());
        ctx.report_fix("InvertCondition.1", node, format!("Turned around, this is a `{name}OrDefault`"), Safety::Safe, vec![replace(node, turned)]);
        return;
    }
    let form = form + u32::from(guard.is_some());
    let once = element.source.is(Kind::Identifier);
    let matches = form == 3 || form == 4 || ctx.model.ty(found).is_reference_type();
    let edits = if once && matches {
        if let Some(guard) = guard {
            vec![replace(condition_node, guard.text()), replace(element.name, format!("{name}OrDefault"))]
        } else {
            vec![
                cslint_lint::delete(node.start()..found.start()),
                replace(element.name, format!("{name}OrDefault")),
                cslint_lint::delete(found.end()..node.end()),
            ]
        }
    } else {
        vec![]
    };
    ctx.report_fix(&format!("ReplaceWith{name}OrDefault.{form}"), node, format!("`{name}OrDefault` does both"), Safety::Safe, edits);
}

/// `source.Count() > 0`
fn counted<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let number = |n: Node<'a>| ctx.model.constant(n).and_then(Const::as_int);
    let (call, op, limit) = match (number(l), number(r)) {
        (None, Some(n)) => (l, node.op(), n),
        (Some(n), None) => {
            let turned = match node.op() {
                "<" => ">",
                ">" => "<",
                "<=" => ">=",
                ">=" => "<=",
                op => op,
            };
            (r, turned, n)
        }
        _ => return,
    };
    let (form, any) = match (op, limit) {
        (">", 0) => (0, true),
        (">=", 1) => (1, true),
        ("==", 0) => (2, false),
        ("<=", 0) => (3, false),
        ("<", 1) => (4, false),
        _ => return,
    };
    let call = call.unparen();
    let Some(count) = operator(ctx, call).filter(|c| c.method.name == "Count" && c.args.is_empty()) else { return };
    let text = format!("{}{}", if any { "" } else { "!" }, call.text());
    let at = count.name.start() - call.start() + u32::from(!any);
    let text = format!("{}Any{}", &text[..at as usize], &text[at as usize + "Count".len()..]);
    ctx.report_fix(&format!("UseMethodAny.{form}"), node, "`Any` stops at the first element", Safety::Safe, vec![replace(node, text)]);
}

/// Whether the type is a collection of one kind of element that callers may only enumerate.
pub fn element_type<'a>(ty: Ty<'a>) -> Option<Ty<'a>> {
    let ty = ty.strip_nullable();
    if let cslint_lint::semantic::ty::TyKind::Array(element, rank) = ty.kind {
        return (rank == 1).then_some(element);
    }
    let d = ty.def().filter(|d| d.namespace == "System.Collections.Generic" && d.arity == 1)?;
    let collection = matches!(
        d.name,
        "List"
            | "HashSet"
            | "SortedSet"
            | "Stack"
            | "Queue"
            | "LinkedList"
            | "IList"
            | "ICollection"
            | "ISet"
            | "IReadOnlyList"
            | "IReadOnlyCollection"
            | "IReadOnlySet"
    );
    ty.args().first().copied().filter(|_| collection)
}
