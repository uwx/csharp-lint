//! Style preferences, using ReSharper's default conventions.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{MemberKind, MemberRef, Special};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::semantic::world::UsingTarget;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, replace};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["SuggestVarOrType_BuiltInTypes", "SuggestVarOrType_SimpleTypes", "SuggestVarOrType_Elsewhere", "IDE0007"],
        kinds: &[Kind::VariableDeclaration, Kind::ForeachStatement, Kind::DeclarationExpression],
        run: use_var,
    },
    Check { ids: &["ArrangeNamespaceBody"], kinds: &[Kind::NamespaceDeclaration], run: namespace_body },
    Check { ids: &["ArrangeAccessorOwnerBody"], kinds: &[Kind::AccessorDeclaration], run: accessor_body },
    Check { ids: &["RedundantTernaryExpression", "IDE0075"], kinds: &[Kind::ConditionalExpression], run: ternary },
    Check { ids: &["BuiltInTypeReferenceStyle"], kinds: &[Kind::Identifier], run: built_in },
    Check { ids: &["ArrangeThisQualifier"], kinds: &[Kind::MemberAccessExpression], run: this_qualifier },
    Check { ids: &["ArrangeStaticMemberQualifier"], kinds: &[Kind::MemberAccessExpression], run: static_qualifier },
    Check { ids: &["ArrangeObjectCreationWhenTypeEvident"], kinds: &[Kind::ObjectCreationExpression], run: target_typed_new },
    Check { ids: &["CompareOfFloatsByEqualityOperator"], kinds: &[Kind::BinaryExpression], run: float_equality },
    Check { ids: &["UseNullPropagation", "IDE0031"], kinds: &[Kind::IfStatement], run: null_propagation },
];

fn use_var<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty_node) = node.ty().filter(|t| !t.is_any(&[Kind::ImplicitType, Kind::RefType, Kind::ScopedType])) else { return };
    let ty = ctx.model.ty(ty_node);
    match node.kind() {
        Kind::VariableDeclaration => {
            let parent = node.parent_kind();
            if !matches!(parent, Kind::LocalDeclarationStatement | Kind::ForStatement | Kind::UsingStatement)
                || node.parent().is_some_and(|p| p.has_modifier("const"))
            {
                return;
            }
            let declarators: Vec<Node<'a>> = node.find_all(Kind::VariableDeclarator).collect();
            let [declarator] = declarators[..] else { return };
            let Some(value) = declarator.child(Field::Value) else { return };
            // `var` must infer exactly the written type.
            if value.unparen().is(Kind::TupleExpression) {
                return;
            }
            if !natural_type(ctx, value).is_some_and(|t| t.same(ty) && same_names(t, ty)) && !is_natural_delegate(ctx, value.unparen(), ty) {
                return;
            }
        }
        Kind::ForeachStatement => {
            let element = ctx.model.ty(node);
            if !element.same(ty) || !same_names(element, ty) {
                return;
            }
        }
        _ => {
            let Some(argument) = node.parent().filter(|p| p.is(Kind::Argument)) else { return };
            if let Some(tuple) = argument.parent().filter(|t| t.is(Kind::TupleExpression)) {
                let position = tuple.args().position(|a| a == argument).or_else(|| tuple.named().position(|n| n == argument)).unwrap_or(0);
                if tuple.parent().is_some_and(|p| p.is(Kind::ForeachStatement)) {
                    let element = tuple.parent().map(|f| ctx.model.ty(f)).and_then(|t| {
                        t.tuple_elements()
                            .and_then(|e| e.get(position).copied())
                            .or_else(|| t.def().filter(|d| d.is_named("System", "ValueTuple")).and_then(|_| t.args().get(position).copied()))
                    });
                    if element.is_some_and(|e| e.same(ty)) && !ty.has_error() {
                        suggest(ctx, node, ty_node, ty);
                    }
                    return;
                }
                // `(int a, int b) = pair`
                let Some(assignment) = tuple.parent().filter(|a| a.is(Kind::AssignmentExpression) && a.left() == Some(tuple)) else { return };
                let element = assignment.right().and_then(|r| ctx.model.ty(r).tuple_elements()).and_then(|e| e.get(position).copied());
                if element.is_some_and(|e| e.same(ty)) && !ty.has_error() {
                    suggest(ctx, node, ty_node, ty);
                }
                return;
            }
            if !argument.has_modifier("out") {
                return;
            }
            // `var` must not be what overload resolution depends on.
            let Some(call) = node.parent().and_then(Node::parent).and_then(Node::parent) else { return };
            let Some(m) = ctx.model.call(call) else { return };
            if let Some(index) = call.args().position(|a| a == argument) {
                let offset = ctx.model.receiver_parameters(call, m);
                let Some(param) = m.param_for(index + offset) else { return };
                if param.ty.contains_param(&|p| m.type_params.iter().any(|q| std::ptr::eq(*q, p))) {
                    return;
                }
            }
            if ctx.project.lookup(m.container.self_ty(), m.name).len() > 1 {
                return;
            }
        }
    }
    if ty.has_error() || !ty.is_known() {
        return;
    }
    suggest(ctx, node, ty_node, ty);
}

fn suggest<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, ty_node: Node<'a>, ty: Ty<'a>) {
    let mut core = ty;
    while let Some(element) = core.element().or(match core.kind {
        TyKind::Pointer(e) => Some(e),
        _ => None,
    }) {
        core = element;
    }
    core = core.strip_nullable();
    let id = if core.special().keyword().is_some() {
        "SuggestVarOrType_BuiltInTypes"
    } else if ty.is_type_param() || ty.def().is_some_and(|d| d.arity == 0) {
        "SuggestVarOrType_SimpleTypes"
    } else {
        "SuggestVarOrType_Elsewhere"
    };
    let value = node.find(Kind::VariableDeclarator).and_then(|d| d.child(Field::Value));
    let mut edits = vec![replace(ty_node, "var")];
    // The value now decides the type, so that no other fix may change it at the same time.
    edits.extend(value.map(|v| replace(v, v.text())));
    let key = cslint_rules_style::codestyle::var_option(ty, value);
    match ctx.option(key) {
        // The user asked for explicit types.
        Some("false") => return,
        Some("true") => ctx.report_fix("IDE0007", ty_node, "Use `var`", Safety::Safe, edits.clone()),
        _ => {}
    }
    ctx.report_fix(id, ty_node, "Use `var`", Safety::Safe, edits);
}

/// Whether two otherwise identical types also give their tuple elements the same names.
fn same_names<'a>(a: Ty<'a>, b: Ty<'a>) -> bool {
    match (a.kind, b.kind) {
        (TyKind::Tuple(xs, n), TyKind::Tuple(ys, m)) => {
            (0..xs.len()).all(|i| n.get(i).copied().flatten() == m.get(i).copied().flatten()) && xs.iter().zip(ys).all(|(x, y)| same_names(*x, *y))
        }
        (TyKind::Array(x, _), TyKind::Array(y, _)) => same_names(x, y),
        (TyKind::Named(_, xs), TyKind::Named(_, ys)) => xs.iter().zip(ys).all(|(x, y)| same_names(*x, *y)),
        _ => true,
    }
}

/// `Func<int, int> f = (int x) => x;`: the function determines its own type.
fn is_natural_delegate<'a>(ctx: &Ctx<'a, '_>, function: Node<'a>, ty: Ty<'a>) -> bool {
    let anonymous = function.is(Kind::AnonymousMethodExpression);
    if !anonymous && !function.kind().is_lambda() || !ctx.project.info.lang_version.at_least(10) {
        return false;
    }
    let Some(def) = ty.def().filter(|d| d.namespace == "System" && matches!(d.name, "Func" | "Action")) else { return false };
    let (inputs, output) = match ty.args().split_last() {
        Some((last, rest)) if def.name == "Func" => (rest, Some(*last)),
        _ => (ty.args(), None),
    };
    let list = function.find(Kind::ParameterList);
    let written: Vec<Node<'a>> = list.into_iter().flat_map(|l| l.find_all(Kind::Parameter)).collect();
    // `x => x` and `delegate { }` take their parameters from the target.
    let typed = list.is_some()
        && written.len() == inputs.len()
        && written.iter().zip(inputs).all(|(p, i)| p.modifiers().next().is_none() && p.ty().is_some_and(|t| ctx.model.ty(t).same(*i)));
    if !typed {
        return false;
    }
    let wanted = if function.has_modifier("async") {
        let Some(task) = output.filter(|o| o.def().is_some_and(|d| d.name == "Task" && d.namespace == "System.Threading.Tasks")) else { return false };
        task.args().first().copied()
    } else {
        output
    };
    let fits = |e: Node<'a>| match wanted {
        Some(w) => natural_type(ctx, e).is_some_and(|t| t.same(w)),
        None => ctx.model.ty(e).is_void(),
    };
    match function.body() {
        Some(b) if b.is(Kind::Block) => {
            let mut returns = b.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).filter_map(Node::expr).peekable();
            if wanted.is_none() { returns.peek().is_none() } else { returns.peek().is_some() && returns.all(fits) }
        }
        Some(e) => fits(e),
        None => false,
    }
}

/// The type an expression has without help from its context.
fn natural_type<'a>(ctx: &Ctx<'a, '_>, value: Node<'a>) -> Option<Ty<'a>> {
    let value = value.unparen();
    match value.kind() {
        Kind::ConditionalExpression => {
            let (a, b) = (value.child(Field::Consequence)?, value.child(Field::Alternative)?);
            common_type(ctx, &[a, b])
        }
        Kind::SwitchExpression => {
            let arms: Vec<Node<'a>> = value
                .descendants()
                .filter(|n| n.is(Kind::SwitchExpressionArm) && n.ancestor(Kind::SwitchExpression) == Some(value))
                .filter_map(Node::expr)
                .collect();
            common_type(ctx, &arms)
        }
        Kind::PostfixUnaryExpression if value.op() == "!" => natural_type(ctx, value.expr()?),
        Kind::DefaultExpression if value.ty().is_none() => None,
        Kind::ImplicitObjectCreationExpression
        | Kind::CollectionExpression
        | Kind::InitializerExpression
        | Kind::NullLiteral
        | Kind::StackallocExpression
        | Kind::ThrowExpression => None,
        Kind::Identifier | Kind::GenericName | Kind::MemberAccessExpression if ctx.model.member(value).is_some_and(|m| m.kind == MemberKind::Method) => None,
        k if k.is_lambda() => None,
        _ => Some(ctx.model.ty(value)),
    }
}

/// The one type all values have; literals that fit any type of that sort do not count against it.
pub fn common_type<'a>(ctx: &Ctx<'a, '_>, values: &[Node<'a>]) -> Option<Ty<'a>> {
    let flexible = |n: Node<'a>| {
        let n = n.unparen();
        let n = if n.is(Kind::PostfixUnaryExpression) && n.op() == "!" { n.expr().map_or(n, Node::unparen) } else { n };
        n.is_any(&[Kind::NullLiteral, Kind::ThrowExpression]) || n.is(Kind::DefaultExpression) && n.ty().is_none()
    };
    let converts = |v: Node<'a>, from: Ty<'a>, to: Ty<'a>| from.same(to) || ctx.project.implicit(from, ctx.model.constant(v), to).is_some();
    let mut best: Option<(Node<'a>, Ty<'a>)> = None;
    for v in values.iter().copied().filter(|v| !flexible(*v)) {
        let t = natural_type(ctx, v)?;
        best = match best {
            None => Some((v, t)),
            Some((_, b)) if t.same(b) => best,
            // The type every other value converts to wins, unless the conversion works both ways.
            Some((n, b)) => match (converts(v, t, b), converts(n, b, t)) {
                (true, false) => Some((n, b)),
                (false, true) => Some((v, t)),
                _ => return None,
            },
        };
    }
    let (_, ty) = best?;
    let null = values.iter().any(|v| v.unparen().is(Kind::NullLiteral));
    (!null || ty.is_reference_type() || ty.nullable_underlying().is_some()).then_some(ty)
}

fn namespace_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let root = node.file().root();
    let alone = node.parent() == Some(root)
        && root.named().all(|n| n == node || n.is_any(&[Kind::UsingDirective, Kind::ExternAlias, Kind::AttributeList]))
        && !node.body().is_some_and(|b| b.has(Kind::NamespaceDeclaration));
    if !alone || !ctx.project.info.lang_version.at_least(10) {
        return;
    }
    let (Some(name), Some(body)) = (node.name(), node.body()) else { return };
    let (Some(open), Some(close)) = (body.find(Kind::LBrace), body.find(Kind::RBrace)) else { return };
    // Dedenting is a whitespace change; multi-line literals would be altered by it, so they block the fix.
    let multiline = body.descendants().any(|n| (n.kind().is_string_literal() || n.is(Kind::InterpolatedStringExpression)) && !n.is_single_line());
    let file = node.file();
    let mut edits = vec![Edit { range: name.end()..open.end(), text: ";".into() }, delete(whole_lines(close))];
    for line in open.end_line() + 1..close.line() {
        let range = file.line_range(line);
        let text = file.slice(range.clone());
        let strip = if text.starts_with('\t') { 1 } else { text.len() - text.trim_start_matches(' ').len() }.min(4) as u32;
        if strip > 0 {
            edits.push(delete(range.start..range.start + strip));
        }
    }
    let trivia_between = file.has_trivia(name.end()..open.end());
    // A second namespace on the other side of an `#if` rules out the short form.
    let blocks = ctx.option("csharp_style_namespace_declarations") == Some("block_scoped");
    let edits = if blocks || multiline || trivia_between || !cslint_rules_base::edits::same_everywhere(ctx) { vec![] } else { edits };
    ctx.report_fix("ArrangeNamespaceBody", open, "Use a file-scoped namespace", Safety::Safe, edits);
}

fn accessor_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return };
    let statements: Vec<Node<'a>> = body.named().collect();
    let [only] = statements[..] else { return };
    let expression = match only.kind() {
        Kind::ReturnStatement | Kind::ExpressionStatement | Kind::ThrowStatement => only.expr(),
        _ => None,
    };
    let Some(e) = expression.filter(|_| !body.has_comments()) else { return };
    let text = if only.is(Kind::ThrowStatement) { format!("throw {}", e.text()) } else { e.text().to_string() };
    // A getter-only property collapses as a whole.
    let list = node.parent();
    let owner = list.and_then(Node::parent).filter(|o| o.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]));
    let single = list.is_some_and(|l| l.find_all(Kind::AccessorDeclaration).count() == 1);
    let getter = node.name().is_some_and(|n| n.is(Kind::KwGet));
    let edits = match (list, owner) {
        (Some(l), Some(o)) if single && getter && !node.has(Kind::AttributeList) && node.modifiers().next().is_none() && o.child(Field::Value).is_none() => {
            let start = l.prev_leaf().map_or(l.start(), Node::end);
            vec![Edit { range: start..l.end(), text: format!(" => {text};") }]
        }
        _ => {
            let start = body.prev_leaf().map_or(body.start(), Node::end);
            vec![Edit { range: start..body.end(), text: format!(" => {text};") }]
        }
    };
    ctx.report_fix("ArrangeAccessorOwnerBody", only, "Use an expression body", Safety::Safe, edits);
}

fn ternary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(a), Some(b)) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative)) else { return };
    if !a.is(Kind::BooleanLiteral) || !b.is(Kind::BooleanLiteral) || a.text() == b.text() || !ctx.model.ty(c).is_bool() {
        return;
    }
    let inner = c.unparen();
    let text = if a.text() == "true" {
        inner.text().to_string()
    } else if inner.is(Kind::Identifier) || inner.is(Kind::InvocationExpression) {
        format!("!{}", inner.text())
    } else {
        format!("!({})", inner.text())
    };
    let question = c.next_leaf().map_or(node.start(), Node::start);
    for id in ["RedundantTernaryExpression", "IDE0075"] {
        let start = if id == "IDE0075" { node.start() } else { question };
        ctx.report_fix(id, start..node.end(), "The condition already is the result", Safety::Safe, vec![replace(node, text.clone())]);
    }
}

fn built_in<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Sym::Type(t) = ctx.model.sym(node) else { return };
    // An alias or a member that merely has this type keeps its name.
    let Some(keyword) = t.special.keyword().filter(|_| t.name == node.text()) else { return };
    let whole = node.parent().filter(|p| p.is(Kind::QualifiedName) && p.name() == Some(node)).unwrap_or(node);
    // Member<'a> access through a type name is a separate preference; `nint` and `IntPtr` are not interchangeable in style.
    if whole.parent().is_some_and(|p| p.is_any(&[Kind::MemberAccessExpression, Kind::UsingDirective, Kind::QualifiedName, Kind::Attribute]))
        || matches!(t.special, Special::IntPtr | Special::UIntPtr)
        || node.ancestors().any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"))
    {
        return;
    }
    ctx.report_fix("BuiltInTypeReferenceStyle", whole, format!("Use `{keyword}`"), Safety::Safe, vec![replace(whole, keyword)]);
}

/// Whether the bare name would bind to the same member at `node`.
fn unqualified_is_same<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: Node<'a>) -> bool {
    let text = name.text();
    let hidden = ctx.model.locals().any(|l| l.name == text && l.function().is_none_or(|f| f.contains(node)));
    !hidden && !name.is(Kind::GenericName)
}

fn this_qualifier<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(name)) = (node.expr().filter(|e| e.is(Kind::This)), node.name()) else { return };
    // Extension methods need their receiver.
    if ctx.model.member(node).is_some_and(|m| !m.is_extension()) && unqualified_is_same(ctx, node, name) {
        ctx.report_fix("ArrangeThisQualifier", e, "`this.` is not needed", Safety::Safe, vec![delete(node.start()..name.start())]);
    }
}

fn static_qualifier<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(name)) = (node.expr().filter(|e| e.is(Kind::Identifier)), node.name()) else { return };
    let Some(m) = ctx.model.member(node).filter(|m| m.is_static()) else { return };
    // Only a qualifier that names the immediately enclosing type is redundant.
    let own = ctx
        .model
        .enclosing_type(node)
        .is_some_and(|t| ctx.model.sym(e) == Sym::Type(t) && ctx.project.base_chain(t.self_ty()).any(|b| b.def() == Some(m.container)))
        || imported_statically(ctx, node, m);
    if own && ctx.model.is_type_name(e) && !m.container.is_enum() && unqualified_is_same(ctx, node, name) {
        ctx.report_fix(
            "ArrangeStaticMemberQualifier",
            e,
            "The enclosing type's name is not needed here",
            Safety::Safe,
            if cslint_rules_base::edits::same_everywhere(ctx) { vec![delete(node.start()..name.start())] } else { vec![] },
        );
    }
}

/// A `using static` already brings the member into scope.
fn imported_statically<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> bool {
    let own_member = ctx.model.enclosing_type(node).is_some_and(|t| !ctx.project.lookup(t.self_ty(), m.name).is_empty());
    let local = ctx.project.scopes_of(node.file()).iter().filter(|s| s.node.contains(node)).flat_map(|s| s.usings.get().into_iter().flatten());
    let global = ctx.project.global_usings.get().into_iter().flatten();
    !own_member && local.chain(global).any(|u| u.alias.is_none() && matches!(u.target, UsingTarget::Type(t) if t.def() == Some(m.container)))
}

fn target_typed_new<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(9) {
        return;
    }
    let (Some(ty), Some(parent)) = (node.ty(), node.parent()) else { return };
    // The type is evident only where it is spelled out in the same declaration.
    let declared = match parent.kind() {
        Kind::VariableDeclarator => {
            let declaration = parent.parent();
            // Locals become `var x = new T()` instead.
            if !declaration.is_some_and(|d| d.parent_kind() == Kind::FieldDeclaration) {
                return;
            }
            declaration.and_then(Node::ty)
        }
        Kind::PropertyDeclaration => parent.ty(),
        Kind::ArrowExpressionClause => {
            parent.parent().filter(|o| o.is_any(&[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration])).and_then(Node::ty)
        }
        _ => return,
    };
    if declared.is_some_and(|d| ctx.model.ty(d).same(ctx.model.ty(ty))) && !ctx.model.ty(ty).has_error() {
        let edit = if node.child(Field::Arguments).is_some() { delete(ty.prev_leaf().map_or(ty.start(), Node::end)..ty.end()) } else { replace(ty, "()") };
        ctx.report_fix("ArrangeObjectCreationWhenTypeEvident", ty, "The type is already given by the declaration", Safety::Safe, vec![edit]);
    }
}

fn float_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let float = |n: Node<'a>| ctx.model.ty(n).strip_nullable().is_floating();
    // Comparing with an exactly representable constant such as 0 is deliberate more often than not.
    let exact = |n: Node<'a>| ctx.model.constant(n).is_some_and(|c| c.is_zero());
    if (float(l) || float(r)) && ctx.model.member(node).is_none() && !exact(l) && !exact(r) {
        let plain = ctx.model.ty(l).is_floating() || ctx.model.ty(r).is_floating();
        let edits = if plain {
            let cmp = if node.op() == "==" { "<" } else { ">=" };
            vec![replace(node, format!("System.Math.Abs({} - {}) {cmp} 1e-9", l.text(), r.text()))]
        } else {
            vec![]
        };
        ctx.report_fix(
            "CompareOfFloatsByEqualityOperator",
            node,
            "Rounding can make equal results compare unequal; compare with a tolerance",
            Safety::Suggestion,
            edits,
        );
    }
}

fn null_propagation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(c), Some(body), None) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative)) else { return };
    let (subject, sign) = match (c.kind(), c.left().or_else(|| c.expr()), c.right().or_else(|| c.child(Field::Pattern))) {
        (Kind::BinaryExpression, Some(l), Some(r)) if c.op() == "!=" && ctx.model.member(c).is_none() => {
            if r.is(Kind::NullLiteral) {
                (l, c.operator())
            } else if l.is(Kind::NullLiteral) {
                (r, None)
            } else {
                return;
            }
        }
        (Kind::IsPatternExpression, Some(e), Some(p)) if p.text() == "not null" => (e, e.next_leaf()),
        _ => return,
    };
    if !subject.is(Kind::Identifier) || !ctx.model.ty(subject).is_reference_type() {
        return;
    }
    let statement = if body.is(Kind::Block) { body.first_named().filter(|s| s.next_named().is_none()) } else { Some(body) };
    let Some((statement, e)) = statement.filter(|s| s.is(Kind::ExpressionStatement)).and_then(|s| Some((s, s.expr()?))) else { return };
    let call = e.is(Kind::InvocationExpression);
    let target = match e.kind() {
        // Calls through a delegate or function pointer are left alone.
        Kind::InvocationExpression if e.expr().and_then(|f| ctx.model.member(f)).is_none_or(|m| m.kind != MemberKind::Method) => return,
        Kind::InvocationExpression => e,
        // C# 14: `x?.P = value`
        Kind::AssignmentExpression if ctx.project.info.lang_version.at_least(14) => match e.left() {
            Some(l) => l,
            None => return,
        },
        _ => return,
    };
    // The innermost receiver of the chain must be the tested variable.
    let mut receiver = target;
    while let Some(next) =
        receiver.expr().filter(|_| receiver.is_any(&[Kind::InvocationExpression, Kind::MemberAccessExpression, Kind::ElementAccessExpression]))
    {
        receiver = next;
    }
    let dotted = receiver.parent_kind() == Kind::MemberAccessExpression;
    let used_once = target.walk().filter(|n| n.is(Kind::Identifier) && ctx.model.sym(*n) == ctx.model.sym(subject) && n.text() == subject.text()).count() == 1;
    if receiver == target || !receiver.same_code(subject) || !(dotted || receiver.parent_kind() == Kind::ElementAccessExpression) || !used_once {
        return;
    }
    let text = format!("{}?{}", subject.text(), ctx.file.slice(receiver.end()..statement.end()));
    let edits = if node.has_comments() { vec![] } else { vec![replace(node, text)] };
    if call {
        ctx.report_fix("IDE0031", node, format!("Use `{}?.`", subject.text()), Safety::Safe, edits.clone());
    }
    let at = sign.map_or(c.range(), |s| s.start()..c.end());
    ctx.report_fix("UseNullPropagation", at, format!("Use `{}?.`", subject.text()), Safety::Safe, edits);
}
