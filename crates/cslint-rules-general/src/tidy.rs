//! ReSharper's small local findings: redundant tokens, operators and patterns.
use super::nesting::negate;
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Const, MemberKind, Special};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, replace};
use cslint_rules_base::edits::{negated_test, one_target, only_statement, replace_apart, replace_operation, steady, type_name, without_word};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check { ids: &["EmptyStatement"], kinds: &[Kind::EmptyStatement], run: empty_statement },
    Check { ids: &["EmptyForStatement", "ForStatementConditionIsTrue"], kinds: &[Kind::ForStatement], run: for_statement },
    Check { ids: &["RedundantEmptyFinallyBlock"], kinds: &[Kind::FinallyClause], run: finally_clause },
    Check { ids: &["EmptyGeneralCatchClause"], kinds: &[Kind::CatchClause], run: catch_clause },
    Check { ids: &["RedundantCaseLabel", "RedundantEnumCaseLabelForDefaultSection"], kinds: &[Kind::CaseLabel], run: case_label },
    Check { ids: &["ObjectCreationAsStatement"], kinds: &[Kind::ExpressionStatement], run: creation_statement },
    Check {
        ids: &["RedundantUnsafeContext"],
        kinds: &[
            Kind::UnsafeStatement,
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::DestructorDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::LocalFunctionStatement,
            Kind::AccessorDeclaration,
        ],
        run: unsafe_block,
    },
    Check {
        ids: &["AssignmentInConditionalExpression"],
        kinds: &[Kind::IfStatement, Kind::WhileStatement, Kind::DoStatement, Kind::ForStatement],
        run: conditional_assignment,
    },
    Check { ids: &["StackAllocInsideLoop"], kinds: &[Kind::StackallocExpression], run: stackalloc_in_loop },
    Check { ids: &["ConditionalTernaryEqualBranch", "SimplifyConditionalTernaryExpression"], kinds: &[Kind::ConditionalExpression], run: ternary },
    Check { ids: &["NegativeEqualityExpression"], kinds: &[Kind::PrefixUnaryExpression], run: negative_equality },
    Check { ids: &["RedundantLogicalConditionalExpressionOperand"], kinds: &[Kind::BinaryExpression], run: logical_operand },
    Check { ids: &["BitwiseOperatorOnEnumWithoutFlags"], kinds: &[Kind::BinaryExpression, Kind::AssignmentExpression], run: enum_bitwise },
    Check { ids: &["PossibleLossOfFraction"], kinds: &[Kind::BinaryExpression], run: loss_of_fraction },
    Check { ids: &["IntDivisionByZero"], kinds: &[Kind::BinaryExpression], run: division_by_zero },
    Check {
        ids: &["ShiftExpressionRealShiftCountIsZero", "ShiftExpressionRightOperandNotEqualRealCount", "ShiftExpressionZeroLeftOperand"],
        kinds: &[Kind::BinaryExpression],
        run: shift_count,
    },
    Check { ids: &["ZeroIndexFromEnd"], kinds: &[Kind::PrefixUnaryExpression], run: zero_index_from_end },
    Check { ids: &["RedundantRangeBound"], kinds: &[Kind::RangeExpression], run: range_bound },
    Check { ids: &["RedundantVerbatimStringPrefix"], kinds: &[Kind::VerbatimStringLiteral, Kind::InterpolatedStringExpression], run: verbatim_string },
    Check { ids: &["RedundantVerbatimPrefix"], kinds: &[Kind::Identifier], run: verbatim_prefix },
    Check { ids: &["RedundantStringInterpolation"], kinds: &[Kind::InterpolatedStringExpression], run: plain_interpolation },
    Check { ids: &["PossiblyMistakenUseOfInterpolatedStringInsert"], kinds: &[Kind::InterpolatedStringExpression], run: suspicious_interpolation },
    Check { ids: &["UseStringInterpolation", "RedundantStringFormatCall"], kinds: &[Kind::InvocationExpression], run: string_format },
    Check { ids: &["SafeCastIsUsedAsTypeCheck"], kinds: &[Kind::BinaryExpression], run: safe_cast_check },
    Check { ids: &["CanSimplifyIsAssignableFrom", "CanSimplifyIsInstanceOfType"], kinds: &[Kind::InvocationExpression], run: type_checks },
    Check { ids: &["RedundantExplicitArraySize"], kinds: &[Kind::ArrayCreationExpression], run: array_size },
    Check { ids: &["UseArrayEmptyMethod"], kinds: &[Kind::ArrayCreationExpression], run: array_empty },
    Check { ids: &["RedundantExplicitNullableCreation"], kinds: &[Kind::ObjectCreationExpression], run: nullable_creation },
    Check { ids: &["RedundantExplicitTupleComponentName"], kinds: &[Kind::Argument], run: tuple_name },
    Check {
        ids: &["StringLiteralAsInterpolationArgument", "NestedStringInterpolation", "SimplifyStringInterpolation"],
        kinds: &[Kind::Interpolation],
        run: interpolation,
    },
    Check { ids: &["UseEventArgsEmptyField"], kinds: &[Kind::ObjectCreationExpression], run: event_args },
    Check { ids: &["RedundantTypeArgumentsInsideNameof"], kinds: &[Kind::InvocationExpression], run: nameof_type_args },
    Check { ids: &["UseNameOfInsteadOfTypeOf"], kinds: &[Kind::MemberAccessExpression], run: name_of_type },
    Check { ids: &["RedundantDelegateCreation"], kinds: &[Kind::ObjectCreationExpression], run: delegate_creation },
    Check { ids: &["RedundantLambdaParameterType", "RedundantLambdaSignatureParentheses"], kinds: &[Kind::LambdaExpression], run: lambda_signature },
    Check { ids: &["ConvertToLambdaExpression"], kinds: &[Kind::AnonymousMethodExpression, Kind::LambdaExpression], run: to_lambda },
    Check { ids: &["RedundantExplicitParamsArrayCreation"], kinds: &[Kind::Argument], run: params_argument },
    Check { ids: &["UseNegatedPatternInIsExpression"], kinds: &[Kind::PrefixUnaryExpression], run: negated_is },
    Check { ids: &["NegationOfRelationalPattern", "DoubleNegationInPattern"], kinds: &[Kind::NegatedPattern], run: negated_pattern },
    Check { ids: &["RedundantPatternParentheses"], kinds: &[Kind::ParenthesizedPattern], run: pattern_parens },
    Check { ids: &["RedundantPropertyPatternClause"], kinds: &[Kind::RecursivePattern], run: property_clause },
    Check { ids: &["RedundantDiscardDesignation"], kinds: &[Kind::DeclarationPattern, Kind::RecursivePattern], run: discard_designation },
    Check { ids: &["AssignmentIsFullyDiscarded"], kinds: &[Kind::AssignmentExpression], run: discarded_assignment },
    Check { ids: &["ConvertToNullCoalescingCompoundAssignment"], kinds: &[Kind::AssignmentExpression], run: coalescing_compound },
    Check {
        ids: &["ConstantNullCoalescingCondition", "NullCoalescingConditionIsAlwaysNotNullAccordingToAPIContract"],
        kinds: &[Kind::BinaryExpression],
        run: constant_coalescing,
    },
    Check { ids: &["StreamReadReturnValueIgnored", "MustUseReturnValue"], kinds: &[Kind::ExpressionStatement], run: stream_read_ignored },
    Check { ids: &["ConfusingCharAsIntegerInConstructor"], kinds: &[Kind::ObjectCreationExpression], run: confusing_char_ctor },
    Check { ids: &["PassStringInterpolation"], kinds: &[Kind::InvocationExpression], run: pass_interpolation },
    Check { ids: &["RedundantArgumentDefaultValue", "ExplicitCallerInfoArgument"], kinds: &[Kind::InvocationExpression], run: arguments },
    Check { ids: &["CoVariantArrayConversion"], kinds: &[Kind::ArrayCreationExpression], run: covariant_array },
    Check {
        ids: &["RedundantEnumerableCastCall", "RedundantCollectionCopyCall", "MultipleOrderBy"],
        kinds: &[Kind::InvocationExpression],
        run: enumerable_calls,
    },
    Check { ids: &["SimplifyLinqExpressionUseAll", "SimplifyLinqExpressionUseAny"], kinds: &[Kind::PrefixUnaryExpression], run: linq_negation },
    Check { ids: &["CanSimplifySetAddingWithSingleCall"], kinds: &[Kind::IfStatement], run: set_adding },
    Check { ids: &["CanSimplifyDictionaryRemovingWithSingleCall"], kinds: &[Kind::IfStatement], run: dict_calls },
    Check { ids: &["CanSimplifyDictionaryTryGetValueWithGetValueOrDefault"], kinds: &[Kind::ConditionalExpression, Kind::IfStatement], run: dict_try_get },
    Check { ids: &["PossibleMistakenCallToGetType"], kinds: &[Kind::InvocationExpression], run: get_type_call },
    Check { ids: &["UseIndexedProperty"], kinds: &[Kind::InvocationExpression], run: indexed_property },
    Check { ids: &["SuspiciousLockOverSynchronizationPrimitive"], kinds: &[Kind::LockStatement], run: lock_primitive },
    Check { ids: &["PreferConcreteValueOverDefault"], kinds: &[Kind::DefaultExpression], run: default_concrete },
    Check { ids: &["UnusedLabel"], kinds: &[Kind::CompilationUnit], run: unused_label },
    Check { ids: &["RedundantSwitchExpressionArms"], kinds: &[Kind::SwitchExpression], run: switch_arms },
    Check { ids: &["MergeAndPattern"], kinds: &[Kind::AndPattern], run: merge_and },
    Check { ids: &["MathClampMinGreaterThanMax"], kinds: &[Kind::InvocationExpression], run: math_clamp },
];

fn empty_statement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // An embedded `;` is the compiler's business; a statement of its own is not.
    if matches!(node.parent_kind(), Kind::Block | Kind::SwitchSection) {
        ctx.report_fix("EmptyStatement", node, "Empty statement is redundant", Safety::Safe, vec![delete(whole_lines(node))]);
    }
}

fn for_statement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(condition) = node.condition().filter(|c| c.is(Kind::BooleanLiteral) && c.text() == "true") {
        ctx.report_fix(
            "ForStatementConditionIsTrue",
            condition,
            "The condition is always true; `for (;;)` says that",
            Safety::Safe,
            vec![delete(condition.range())],
        );
    }
    let Some(body) = node.body() else { return };
    let empty = body.is(Kind::EmptyStatement) || body.is(Kind::Block) && body.first_named().is_none() && !body.has_comments();
    if empty {
        ctx.report("EmptyForStatement", node, "The loop body is empty");
    }
}

fn finally_clause<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let empty = node.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments());
    if empty {
        let guarded = node.parent().is_some_and(|t| t.has(Kind::CatchClause));
        let clause = delete(node.prev_leaf().map_or(node.start(), Node::end)..node.end());
        // Without anything to catch only the block is left.
        let edits = match node.parent() {
            _ if guarded => vec![clause],
            Some(whole) => vec![without_word(whole.first_leaf()), clause],
            None => vec![],
        };
        ctx.report_fix("RedundantEmptyFinallyBlock", node, "The `finally` block is empty", Safety::Safe, edits);
    }
}

fn catch_clause<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.has(Kind::CatchFilterClause) {
        return;
    }
    let general = node.find(Kind::CatchDeclaration).is_none_or(|d| d.ty().is_some_and(|t| ctx.model.ty(t).is_named("System", "Exception", 0)));
    let empty = node.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments());
    if general && empty {
        let at = node.find(Kind::KwCatch).unwrap_or(node);
        let edits = node
            .parent()
            .filter(|p| p.is(Kind::TryStatement) && std::ptr::eq(p.file(), ctx.file))
            .and_then(|try_stmt| {
                let empty_general = |c: Node<'a>| {
                    c.find(Kind::CatchFilterClause).is_none()
                        && c.find(Kind::CatchDeclaration).is_none_or(|d| d.ty().is_some_and(|t| ctx.model.ty(t).is_named("System", "Exception", 0)))
                        && c.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments())
                };
                let other = try_stmt.find_all(Kind::CatchClause).any(|c| c != node && !empty_general(c));
                if !other && !try_stmt.has(Kind::FinallyClause) {
                    let body = try_stmt.children().find(|c| c.is(Kind::Block))?;
                    Some(vec![replace(try_stmt, body.text())])
                } else {
                    Some(vec![delete(node.range())])
                }
            })
            .unwrap_or_default();
        ctx.report_fix("EmptyGeneralCatchClause", at, "An empty `catch` hides every error", Safety::Suggestion, edits);
    }
}

fn case_label<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.parent().is_some_and(|p| p.has(Kind::DefaultLabel)) {
        let value = node.child(Field::Pattern).or_else(|| node.first_named()).map(|p| p.expr().or_else(|| p.first_named()).unwrap_or(p));
        let named = value.is_some_and(|v| ctx.model.ty(v).is_enum());
        let id = if named { "RedundantEnumCaseLabelForDefaultSection" } else { "RedundantCaseLabel" };
        ctx.report_fix(id, node, "`default` already handles this case", Safety::Safe, vec![delete(whole_lines(node))]);
    }
}

fn creation_statement<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr().filter(|e| e.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])) else {
        return;
    };
    let at = expr.find(Kind::KwNew).unwrap_or(expr);
    ctx.report_fix("ObjectCreationAsStatement", at, "The new object is never used", Safety::Safe, vec![cslint_lint::insert(expr.start(), "_ = ")]);
}

fn unsafe_block<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body() else { return };
    if node.is(Kind::ConstructorDeclaration)
        && ctx
            .model
            .member_at(node)
            .is_some_and(|m| m.container.attributes().iter().any(|a| a.ty.def().is_some_and(|d| d.name == "InterpolatedStringHandlerAttribute")))
    {
        return;
    }
    let safe_sizeof = |n: &Node<'a>| n.is(Kind::SizeofExpression) && n.ty().is_some_and(|t| ctx.model.ty(t).special().keyword().is_some());
    let pointer_sig = ctx.model.member_at(node).is_some_and(|m| m.ty.is_any_pointer() || m.params.iter().any(|p| p.ty.is_any_pointer()));
    let method_group = body.walk().any(|n| {
        n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])
            && ctx.model.sym(n).member().is_some_and(|m| m.kind == MemberKind::Method)
            && !n.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(n))
    });
    let creations = body.walk().any(|n| {
        n.is_any(&[
            Kind::ObjectCreationExpression,
            Kind::ImplicitObjectCreationExpression,
            Kind::ArrayCreationExpression,
            Kind::ImplicitArrayCreationExpression,
        ])
    });
    let needs = pointer_sig
        || method_group
        || creations
        || body.walk().any(|n| n.is(Kind::StackallocExpression) || n.is(Kind::SizeofExpression) && !safe_sizeof(&n))
        || cslint_rules_base::edits::needs_unsafe(ctx, body);
    if needs {
        return;
    }
    let (at, edits) = if node.is(Kind::UnsafeStatement) {
        let at = node.find(Kind::KwUnsafe).unwrap_or(node);
        let edits = node.body().filter(|_| at != node).map(|b| delete(at.start()..b.start())).into_iter().collect();
        (at, edits)
    } else {
        let Some(m) = node.modifiers().find(|m| m.text() == "unsafe") else { return };
        (m, vec![delete(m.start()..m.next_leaf().map_or(m.end(), Node::start))])
    };
    ctx.report_fix("RedundantUnsafeContext", at, "No `unsafe` construct is used here", Safety::Safe, edits);
}

fn conditional_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(condition) = node.condition().map(Node::unparen) else { return };
    if condition.is(Kind::AssignmentExpression) {
        let edits = condition.leaves().find(|l| l.text() == "=").map(|eq| vec![replace(eq, "==")]).unwrap_or_default();
        ctx.report_fix("AssignmentInConditionalExpression", condition, "Assignment where a comparison is expected", Safety::Suggestion, edits);
    }
}

fn stackalloc_in_loop<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let looped = node.ancestors().take_while(|a| !a.kind().is_function_boundary() && !a.kind().is_member_declaration()).any(|a| a.kind().is_loop());
    if looped {
        let at = node.find(Kind::KwStackalloc).unwrap_or(node.first_leaf());
        ctx.report("StackAllocInsideLoop", at, "Stack memory allocated here is kept for every iteration");
    }
}

/// `a || b` for `a ? true : b`, and the like.
fn logical<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, condition: Node<'a>, yes: Node<'a>, no: Node<'a>) -> Vec<Edit> {
    if yes.is(Kind::ThrowExpression) || no.is(Kind::ThrowExpression) {
        return vec![];
    }
    let part = |n: Node<'a>, op: &str| {
        let loose = n.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression])
            || n.is(Kind::BinaryExpression) && (n.op() == "??" || n.op() == "||" && op == "&&");
        if loose { format!("({})", n.text()) } else { n.text().to_string() }
    };
    let not = |op: &str| {
        let text = negate(ctx, condition);
        if op == "&&" && text.contains("||") { format!("({text})") } else { text }
    };
    let text = match (yes.text(), no.text()) {
        ("false", "true") => not(""),
        ("true", _) => format!("{} || {}", part(condition, "||"), part(no, "||")),
        ("false", _) => format!("{} && {}", not("&&"), part(no, "&&")),
        (_, "false") => format!("{} && {}", part(condition, "&&"), part(yes, "&&")),
        (_, "true") => format!("{} || {}", not("||"), part(yes, "||")),
        _ => return vec![],
    };
    vec![replace_operation(node, &text)]
}

fn ternary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(condition), Some(consequence), Some(alternative)) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative)) else {
        return;
    };
    let question = condition.next_leaf().map_or(node.start(), Node::start);
    if consequence.same_code(alternative) {
        ctx.report_fix(
            "ConditionalTernaryEqualBranch",
            question..node.end(),
            "Both branches are the same",
            Safety::Safe,
            if (steady(condition) || condition.is(Kind::BinaryExpression)) && !consequence.is(Kind::RefExpression) {
                vec![replace_apart(node, consequence.text())]
            } else {
                vec![]
            },
        );
        return;
    }
    let (a, b) = (consequence.is(Kind::BooleanLiteral).then(|| consequence.text()), alternative.is(Kind::BooleanLiteral).then(|| alternative.text()));
    // `c ? true : false` is the condition itself; `c ? false : true` is its negation.
    if a == Some("true") && b == Some("false") {
        return;
    }
    if (a.is_some() || b.is_some()) && ctx.model.ty(condition).is_bool() {
        ctx.report_fix(
            "SimplifyConditionalTernaryExpression",
            node,
            "A boolean literal branch reads better as a logical expression",
            Safety::Safe,
            logical(ctx, node, condition, consequence, alternative),
        );
    }
}

fn negative_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.expr().map(Node::unparen).filter(|e| e.is(Kind::BinaryExpression)) else { return };
    if node.op() == "!" && matches!(inner.op(), "==" | "!=") && ctx.model.member(inner).is_none() {
        let opposite = if inner.op() == "==" { "!=" } else { "==" };
        let edits =
            inner.left().zip(inner.right()).map(|(l, r)| replace_operation(node, &format!("{} {opposite} {}", l.text(), r.text()))).into_iter().collect();
        ctx.report_fix("NegativeEqualityExpression", node, "A negated equality is the opposite comparison", Safety::Safe, edits);
    }
}

fn logical_operand<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let wanted = match node.op() {
        "&&" => "true",
        "||" => "false",
        _ => return,
    };
    for side in [node.left(), node.right()].into_iter().flatten() {
        if side.is(Kind::BooleanLiteral) && side.text() == wanted {
            ctx.report_fix(
                "RedundantLogicalConditionalExpressionOperand",
                side,
                "The other operand decides the result",
                Safety::Safe,
                [node.left(), node.right()].into_iter().flatten().find(|o| *o != side).map(|o| replace_apart(node, o.text())).into_iter().collect(),
            );
        }
    }
}

fn enum_bitwise<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let op = node.operator();
    let named = match node.kind() {
        Kind::AssignmentExpression if matches!(node.op(), "|=" | "&=" | "^=") => node.left().map(|l| ctx.model.ty(l)),
        _ if matches!(node.op(), "|" | "&" | "^") => node.left().map(|l| ctx.model.ty(l)),
        _ => return,
    };
    let Some(ty) = named else { return };
    let Some(def) = ty.def().filter(|d| d.is_enum() && d.attribute("FlagsAttribute").is_none()) else { return };
    if let Some(op) = op {
        let owner = def.decls.get().and_then(|d| d.first()).copied().filter(|d| std::ptr::eq(d.file(), ctx.file));
        let edits = owner.map(|o| cslint_rules_base::edits::with_attribute(ctx, o, "System", "Flags")).unwrap_or_default();
        let message = format!("`{}` is not marked `[Flags]`", def.name);
        ctx.report_fix("BitwiseOperatorOnEnumWithoutFlags", op, message, Safety::Suggestion, edits);
    }
}

fn loss_of_fraction<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "/" {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if ctx.model.ty(l).is_integral() && ctx.model.ty(r).is_integral() && ctx.model.converted(node).is_floating() {
        ctx.report("PossibleLossOfFraction", node, "Integer division loses the fraction");
    }
}

fn division_by_zero<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(r), Some(op)) = (node.right(), node.operator()) else { return };
    if node.op() == "/" && matches!(ctx.model.constant(r), Some(Const::Int(0))) {
        ctx.report("IntDivisionByZero", op.start()..r.end(), "Division by zero");
    }
}

fn shift_count<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "<<" | ">>" | ">>>") {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let width = match ctx.model.ty(l).special() {
        Special::Int32 | Special::UInt32 => 32,
        Special::Int64 | Special::UInt64 => 64,
        _ => return,
    };
    match ctx.model.constant(r) {
        Some(Const::Int(count)) if *count > 0 => {
            if count % width == 0 {
                ctx.report("ShiftExpressionRealShiftCountIsZero", node, "The real shift count is zero");
            } else if *count >= width {
                let message = format!("The real shift count is {}", count % width);
                ctx.report_fix("ShiftExpressionRightOperandNotEqualRealCount", node, message, Safety::Safe, vec![replace(r, (count % width).to_string())]);
            }
        }
        None if matches!(ctx.model.constant(l), Some(Const::Int(0))) => {
            ctx.report("ShiftExpressionZeroLeftOperand", node, "Shifting zero gives zero");
        }
        _ => {}
    }
}

fn zero_index_from_end<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "^" {
        return;
    }
    let Some(expr) = node.expr().filter(|e| ctx.model.constant(*e) == Some(&Const::Int(0))) else { return };
    let index = node.parent().is_some_and(|p| p.is(Kind::Argument))
        && node.parent().and_then(Node::parent).is_some_and(|p| p.is(Kind::BracketedArgumentList))
        && node.parent().and_then(Node::parent).and_then(Node::parent).is_some_and(|p| p.is(Kind::ElementAccessExpression));
    if index {
        ctx.report_fix("ZeroIndexFromEnd", expr, "`^0` is past the end; the last element is `^1`", Safety::Suggestion, vec![replace(expr, "1")]);
    }
}

/// The expression an element access indexes, for `s[..]`-style ranges.
fn indexed_range<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let arg = node.parent().filter(|p| p.is(Kind::Argument) && p.expr() == Some(node))?;
    let list = arg.parent().filter(|p| p.is(Kind::BracketedArgumentList))?;
    let access = list.parent().filter(|p| p.is(Kind::ElementAccessExpression))?;
    Some((access, access.expr()?))
}

fn range_bound<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some((_, receiver)) = indexed_range(node) else { return };
    if let Some(left) = node.left() {
        if left.is(Kind::IntegerLiteral) && ctx.model.constant(left) == Some(&Const::Int(0)) {
            ctx.report_fix("RedundantRangeBound", left, "A range that starts at zero can leave the bound out", Safety::Safe, vec![delete(left.range())]);
        }
    }
    if let Some(right) = node.right() {
        let zero_end = right.is(Kind::PrefixUnaryExpression) && right.op() == "^" && right.expr().and_then(|e| ctx.model.constant(e)) == Some(&Const::Int(0));
        let length =
            right.is(Kind::MemberAccessExpression) && right.name().is_some_and(|n| n.text() == "Length") && right.expr().is_some_and(|e| e.same_code(receiver));
        if zero_end || length {
            ctx.report_fix("RedundantRangeBound", right, "A range that runs to the end can leave the bound out", Safety::Safe, vec![delete(right.range())]);
        }
    }
}

fn verbatim_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    let offset = if node.is(Kind::VerbatimStringLiteral) {
        if !text.starts_with('@') {
            return;
        }
        0
    } else if let Some(rest) = text.strip_prefix("$@").or_else(|| text.strip_prefix("@$")) {
        if !rest.ends_with('"') {
            return;
        }
        1
    } else {
        return;
    };
    // Verbatim is needed for backslashes, doubled quotes and line breaks.
    let body = text.trim_start_matches(['@', '$']);
    let body = body.strip_prefix('"').and_then(|b| b.strip_suffix('"')).unwrap_or("");
    if body.contains(['\\', '\n', '\r']) || body.contains("\"\"") {
        return;
    }
    let at = node.start() + offset as u32;
    ctx.report_fix("RedundantVerbatimStringPrefix", at..at + 1, "The string needs no verbatim prefix", Safety::Safe, vec![delete(at..at + 1)]);
}

fn verbatim_prefix<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    let Some(rest) = text.strip_prefix('@') else { return };
    let valid = rest.chars().next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && rest.chars().all(|c| c == '_' || c.is_alphanumeric())
        && Kind::keyword(rest).is_none();
    if valid {
        ctx.report_fix(
            "RedundantVerbatimPrefix",
            node.start()..node.start() + 1,
            "The identifier needs no verbatim prefix",
            Safety::Safe,
            vec![delete(node.start()..node.start() + 1)],
        );
    }
}

/// Either all parameters have a type or none.
fn untyped_parameters<'a>(parameters: Vec<Node<'a>>) -> Vec<Edit> {
    let plain = |p: &Node<'a>| p.modifiers().next().is_none() && !p.has(Kind::AttributeList) && p.child(Field::Value).is_none();
    if !parameters.iter().all(plain) {
        return vec![];
    }
    parameters.iter().filter_map(|p| Some(delete(p.ty()?.start()..p.name()?.start()))).collect()
}

/// The string without its `$`.
fn plain_text<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Edit> {
    let text = node.text();
    let start = text.find('"').unwrap_or(0);
    let raw = text[start..].starts_with("\"\"\"");
    if !ctx.model.converted(node).is_string() && !ctx.model.converted(node).is(Special::Object) || raw && text.contains(['{', '}']) {
        return vec![];
    }
    vec![replace(node, format!("{}{}", text[..start].replace('$', ""), text[start..].replace("{{", "{").replace("}}", "}")))]
}

/// `string.Format("{0} {1:x}", a, b)` as `$"{a} {b:x}"`.
fn interpolated<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, args: &[Node<'a>]) -> Vec<Edit> {
    let Some((format, values)) = args.split_first().filter(|(f, _)| f.is(Kind::StringLiteral)) else { return vec![] };
    let nested_quotes = ctx.project.info.lang_version.at_least(11);
    let simple = |a: &Node<'a>| {
        let text = a.text();
        a.is_single_line() && (nested_quotes || !text.contains(['"', '\\'])) && !a.has_comments() && a.parent().is_some_and(|p| p.name().is_none())
    };
    if !values.iter().all(simple) {
        return vec![];
    }
    let mut out = String::from("$");
    let mut rest = format.text();
    let mut used = vec![0; values.len()];
    while let Some(open) = rest.find(['{', '}']) {
        if rest[open..].starts_with("{{") || rest[open..].starts_with("}}") {
            out.push_str(&rest[..open + 2]);
            rest = &rest[open + 2..];
            continue;
        }
        let Some(close) = rest[open..].find('}').map(|c| c + open).filter(|c| *c > open) else { return vec![] };
        let hole = &rest[open + 1..close];
        let digits = hole.find(|c: char| !c.is_ascii_digit()).unwrap_or(hole.len());
        let Some(value) = hole[..digits].parse::<usize>().ok().and_then(|i| values.get(i).map(|v| (i, *v))) else { return vec![] };
        used[value.0] += 1;
        let text = if value.1.is_any(&[Kind::ConditionalExpression, Kind::LambdaExpression]) || value.1.text().contains("::") {
            format!("({})", value.1.text())
        } else {
            value.1.text().to_string()
        };
        out.push_str(&rest[..open]);
        out.push_str(&format!("{{{text}{}}}", &hole[digits..]));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    // Each value is computed once, in the same order.
    let harmless = |v: &Node<'a>| v.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) || v.kind().is_literal();
    let faithful = used.iter().zip(values).all(|(n, v)| *n == 1 || harmless(v)) && (values.len() == 1 || values.iter().filter(|v| !harmless(v)).count() < 2);
    if faithful { vec![replace(node, out)] } else { vec![] }
}

/// `x is T` for a check on `typeof(T)`.
fn type_test<'a>(node: Node<'a>, checked: Node<'a>, object: Node<'a>) -> Option<Edit> {
    let ty = checked.ty().or_else(|| checked.first_named())?;
    let open = ty.text().contains("<>") || ty.text().contains("<,");
    let value = if object.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression, Kind::BinaryExpression]) {
        format!("({})", object.text())
    } else {
        object.text().to_string()
    };
    (!open).then(|| replace_operation(node, &format!("{value} is {}", ty.text())))
}

/// `not (< 5)` as `>= 5`.
fn opposite_relation<'a>(node: Node<'a>, relation: Node<'a>) -> Vec<Edit> {
    let opposite = match relation.op() {
        "<" => ">=",
        "<=" => ">",
        ">" => "<=",
        ">=" => "<",
        _ => return vec![],
    };
    relation.expr().or_else(|| relation.first_named()).map(|v| replace(node, format!("{opposite} {}", v.text()))).into_iter().collect()
}

/// `x => x + 1` for `x => { return x + 1; }` and `delegate (int x) { return x + 1; }`.
fn lambda_expression<'a>(lambda: Node<'a>, body: Node<'a>, statement: Node<'a>) -> Vec<Edit> {
    let Some(e) = statement.expr() else { return vec![] };
    let range = body.prev_leaf().map_or(body.start(), Node::end)..body.end();
    if !lambda.is(Kind::AnonymousMethodExpression) {
        return vec![Edit { range, text: format!(" {}", e.text()) }];
    }
    let word = lambda.children().find(|c| c.is(Kind::KwDelegate)).filter(|_| lambda.has(Kind::ParameterList));
    word.map_or(vec![], |w| vec![without_word(w), Edit { range, text: format!(" => {}", e.text()) }])
}

fn plain_interpolation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.children().all(|c| !c.is(Kind::Interpolation)) {
        // An interpolated string handler requires the `$`.
        let is_handler = |t: Ty<'a>| t.def().is_some_and(|d| d.attribute("InterpolatedStringHandlerAttribute").is_some());
        let handler = is_handler(ctx.model.converted(node))
            || node
                .parent()
                .filter(|p| p.is(Kind::Argument))
                .and_then(|arg| {
                    let list = arg.parent().filter(|p| p.is(Kind::ArgumentList))?;
                    let call = list.parent()?;
                    let m = call.expr().and_then(|e| ctx.model.member(e))?;
                    let param = match arg.name() {
                        Some(n) => m.params.iter().find(|p| p.name == n.text()),
                        None => {
                            let index = list.named().filter(|a| a.is(Kind::Argument)).position(|a| a == arg)?;
                            m.params.get(index + ctx.model.receiver_parameters(call, m))
                        }
                    };
                    let direct = param.is_some_and(|p| is_handler(p.ty));
                    Some(direct || m.container.members().named(m.name).iter().any(|o| o.params.iter().any(|p| is_handler(p.ty))))
                })
                .unwrap_or(false);
        if !handler {
            ctx.report_fix(
                "RedundantStringInterpolation",
                node.start()..node.start() + 1,
                "There is nothing to interpolate",
                Safety::Safe,
                plain_text(ctx, node),
            );
        }
    }
}

fn suspicious_interpolation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let named: Vec<Node<'a>> = node.named().filter(|n| n.is_any(&[Kind::Interpolation, Kind::StringContent])).collect();
    if let [only] = named[..] {
        if only.is(Kind::Interpolation) && only.expr().is_some_and(|e| e.is(Kind::IntegerLiteral)) {
            let text = node.text();
            let edits = if text.starts_with('$') { vec![replace(node, text.replacen('$', "", 1))] } else { vec![] };
            ctx.report_fix("PossiblyMistakenUseOfInterpolatedStringInsert", only, "`{1}` looks like a format placeholder", Safety::Suggestion, edits);
        }
    }
}

/// Placeholder indexes of a composite format string, or `None` when it is malformed.
fn format_indexes(text: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '{' => {
                let mut index = String::new();
                for c in chars.by_ref() {
                    if c.is_ascii_digit() {
                        index.push(c);
                    } else {
                        break;
                    }
                }
                if index.is_empty() {
                    return None;
                }
                // Skip an optional alignment and format until the closing brace.
                let mut depth = 0;
                for c in chars.by_ref() {
                    match c {
                        '{' => depth += 1,
                        '}' if depth == 0 => break,
                        '}' => depth -= 1,
                        _ => {}
                    }
                }
                out.push(index.parse().ok()?);
            }
            '}' => return None,
            _ => {}
        }
    }
    Some(out)
}

fn string_format<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    if !ctx.model.call(node).is_some_and(|m| m.is("System", "String", "Format")) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let Some(Const::Str(format)) = args.first().and_then(|a| ctx.model.constant(*a)) else { return };
    // `string.Format("...")` with nothing to fill in is the format string itself.
    if args.len() == 1 && format_indexes(format).is_some_and(|i| i.is_empty()) {
        ctx.report_fix(
            "RedundantStringFormatCall",
            callee,
            "`string.Format` changes nothing here",
            Safety::Safe,
            if format.contains(['{', '}']) { vec![] } else { vec![replace(node, args[0].text())] },
        );
        return;
    }
    let Some(indexes) = format_indexes(format) else { return };
    let wanted = args.len() - 1;
    if indexes.is_empty() || indexes.iter().any(|i| *i >= wanted) || (0..wanted).any(|i| !indexes.contains(&i)) {
        return;
    }
    ctx.report_fix("UseStringInterpolation", callee, "An interpolated string says this without `string.Format`", Safety::Safe, interpolated(ctx, node, &args));
    // Passed straight to another formatting method, the intermediate string is not needed.
    let nested = node.parent().filter(|p| p.is(Kind::Argument) && p.name().is_none());
    let outer = nested.and_then(Node::parent).and_then(Node::parent).filter(|p| p.is(Kind::InvocationExpression));
    let forwards = outer.is_some_and(|o| {
        o.args().count() == 1
            && ctx.model.call(o).is_some_and(|m| {
                (m.container.is_named("System", "Console")
                    || m.container.is_named("System.IO", "TextWriter")
                    || m.container.is_named("System.Text", "StringBuilder"))
                    && matches!(m.name, "WriteLine" | "Write" | "AppendFormat")
            })
    });
    if forwards {
        ctx.report_fix(
            "RedundantStringFormatCall",
            callee,
            "The outer call can format the arguments itself",
            Safety::Safe,
            match (args.first(), args.last()) {
                (Some(first), Some(last)) => vec![replace(node, ctx.file.slice(first.start()..last.end()))],
                _ => vec![],
            },
        );
    }
}

fn safe_cast_check<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "!=" {
        return;
    }
    let (Some(l), Some(r), Some(op)) = (node.left(), node.right(), node.operator()) else { return };
    if r.is(Kind::NullLiteral) && l.unparen().is(Kind::AsExpression) && !ctx.model.ty(l).is_value_type() {
        let test = l.unparen();
        let edits = test
            .expr()
            .or_else(|| test.left())
            .zip(test.ty())
            .map(|(e, t)| replace_operation(node, &format!("{} is {}", e.text(), t.text())))
            .into_iter()
            .collect();
        ctx.report_fix("SafeCastIsUsedAsTypeCheck", op.start()..r.end(), "A type check says this without a cast", Safety::Safe, edits);
    }
}

fn type_checks<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name), Some(m)) = (callee.expr(), callee.name(), ctx.model.call(node)) else { return };
    if !receiver.is(Kind::TypeofExpression) || node.args().count() != 1 {
        return;
    }
    if m.is("System", "Type", "IsAssignableFrom") {
        let arg = node.args().next().and_then(Node::expr).filter(|e| e.is(Kind::InvocationExpression));
        if arg.is_some_and(|a| ctx.model.call(a).is_some_and(|c| c.is("System", "Object", "GetType"))) {
            let object = arg.and_then(Node::expr).and_then(Node::expr);
            let edits = object.and_then(|o| type_test(node, receiver, o)).into_iter().collect();
            ctx.report_fix("CanSimplifyIsAssignableFrom", name, "A type test says this directly", Safety::Safe, edits);
        }
    } else if m.is("System", "Type", "IsInstanceOfType") {
        let edits = node.args().next().and_then(Node::expr).and_then(|o| type_test(node, receiver, o)).into_iter().collect();
        ctx.report_fix("CanSimplifyIsInstanceOfType", name, "A type test says this directly", Safety::Safe, edits);
    }
}

fn array_size<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(initializer) = node.child(Field::Initializer) else { return };
    let Some(ty) = node.ty() else { return };
    let Some(rank) = ty.find(Kind::ArrayRankSpecifier).filter(|r| !r.has(Kind::Comma)) else { return };
    let Some(size) = rank.first_named() else { return };
    let count = initializer.named().count();
    if count > 0 && ctx.model.constant(size) == Some(&Const::Int(count as i128)) {
        ctx.report_fix("RedundantExplicitArraySize", size, "The initializer already gives the size", Safety::Safe, vec![delete(size.range())]);
    }
}

fn is_params_argument<'a>(ctx: &Ctx<'a, '_>, arg: Node<'a>) -> bool {
    let Some(list) = arg.parent().filter(|p| p.is(Kind::ArgumentList)) else { return false };
    let Some(call) = list.parent().filter(|p| p.is(Kind::InvocationExpression)) else { return false };
    let Some(m) = ctx.model.call(call) else { return false };
    let index = list.named().filter(|a| a.is(Kind::Argument)).position(|a| a == arg).unwrap_or(0);
    m.param_for(index).is_some_and(|p| p.is_params())
}

fn array_empty<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty() else { return };
    let Some(rank) = ty.find(Kind::ArrayRankSpecifier).filter(|r| !r.has(Kind::Comma)) else { return };
    if !rank.first_named().is_some_and(|s| ctx.model.constant(s) == Some(&Const::Int(0)))
        || node.child(Field::Initializer).is_some()
        || node.ancestor(Kind::Attribute).is_some()
    {
        return;
    }
    // Where the target array type is written out, a collection expression is the better suggestion.
    let spelled_array = node
        .parent()
        .filter(|p| p.is(Kind::VariableDeclarator))
        .is_some_and(|d| d.parent().filter(|decl| decl.is(Kind::VariableDeclaration)).and_then(Node::ty).is_some_and(|t| t.is(Kind::ArrayType)));
    let assigned =
        node.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.right() == Some(node)).and_then(Node::left).is_some_and(|l| match ctx.model.sym(l) {
            cslint_lint::semantic::bind::Sym::Local(loc) => !loc.ty.is_value_type() && loc.ty.element().is_some(),
            cslint_lint::semantic::bind::Sym::Member(m) => m.decl.and_then(Node::ty).is_some_and(|t| t.is(Kind::ArrayType)),
            _ => false,
        });
    let params_arg = node.parent().filter(|p| p.is(Kind::Argument)).is_some_and(|a| is_params_argument(ctx, a));
    if !spelled_array && !assigned && !params_arg && ctx.project.has_type("System.Array") {
        ctx.report_fix(
            "UseArrayEmptyMethod",
            node,
            "A shared empty array avoids the allocation",
            Safety::Safe,
            ty.first_named().map(|e| replace(node, format!("System.Array.Empty<{}>()", e.text()))).into_iter().collect(),
        );
    }
}

fn nullable_creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty), Some(inner)) = (node.ty(), ctx.model.ty(node).nullable_underlying()) else { return };
    let _ = inner;
    if node.args().count() != 1 || node.child(Field::Initializer).is_some() {
        return;
    }
    if ctx.model.ty(node).special() == Special::Nullable || ctx.model.ty(ty).def().is_some_and(|d| d.is_named("System", "Nullable")) {
        let typed =
            !node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
        let edits = node
            .args()
            .next()
            .and_then(Node::expr)
            .filter(|_| typed && !node.parent().is_some_and(|p| p.is_any(&[Kind::Argument, Kind::MemberAccessExpression, Kind::ConditionalExpression])))
            .map(|a| replace(node, a.text()))
            .into_iter()
            .collect();
        ctx.report_fix("RedundantExplicitNullableCreation", node.start()..ty.end(), "A nullable value needs no `new`", Safety::Safe, edits);
    }
}

fn tuple_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(name), Some(value)) = (node.name(), node.expr()) else { return };
    if node.parent().is_some_and(|p| p.is(Kind::TupleExpression)) && value.is(Kind::Identifier) && value.text() == name.text() {
        ctx.report_fix(
            "RedundantExplicitTupleComponentName",
            name,
            "The element already has this name",
            Safety::Safe,
            vec![delete(name.start()..value.start())],
        );
    }
}

/// The text of a plain string in place of the hole it fills.
fn joined_text<'a>(hole: Node<'a>, inner: Node<'a>) -> Vec<Edit> {
    let outer = hole.parent().map_or("", Node::text);
    let plain = |t: &str, start: &str| t.starts_with(start) && !t.starts_with(&format!("{start}\"")) && t.len() > start.len();
    if !plain(outer, "$\"") {
        return vec![];
    }
    let text = inner.text();
    let joined = if inner.is(Kind::StringLiteral) && plain(text, "\"") && text.ends_with('"') {
        text[1..text.len() - 1].replace('{', "{{").replace('}', "}}")
    } else if plain(text, "$\"") {
        text[2..text.len() - 1].to_string()
    } else {
        return vec![];
    };
    vec![replace(hole, joined)]
}

fn interpolation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr() else { return };
    if node.has(Kind::InterpolationFormat) || node.has(Kind::InterpolationAlignment) {
        return;
    }
    match expr.kind() {
        Kind::StringLiteral => {
            ctx.report_fix(
                "StringLiteralAsInterpolationArgument",
                expr,
                "The string literal can join the text around it",
                Safety::Safe,
                joined_text(node, expr),
            );
            return;
        }
        Kind::InterpolatedStringExpression => {
            ctx.report_fix("NestedStringInterpolation", expr, "The interpolations can join the text around them", Safety::Safe, joined_text(node, expr));
            return;
        }
        _ => {}
    }
    let Some(call) = expr.is(Kind::InvocationExpression).then_some(expr) else { return };
    let Some(callee) = call.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name), Some(m)) = (callee.expr(), callee.name(), ctx.model.call(call)) else { return };
    let args: Vec<Node<'a>> = call.args().filter_map(Node::expr).collect();
    if m.name == "ToString" && args.len() == 1 && args[0].is(Kind::StringLiteral) && ctx.model.ty(receiver).is_string() {
        ctx.report("SimplifyStringInterpolation", receiver.end()..call.end(), "The format belongs in the interpolation");
    } else if matches!(m.name, "PadLeft" | "PadRight") && args.len() == 1 && ctx.model.ty(receiver).is_string() {
        let _ = name;
        let sign = if m.name == "PadRight" { "-" } else { "" };
        let edits = if args[0].is(Kind::IntegerLiteral) { vec![replace(call, format!("{},{sign}{}", receiver.text(), args[0].text()))] } else { vec![] };
        ctx.report_fix("SimplifyStringInterpolation", call, "The alignment belongs in the interpolation", Safety::Safe, edits);
    }
}

fn event_args<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.model.ty(node).is_named("System", "EventArgs", 0) && node.args().next().is_none() && node.child(Field::Initializer).is_none() {
        ctx.report_fix(
            "UseEventArgsEmptyField",
            node,
            "`EventArgs.Empty` is the shared instance",
            Safety::Safe,
            node.ty().map(|t| replace(node, format!("{}.Empty", t.text()))).into_iter().collect(),
        );
    }
}

fn nameof_type_args<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::Identifier) && c.text() == "nameof") else { return };
    let _ = callee;
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    // Only the name is used, so any type arguments in it are noise.
    for list in arg.walk().filter(|n| n.is(Kind::TypeArgumentList)) {
        let items: Vec<Node<'a>> = list.named().collect();
        if let (Some(first), Some(last)) = (items.first(), items.last()) {
            ctx.report_fix(
                "RedundantTypeArgumentsInsideNameof",
                first.start()..last.end(),
                "Type arguments mean nothing in `nameof`",
                Safety::Safe,
                if ctx.project.info.lang_version.at_least(14) { vec![replace(list, format!("<{}>", ",".repeat(items.len() - 1)))] } else { vec![] },
            );
        }
    }
}

fn name_of_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(receiver), Some(name)) = (node.expr(), node.name()) else { return };
    if !receiver.is(Kind::TypeofExpression) || name.text() != "Name" {
        return;
    }
    let Some(named) = receiver.ty().or_else(|| receiver.first_named()).filter(|t| {
        !ctx.model.ty(*t).is_type_param()
            && !matches!(ctx.model.sym(*t), Sym::Param(_))
            && !t.walk().any(|n| matches!(ctx.model.sym(n), Sym::Param(_)))
            && ctx.model.ty(*t).def().is_some_and(|d| d.arity == 0 && !t.is_any(&[Kind::PredefinedType, Kind::ArrayType, Kind::NullableType]))
    }) else {
        return;
    };
    ctx.report_fix(
        "UseNameOfInsteadOfTypeOf",
        node,
        "`nameof` names the type without reflection",
        Safety::Safe,
        vec![replace(node, format!("nameof({})", named.text()))],
    );
}

fn delegate_creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty() else { return };
    if !ctx.model.ty(node).is_delegate() || node.args().count() != 1 {
        return;
    }
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    let method_group =
        (arg.is(Kind::Identifier) || arg.is(Kind::MemberAccessExpression)) && ctx.model.member(arg).is_some_and(|m| m.kind == MemberKind::Method);
    // `new Action(...)()` and `((Action)(...))()` need the delegate type to invoke it.
    let mut outer = node.outer_paren();
    while let Some(p) = outer.parent().filter(|p| p.is(Kind::CastExpression) || p.is(Kind::ParenthesizedExpression)) {
        outer = p.outer_paren();
    }
    let invoked = outer.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(outer));
    if !invoked && (arg.kind().is_lambda() || arg.is(Kind::AnonymousMethodExpression) || method_group) {
        let untyped =
            node.parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
        let kept = untyped
            || node.parent().is_some_and(|p| p.is_any(&[Kind::Argument, Kind::BinaryExpression, Kind::ConditionalExpression, Kind::MemberAccessExpression]));
        let edits = if kept { vec![] } else { vec![replace(node, arg.text())] };
        ctx.report_fix("RedundantDelegateCreation", node.start()..ty.end(), "The method group converts to the delegate on its own", Safety::Safe, edits);
    }
}

/// The delegate type the context of a lambda expects, when it names one.
fn expected_delegate<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<Ty<'a>> {
    let mut at = node.outer_paren();
    let parent = at.parent()?;
    let target = match parent.kind() {
        Kind::Argument => {
            let list = parent.parent().filter(|p| p.is(Kind::ArgumentList))?;
            let call = list.parent().filter(|p| p.is_any(&[Kind::InvocationExpression, Kind::ObjectCreationExpression]))?;
            let m = ctx.model.call(call)?;
            let info = ctx.model.info(call)?;
            let index = list.named().filter(|a| a.is(Kind::Argument)).position(|a| a.expr() == Some(at))?;
            let offset = ctx.model.receiver_parameters(call, m);
            let declared = m.params.get(index + offset)?.ty;
            let found = cslint_lint::semantic::relations::Found { member: m, owner: info.owner };
            let substituted = found.map(declared);
            substituted.substitute(ctx.project.world, &|tp| m.type_params.iter().position(|q| *q == tp).and_then(|i| info.type_args.get(i).copied()))
        }
        Kind::VariableDeclarator => parent.parent().and_then(Node::ty).filter(|t| !t.is(Kind::ImplicitType)).map(|t| ctx.model.ty(t))?,
        Kind::AssignmentExpression if parent.right() == Some(at) => ctx.model.ty(parent.left()?),
        _ => return None,
    };
    let _ = &mut at;
    (target.def().and_then(|d| d.invoke()).is_some()).then_some(target)
}

fn lambda_signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let list = node.find(Kind::ParameterList);
    let params: Vec<Node<'a>> = list.into_iter().flat_map(|l| l.find_all(Kind::Parameter)).collect();
    let single_params: Vec<Node<'a>> = node.children().filter(|c| c.is(Kind::Parameter)).collect();
    let count = if params.is_empty() { single_params.len() } else { params.len() };
    let converted = expected_delegate(ctx, node).unwrap_or(Ty::error(ctx.project.world));
    let def = converted.def();
    let invoke = def.and_then(|d| d.invoke());
    let known = invoke.is_some_and(|inv| {
        inv.params.len() == count
            && !inv.params.iter().any(|p| p.is_params())
            && params.iter().zip(inv.params.iter()).all(|(p, q)| {
                let want = def.map_or(q.ty, |d| cslint_lint::semantic::relations::substitute(ctx.project.world, q.ty, d, converted.args()));
                p.ty().is_none_or(|t| ctx.model.ty(t).same(want))
            })
    });
    if known {
        for p in params.iter().chain(single_params.iter()) {
            if let Some(ty) = p.ty() {
                let edits = if node.ty().is_some() { vec![] } else { untyped_parameters(params.iter().chain(single_params.iter()).copied().collect()) };
                ctx.report_fix("RedundantLambdaParameterType", ty, "The parameter type is already known here", Safety::Safe, edits.clone());
            }
        }
        if let (Some(list), [only]) = (list, &params[..]) {
            if p_is_plain(*only) && node.ty().is_none() {
                let open = list.first_leaf();
                if open.text() == "(" {
                    ctx.report_fix(
                        "RedundantLambdaSignatureParentheses",
                        open,
                        "One parameter needs no parentheses",
                        Safety::Safe,
                        only.name().map(|n| replace_apart(list, n.text())).into_iter().collect(),
                    );
                }
            }
        }
    }
}

fn p_is_plain<'a>(p: Node<'a>) -> bool {
    p.ty().is_none() && p.name().is_some() && p.modifiers().next().is_none() && !p.has(Kind::AttributeList)
}

fn to_lambda<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return };
    let statements: Vec<Node<'a>> = body.named().collect();
    if let [only] = statements[..] {
        if only.is(Kind::ReturnStatement) && only.expr().is_some() {
            let at = only.find(Kind::KwReturn).unwrap_or(only.first_leaf());
            ctx.report_fix("ConvertToLambdaExpression", at, "An expression body says this shorter", Safety::Safe, lambda_expression(node, body, only));
        }
    }
}

/// The elements of an array in place of the array.
fn params_elements<'a>(ctx: &Ctx<'a, '_>, argument: Node<'a>, array: Node<'a>, params: Ty<'a>) -> Vec<Edit> {
    if argument.name().is_some() {
        return vec![];
    }
    let holder = if array.is(Kind::CollectionExpression) { Some(array) } else { array.child(Field::Initializer) };
    let values: Vec<Node<'a>> = holder.into_iter().flat_map(Node::named).collect();
    let (Some(first), Some(last)) = (values.first(), values.last()) else {
        let empty = holder.is_some() || array.is(Kind::InvocationExpression) || array.text().ends_with("[0]");
        return if empty { vec![cslint_rules_base::edits::without_element(argument)] } else { vec![] };
    };
    // A lone `null` or array would be taken for the array itself.
    let ambiguous =
        values.len() == 1 && (matches!(first.first_leaf().text(), "null" | "default") || ctx.project.implicit(ctx.model.ty(*first), None, params).is_some());
    if ambiguous || values.iter().any(|v| v.is_any(&[Kind::InitializerExpression, Kind::SpreadElement])) {
        return vec![];
    }
    vec![delete(array.start()..first.start()), delete(last.end()..array.end())]
}

fn params_argument<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.parent().filter(|p| p.is(Kind::ArgumentList)) else { return };
    let Some(call) = list.parent().filter(|p| p.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(call) else { return };
    let index = list.named().filter(|a| a.is(Kind::Argument)).position(|a| a == node).unwrap_or(0);
    if !m.param_for(index).is_some_and(|p| p.is_params()) {
        return;
    }
    let Some(expr) = node.expr() else { return };
    // Another overload may fit the elements better.
    let safety = if ctx.project.lookup(m.container.self_ty(), m.name).len() > 1 { Safety::Suggestion } else { Safety::Safe };
    let edits = params_elements(ctx, node, expr, m.params.last().map_or(Ty::error(ctx.project.world), |p| p.ty));
    let report = |ctx: &mut Ctx<'a, '_>, at: std::ops::Range<u32>| {
        ctx.report_fix("RedundantExplicitParamsArrayCreation", at, "`params` takes the elements directly", safety, edits.clone());
    };
    // Only an array of exactly the parameter's element type is redundant.
    if let Some(expected) = m.params.last().and_then(|p| p.ty.element()) {
        let actual = ctx.model.ty(expr);
        if actual.element().is_some_and(|a| !a.same(expected)) && !expr.is(Kind::CollectionExpression) {
            return;
        }
    }
    match expr.kind() {
        Kind::ArrayCreationExpression => match expr.child(Field::Initializer) {
            Some(init) => {
                let end = init.prev_leaf().map_or(init.start(), Node::end);
                report(ctx, expr.start()..end);
            }
            None => report(ctx, expr.range()),
        },
        Kind::ImplicitArrayCreationExpression => {
            if let Some(init) = expr.child(Field::Initializer) {
                let end = init.prev_leaf().map_or(init.start(), Node::end);
                report(ctx, expr.start()..end);
            }
        }
        Kind::CollectionExpression => report(ctx, expr.start()..expr.start() + 1),
        Kind::InvocationExpression if ctx.model.call(expr).is_some_and(|m| m.is("System", "Array", "Empty")) => {
            if let Some(callee) = expr.expr() {
                report(ctx, callee.range());
            }
        }
        _ => {}
    }
}

fn negated_is<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "!" {
        return;
    }
    let Some(inner) = node.expr().map(Node::unparen).filter(|e| e.is(Kind::IsExpression)) else { return };
    if let Some(op) = inner.operator() {
        ctx.report_fix(
            "UseNegatedPatternInIsExpression",
            op,
            "`is not` says this directly",
            Safety::Safe,
            if ctx.project.info.lang_version.at_least(9) && !ctx.in_expression_tree(node) { negated_test(node) } else { vec![] },
        );
    }
}

fn negated_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.child(Field::Pattern) else { return };
    let (core, wrapped) = match inner.child(Field::Pattern) {
        Some(c) if inner.is(Kind::ParenthesizedPattern) => (c, true),
        _ => (inner, false),
    };
    if core.is(Kind::NegatedPattern) {
        if wrapped {
            ctx.report_fix(
                "DoubleNegationInPattern",
                node,
                "Two `not` cancel out",
                Safety::Safe,
                core.child(Field::Pattern).map(|c| replace_apart(node, c.text())).into_iter().collect(),
            );
        } else if let Some(op) = core.operator() {
            ctx.report_fix(
                "DoubleNegationInPattern",
                node.start()..op.end(),
                "Two `not` cancel out",
                Safety::Safe,
                core.child(Field::Pattern).map(|c| replace_apart(node, c.text())).into_iter().collect(),
            );
        }
    } else if core.is(Kind::RelationalPattern) {
        if wrapped {
            ctx.report_fix("NegationOfRelationalPattern", node, "The opposite relation says this", Safety::Suggestion, opposite_relation(node, core));
        } else if let Some(op) = core.operator() {
            ctx.report_fix(
                "NegationOfRelationalPattern",
                node.start()..op.end(),
                "The opposite relation says this",
                Safety::Suggestion,
                opposite_relation(node, core),
            );
        }
    }
}

fn pattern_parens<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.child(Field::Pattern) else { return };
    let needed = match node.parent_kind() {
        Kind::NegatedPattern => inner.is(Kind::AndPattern) || inner.is(Kind::OrPattern),
        Kind::AndPattern => inner.is(Kind::OrPattern),
        Kind::OrPattern => inner.is(Kind::AndPattern) || inner.is(Kind::OrPattern),
        _ => false,
    };
    if !needed {
        ctx.report_fix(
            "RedundantPatternParentheses",
            node.start()..node.start() + 1,
            "The parentheses change nothing",
            Safety::Safe,
            vec![replace_apart(node, inner.text())],
        );
    }
}

fn property_clause<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.ty().is_none() {
        return;
    }
    let Some(clause) = node.find(Kind::PropertyPatternClause) else { return };
    if clause.named().next().is_none() && !clause.has_comments() && node.find(Kind::PositionalPatternClause).is_none() {
        ctx.report_fix(
            "RedundantPropertyPatternClause",
            clause,
            "The type check already does all the work",
            Safety::Safe,
            vec![delete(node.ty().map_or(clause.start(), Node::end)..clause.end())],
        );
    }
}

fn discard_designation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(d) = node.child(Field::Designation).filter(|d| d.is(Kind::Discard)) {
        ctx.report_fix(
            "RedundantDiscardDesignation",
            d,
            "A discard adds nothing to the pattern",
            Safety::Safe,
            vec![delete(d.prev_leaf().map_or(d.start(), Node::end)..d.end())],
        );
    }
}

fn discarded_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let (Some(left), Some(op)) = (node.left().filter(|l| l.is(Kind::TupleExpression)), node.operator()) else { return };
    let args: Vec<Node<'a>> = left.named().filter(|n| n.is(Kind::Argument)).collect();
    let all = !args.is_empty() && args.iter().all(|a| a.expr().is_some_and(|e| e.is_any(&[Kind::Discard]) || e.text() == "_"));
    if all {
        let edits = if node.op() == "=" { node.right().map(|r| vec![replace(node, format!("_ = {}", r.text()))]).unwrap_or_default() } else { vec![] };
        ctx.report_fix("AssignmentIsFullyDiscarded", left.start()..op.end(), "Every element of this assignment is discarded", Safety::Safe, edits);
    }
}

fn coalescing_compound<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right().map(Node::unparen)) else { return };
    if let Some(repeated) = right.left().filter(|r| right.is(Kind::BinaryExpression) && right.op() == "??" && r.same_code(left)) {
        ctx.report_fix(
            "ConvertToNullCoalescingCompoundAssignment",
            repeated,
            "`??=` says this in one assignment",
            Safety::Safe,
            right.right().filter(|r| !r.is(Kind::ThrowExpression)).map(|r| replace(node, format!("{} ??= {}", left.text(), r.text()))).into_iter().collect(),
        );
    }
}

fn constant_coalescing<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "??" {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let same = ctx.model.ty(node).same(ctx.model.ty(left)) && ctx.model.ty(left).nullable_underlying().is_none();
    let alone = if same { vec![replace_operation(node, left.text())] } else { vec![] };
    if known_non_null(ctx, left) {
        ctx.report_fix("ConstantNullCoalescingCondition", right, "The left operand is never null here", Safety::Safe, alone);
        return;
    }
    if right.is(Kind::ThrowExpression) {
        return;
    }
    let ty = ctx.model.ty(left);
    if left.unparen().is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) && ty.is_known() && ty.nullable_underlying().is_none() {
        let contract = ty.is_value_type() && !ty.can_be_null() || ty.ann == cslint_lint::semantic::ty::Ann::NotNull;
        if contract && ctx.model.nullable_at(node).annotations {
            let message = "The annotations say this is never null";
            ctx.report_fix("NullCoalescingConditionIsAlwaysNotNullAccordingToAPIContract", right, message, Safety::Suggestion, alone);
        }
    }
}

/// A local that the nearest assignment before this point gave a non-null value.
fn known_non_null<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let Some(local) = ctx.model.local(expr).filter(|_| expr.is(Kind::Identifier)) else { return false };
    let here = expr.ancestors().find(|a| a.kind().is_statement());
    let Some(container) = here.and_then(|h| h.parent()) else { return false };
    let mut last: Option<Node<'a>> = None;
    for (n, i) in ctx.model.nodes() {
        if n.start() >= expr.start() || i.sym != cslint_lint::semantic::bind::Sym::Local(local) || !n.is(Kind::Identifier) {
            continue;
        }
        let Some(assign) = n.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.left() == Some(n) && p.op() == "=") else { continue };
        let stmt = assign.ancestors().find(|a| a.kind().is_statement());
        if stmt.and_then(|s| s.parent()) == Some(container) {
            last = assign.right();
        }
    }
    last.is_some_and(|v| {
        let ty = ctx.model.ty(v);
        ty.is_known() && ty.nullable_underlying().is_none() && (ty.ann == cslint_lint::semantic::ty::Ann::NotNull || ty.is_value_type() && !ty.can_be_null())
    })
}

fn stream_read_ignored<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(call) = node.expr().filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let Some(callee) = call.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let Some(m) = ctx.model.call(call) else { return };
    let stream = ctx.project.base_chain(m.container.self_ty()).any(|t| t.is_named("System.IO", "Stream", 0));
    if stream && m.name == "Read" && m.ty.is(Special::Int32) {
        if let Some(name) = callee.name() {
            let edits = vec![replace(node, format!("_ = {};", call.text()))];
            ctx.report_fix("StreamReadReturnValueIgnored", name, "`Read` can return fewer bytes than asked for", Safety::Safe, edits.clone());
            ctx.report_fix("MustUseReturnValue", name, "The number of bytes read is ignored", Safety::Safe, edits);
        }
    }
}

fn confusing_char_ctor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [only] = args[..] else { return };
    if !only.is(Kind::CharacterLiteral) {
        return;
    }
    let Some(m) = ctx.model.call(node).filter(|m| m.kind == MemberKind::Constructor) else { return };
    if !m.params.iter().any(|p| p.ty.is_integral()) {
        return;
    }
    let string_ctor = ctx.project.constructors(m.container.self_ty()).iter().any(|f| f.member.params.iter().any(|p| p.ty.is_string()));
    if string_ctor {
        ctx.report("ConfusingCharAsIntegerInConstructor", only, "The character becomes a number here");
    }
}

fn pass_interpolation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.name == "AppendFormat") else { return };
    let _ = m;
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let Some(first) = args.first().filter(|a| a.is(Kind::StringLiteral)) else { return };
    let Some(Const::Str(format)) = ctx.model.constant(*first) else { return };
    let Some(indexes) = format_indexes(format) else { return };
    let wanted = args.len() - 1;
    if wanted > 0 && indexes.iter().all(|i| *i < wanted) && (0..wanted).all(|i| indexes.contains(&i)) {
        let message = "An interpolated string avoids the format call";
        let edits = (|| {
            let callee = node.expr().filter(|e| e.is(Kind::MemberAccessExpression))?;
            let receiver = callee.expr()?;
            let mut out = String::new();
            let chars: Vec<char> = format.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                let c = chars[i];
                if c == '{' && chars.get(i + 1) == Some(&'{') {
                    out.push_str("{{");
                    i += 2;
                } else if c == '}' && chars.get(i + 1) == Some(&'}') {
                    out.push_str("}}");
                    i += 2;
                } else if c == '{' {
                    let start = i + 1;
                    let mut end = start;
                    while end < chars.len() && chars[end] != '}' {
                        end += 1;
                    }
                    let item: String = chars[start..end].iter().collect();
                    let digits = item.chars().take_while(|c| c.is_ascii_digit()).count();
                    let index: usize = item[..digits].parse().ok()?;
                    let rest = &item[digits..];
                    let arg = args.get(index + 1)?.text();
                    out.push('{');
                    out.push('(');
                    out.push_str(arg);
                    out.push(')');
                    out.push_str(rest);
                    out.push('}');
                    i = end + 1;
                } else {
                    match c {
                        '\\' => out.push_str("\\\\"),
                        '"' => out.push_str("\\\""),
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        '{' | '}' => {
                            out.push(c);
                            out.push(c);
                        }
                        _ => out.push(c),
                    }
                    i += 1;
                }
            }
            Some(vec![replace(node, format!("{}.Append($\"{out}\")", receiver.text()))])
        })()
        .unwrap_or_default();
        ctx.report_fix("PassStringInterpolation", *first, message, Safety::Safe, edits);
    }
}

fn arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let offset = ctx.model.receiver_parameters(node, m);
    let declared = enclosing_member_name(node);
    for (index, arg) in node.args().enumerate() {
        if arg.name().is_some() {
            continue;
        }
        let Some(param) = m.params.get(index + offset) else { continue };
        let Some(value) = arg.expr() else { continue };
        let caller = param.attributes.iter().find(|a| a.ty.def().is_some_and(|d| d.name.ends_with("CallerMemberNameAttribute")));
        if let Some(_attr) = caller {
            let fills = declared.as_deref().is_some_and(|name| {
                value.is(Kind::StringLiteral) && ctx.model.constant(value) == Some(&Const::Str(name.to_string()))
                    || value.is(Kind::InvocationExpression) && value.text().replace(' ', "") == format!("nameof({name})")
            });
            if fills {
                let edits = if node.args().last() == Some(arg) && arg.modifiers().next().is_none() {
                    vec![cslint_rules_base::edits::without_element(arg)]
                } else {
                    vec![]
                };
                ctx.report_fix("RedundantArgumentDefaultValue", value, "The caller fills in the same value", Safety::Safe, edits);
            } else {
                ctx.report("ExplicitCallerInfoArgument", value, "This parameter is filled in by the caller info");
            }
            continue;
        }
        if let Some(default) = &param.default {
            if param.is_optional() && ctx.model.constant(value) == Some(default) {
                let edits = if node.args().last() == Some(arg) && arg.modifiers().next().is_none() {
                    vec![cslint_rules_base::edits::without_element(arg)]
                } else {
                    vec![]
                };
                ctx.report_fix("RedundantArgumentDefaultValue", value, "The argument is the default value", Safety::Safe, edits);
            }
        }
    }
}

fn enclosing_member_name<'a>(node: Node<'a>) -> Option<String> {
    node.ancestors().find(|a| a.kind().is_member_declaration()).and_then(Node::name).map(|n| n.text().to_string())
}

fn covariant_array<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty), Some(converted)) = (node.ty(), Some(ctx.model.converted(node))) else { return };
    let source = ctx.model.ty(node);
    let Some(element) = source.element().filter(|e| e.is_reference_type()) else { return };
    let Some(target) = converted.element() else { return };
    if element.same(target) || !ctx.project.implicit(element, None, target).is_some() {
        return;
    }
    if let Some(core) = ty.ty() {
        let edits = vec![replace(core, cslint_rules_base::edits::spell_type(ctx, node, target))];
        ctx.report_fix("CoVariantArrayConversion", node.start()..core.end(), "Writing to this array can fail at run time", Safety::Suggestion, edits);
    }
}

fn seq_element<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>) -> Option<Ty<'a>> {
    ty.element().or_else(|| ctx.project.implements(ty, "System.Collections.Generic", "IEnumerable", 1)?.args().first().copied())
}

fn enumerable_calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // `x.ToList();` has to stay a call.
    let statement = node.parent().is_some_and(|p| p.is(Kind::ExpressionStatement));
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name), Some(m)) = (callee.expr(), callee.name(), ctx.model.call(node)) else { return };
    if !m.container.is_named("System.Linq", "Enumerable") {
        return;
    }
    let source = ctx.model.ty(receiver);
    if (m.name == "Cast" || m.name == "OfType") && m.type_params.len() == 1 {
        let target = seq_element(ctx, ctx.model.ty(node));
        let same = target.is_some() && seq_element(ctx, source).is_some_and(|e| e.same(target.unwrap()));
        if same && (m.name == "Cast" || target.is_some_and(Ty::is_value_type)) {
            ctx.report_fix(
                "RedundantEnumerableCastCall",
                name,
                "The elements already have this type",
                Safety::Suggestion,
                if statement { vec![] } else { vec![delete(receiver.end()..node.end())] },
            );
            return;
        }
    }
    if m.name == "ToList" && node.args().next().is_none() && source.is_named("System.Collections.Generic", "List", 1) {
        ctx.report_fix(
            "RedundantCollectionCopyCall",
            receiver.end()..node.end(),
            "The sequence already is a list",
            Safety::Suggestion,
            if statement { vec![] } else { vec![delete(receiver.end()..node.end())] },
        );
        return;
    }
    if matches!(m.name, "OrderBy" | "OrderByDescending") && receiver.is(Kind::InvocationExpression) {
        let inner = ctx.model.call(receiver);
        if inner.is_some_and(|i| i.container.is_named("System.Linq", "Enumerable") && matches!(i.name, "OrderBy" | "OrderByDescending")) {
            ctx.report_fix(
                "MultipleOrderBy",
                name,
                "A second `OrderBy` replaces the first; use `ThenBy`",
                Safety::Suggestion,
                vec![Edit { range: name.start()..name.start() + 5, text: "Then".into() }],
            );
        }
    }
}

fn linq_negation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "!" {
        return;
    }
    let Some(call) = node.expr().filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(call).filter(|m| m.container.is_named("System.Linq", "Enumerable")) else { return };
    let id = match m.name {
        "Any" => "SimplifyLinqExpressionUseAll",
        "All" => "SimplifyLinqExpressionUseAny",
        _ => return,
    };
    let Some(pred) = call.args().next().and_then(Node::expr).filter(|e| e.kind().is_lambda()) else { return };
    let Some(body) = pred.body() else { return };
    let simple = body.is(Kind::PrefixUnaryExpression) && body.op() == "!" || body.is(Kind::BinaryExpression) && matches!(body.op(), "==" | "!=");
    if simple {
        let other = if m.name == "Any" { "All" } else { "Any" };
        let name = call.expr().and_then(Node::name);
        let edits = name.map_or(vec![], |n| {
            vec![delete(node.start()..call.start()), Edit { range: n.start()..n.start() + 3, text: other.into() }, replace(body, negate(ctx, body))]
        });
        ctx.report_fix(id, node, "The negation reads better inside the method", Safety::Safe, edits);
    }
}

/// Lets the call at the start of a branch decide, instead of the test in front of it.
fn single_call<'a>(branch: Node<'a>, test: Node<'a>, body: Node<'a>, is_call: impl Fn(Node<'a>) -> bool) -> Vec<Edit> {
    let first = if body.is(Kind::Block) { body.first_named() } else { Some(body) };
    let Some((statement, call)) =
        first.and_then(|s| Some((s, s.expr().filter(|e| s.is(Kind::ExpressionStatement) && e.is(Kind::InvocationExpression) && is_call(*e))?)))
    else {
        return vec![];
    };
    if only_statement(body).is_some() && branch.child(Field::Alternative).is_none() {
        return vec![replace(branch, statement.text())];
    }
    if body.is(Kind::Block) { vec![replace(test, call.text()), delete(whole_lines(statement))] } else { vec![] }
}

fn set_adding<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(condition), Some(body)) = (node.condition(), node.child(Field::Consequence)) else { return };
    let condition = condition.unparen();
    if !(condition.is(Kind::PrefixUnaryExpression) && condition.op() == "!") {
        return;
    }
    let Some(test) = condition.expr().map(Node::unparen) else { return };
    let Some(callee) = test.expr().filter(|c| c.is(Kind::MemberAccessExpression) && c.name().is_some_and(|n| n.text() == "Contains")) else {
        return;
    };
    let (Some(target), Some(name)) = (callee.expr(), callee.name()) else { return };
    let Some(key) = test.args().next().and_then(Node::expr) else { return };
    let added = body.walk().filter(|n| n.is(Kind::InvocationExpression)).any(|c| {
        ctx.model.call(c).is_some_and(|m| m.name == "Add")
            && c.expr().and_then(Node::expr).is_some_and(|r| r.same_code(target))
            && c.args().next().and_then(Node::expr).is_some_and(|k| k.same_code(key))
    });
    let edits = single_call(node, condition, body, |c| {
        ctx.model.call(c).is_some_and(|m| m.name == "Add")
            && c.expr().and_then(Node::expr).is_some_and(|r| r.same_code(target))
            && c.args().next().and_then(Node::expr).is_some_and(|k| k.same_code(key))
    });
    if added {
        ctx.report_fix("CanSimplifySetAddingWithSingleCall", name, "`Add` says whether the value was added", Safety::Safe, edits);
    }
}

fn dict_calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(condition), Some(body)) = (node.condition(), node.child(Field::Consequence)) else { return };
    let condition = condition.unparen();
    let Some(test) = condition.is(Kind::InvocationExpression).then_some(condition) else { return };
    let Some(callee) = test.expr().filter(|c| c.is(Kind::MemberAccessExpression) && c.expr().is_some()) else { return };
    let (Some(target), Some(name), Some(m)) = (callee.expr(), callee.name(), ctx.model.call(test)) else { return };
    let dict = ctx.model.ty(target);
    let dictionary = dict.def().is_some_and(|d| {
        d.is_named("System.Collections.Generic", "Dictionary")
            || d.is_named("System.Collections.Generic", "IReadOnlyDictionary")
            || d.is_named("System.Collections.Concurrent", "ConcurrentDictionary")
    });
    if !dictionary {
        return;
    }
    if m.name == "ContainsKey" && node.child(Field::Alternative).is_none() {
        if let Some(key) = test.args().next().and_then(Node::expr) {
            let removed = body.walk().filter(|n| n.is(Kind::InvocationExpression)).any(|c| {
                ctx.model.call(c).is_some_and(|m| m.name == "Remove")
                    && c.expr().and_then(Node::expr).is_some_and(|r| r.same_code(target))
                    && c.args().next().and_then(Node::expr).is_some_and(|k| k.same_code(key))
            });
            let edits = single_call(node, test, body, |c| {
                ctx.model.call(c).is_some_and(|m| m.name == "Remove")
                    && c.args().count() == 1
                    && c.expr().and_then(Node::expr).is_some_and(|r| r.same_code(target))
            });
            if removed {
                ctx.report_fix("CanSimplifyDictionaryRemovingWithSingleCall", name, "`Remove` already says whether the key was there", Safety::Safe, edits);
            }
        }
    }
}

/// `d.GetValueOrDefault(key, other)` for `d.TryGetValue(key, out var v) ? v : other`.
fn value_or_default<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, target: Node<'a>, name: Node<'a>, args: &[Node<'a>]) -> Vec<Edit> {
    let Some(other) = node.child(Field::Alternative).filter(|_| node.is(Kind::ConditionalExpression)) else { return vec![] };
    let ([key, value], dict) = (args, ctx.model.ty(target)) else { return vec![] };
    let Some(result) = dict.args().get(1).copied() else { return vec![] };
    let declared = value.last_leaf();
    let local = ctx.model.declared(declared).or_else(|| declared.ancestors().take_while(|a| value.contains(*a)).find_map(|a| ctx.model.declared(a)));
    let once = local.is_some_and(|l| ctx.model.nodes().filter(|(n, i)| *n != declared && n.is(Kind::Identifier) && i.sym == Sym::Local(l)).count() == 1);
    let known = type_name(ctx, node, "System.Collections.Generic", "CollectionExtensions") == "CollectionExtensions" && one_target(ctx);
    if !once || !known || !ctx.model.ty(node).same(result) || ctx.model.constant(other).is_none() && !other.is(Kind::DefaultExpression) {
        return vec![];
    }
    let default = other.is(Kind::DefaultExpression) || other.is(Kind::NullLiteral);
    let end = if default { ")".to_string() } else { format!(", {})", other.text()) };
    vec![Edit { range: name.start()..node.end(), text: format!("GetValueOrDefault({}{end}", key.text()) }, delete(node.start()..target.start())]
}

fn dict_try_get<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(test) = node.condition().map(Node::unparen) else { return };
    let Some(callee) = test.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    if ctx.model.call(test).is_none_or(|m| m.name != "TryGetValue") {
        return;
    }
    let Some(name) = callee.name() else { return };
    let Some(target) = callee.expr() else { return };
    let dict = ctx.model.ty(target);
    let dictionary = dict.def().is_some_and(|d| {
        d.is_named("System.Collections.Generic", "Dictionary")
            || d.is_named("System.Collections.Generic", "IReadOnlyDictionary")
            || d.is_named("System.Collections.Concurrent", "ConcurrentDictionary")
    });
    if !dictionary {
        return;
    }
    let args: Vec<Node<'a>> = test.args().collect();
    let Some(value) = args.get(1).copied().and_then(Node::expr) else { return };
    let variable = value.last_leaf().text();
    let reads = |e: Node<'a>| e.is(Kind::Identifier) && e.text() == variable;
    let matched = match node.kind() {
        Kind::ConditionalExpression => node.child(Field::Consequence).is_some_and(reads) && node.child(Field::Alternative).is_some(),
        Kind::IfStatement => {
            let assign = |body: Node<'a>| {
                let stmt = if body.is(Kind::Block) { body.first_named().filter(|_| body.named().count() == 1) } else { Some(body) };
                stmt.and_then(Node::expr).filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=")
            };
            let then = node.child(Field::Consequence).and_then(assign);
            let other = node.child(Field::Alternative).and_then(|e| if e.is(Kind::ElseClause) { e.body() } else { Some(e) }).and_then(assign);
            match (then, other) {
                (Some(a), Some(b)) => {
                    a.left().zip(a.right()).is_some_and(|(_, r)| reads(r))
                        && a.left().zip(b.left()).is_some_and(|(l, r)| l.same_code(r))
                        && b.right().is_some_and(|r| r.kind().is_literal() || r.is(Kind::NullLiteral))
                }
                _ => false,
            }
        }
        _ => false,
    };
    if matched {
        let edits = value_or_default(ctx, node, target, name, &args);
        ctx.report_fix("CanSimplifyDictionaryTryGetValueWithGetValueOrDefault", name, "`GetValueOrDefault` says this in one call", Safety::Safe, edits);
    }
}

fn indexed_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name)) = (callee.expr(), callee.name()) else { return };
    let accessor = name.text();
    let getter = accessor.starts_with("get_");
    let setter = accessor.starts_with("set_");
    if !getter && !setter {
        return;
    }
    let Some(prop) = accessor.split_once('_').map(|(_, n)| n).filter(|n| !n.is_empty()) else { return };
    let ty = ctx.model.ty(receiver);
    let com = ty.def().is_some_and(|d| d.attribute("ComImportAttribute").is_some() || d.attribute("InterfaceTypeAttribute").is_some());
    if !com {
        return;
    }
    let found = ctx.project.lookup(ty, "this[]").into_iter().chain(ctx.project.lookup(ty, prop)).find(|f| {
        let a = if getter { f.member.getter.as_ref() } else { f.member.setter.as_ref() };
        a.and_then(|a| a.method).is_some_and(|m| m.name == accessor)
    });
    let Some(found) = found.filter(|f| f.member.kind == MemberKind::Indexer || !f.member.params.is_empty()) else { return };
    let args: Vec<Node<'a>> = node.args().collect();
    if args.iter().any(|a| a.name().is_some()) {
        return;
    }
    let params = found.member.params.len();
    let (indices, value) = if setter {
        if args.len() != params + 1 {
            return;
        }
        (&args[..args.len() - 1], args.last().copied().and_then(Node::expr))
    } else {
        if args.len() != params {
            return;
        }
        (&args[..], None)
    };
    let Some(indices) = indices.iter().copied().map(Node::expr).collect::<Option<Vec<_>>>() else { return };
    let index = indices.iter().copied().map(Node::text).collect::<Vec<_>>().join(", ");
    let target = if found.member.kind == MemberKind::Indexer { format!("{prop}[{index}]") } else { prop.to_string() };
    let replacement = match value {
        Some(v) => format!("{}.{target} = {}", receiver.text(), v.text()),
        None => format!("{}.{target}", receiver.text()),
    };
    ctx.report_fix("UseIndexedProperty", name, "Use the indexed property instead of its accessor", Safety::Suggestion, vec![replace(node, replacement)]);
}

fn get_type_call<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)) else { return };
    let (Some(receiver), Some(name)) = (callee.expr(), callee.name()) else { return };
    if name.text() != "GetType" || node.args().next().is_some() {
        return;
    }
    if ctx.model.ty(receiver).is_named("System", "Type", 0) {
        let message = "The type of a `Type` object is always `RuntimeType`";
        ctx.report_fix("PossibleMistakenCallToGetType", name, message, Safety::Suggestion, vec![replace(node, receiver.text())]);
    }
}

fn lock_primitive<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr() else { return };
    let ty = ctx.model.ty(expr);
    let primitive = ty.def().is_some_and(|d| {
        d.namespace == "System.Threading" && matches!(d.name, "SemaphoreSlim" | "Semaphore" | "Mutex" | "ReaderWriterLockSlim" | "ReaderWriterLock" | "Monitor")
    });
    if primitive {
        ctx.report("SuspiciousLockOverSynchronizationPrimitive", expr, "This object is a lock itself; locking it protects nothing else");
    }
}

fn default_concrete<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    // `CancellationToken token = default` is an idiom.
    if node.ty().is_none() && node.parent().is_some_and(|p| p.is(Kind::Parameter)) {
        return;
    }
    let ty = if node.ty().is_some() { ctx.model.ty(node) } else { ctx.model.converted(node) };
    if !ty.is_known() || ty.is_type_param() || ty.has_error() {
        return;
    }
    let named = ty.def().map(|d| (d.namespace, d.name));
    let known = ty.is(Special::Boolean)
        || ty.is_numeric()
        || ty.is_reference_type()
        || matches!(named, Some(("System", "TimeSpan") | ("System.Threading", "CancellationToken") | ("System", "Guid")));
    if known {
        let zero = "0";
        let text = if ty.is(Special::Boolean) {
            "false".to_string()
        } else if ty.is_reference_type() {
            "null".to_string()
        } else if ty.is_numeric() {
            zero.to_string()
        } else {
            match named {
                Some(("System", "TimeSpan")) => format!("{}.Zero", cslint_rules_base::edits::type_name(ctx, node, "System", "TimeSpan")),
                Some(("System.Threading", "CancellationToken")) => {
                    format!("{}.None", cslint_rules_base::edits::type_name(ctx, node, "System.Threading", "CancellationToken"))
                }
                Some(("System", "Guid")) => format!("{}.Empty", cslint_rules_base::edits::type_name(ctx, node, "System", "Guid")),
                _ => return,
            }
        };
        // Only literals are allowed as the default of an optional parameter.
        let constant = matches!(text.as_str(), "0" | "false" | "null");
        let optional = node.parent().is_some_and(|p| p.is(Kind::Parameter)) && node.field() == Field::Value;
        // `default(long)` and `default(string)` also say the type, which `0` and `null` do not.
        let typed = node.ty().is_some() && (text == "null" || text == "0" && !ty.is(Special::Int32));
        let edits = if typed || optional && !constant { vec![] } else { vec![replace(node, text)] };
        ctx.report_fix("PreferConcreteValueOverDefault", node, "A named value says this better than `default`", Safety::Suggestion, edits);
    }
}

fn unused_label<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let mut used: rustc_hash::FxHashSet<&'a str> = Default::default();
    for n in root.walk().filter(|n| n.is(Kind::GotoStatement)) {
        if let Some(name) = n.name() {
            used.insert(name.text());
        }
    }
    for n in root.walk().filter(|n| n.is(Kind::LabeledStatement)) {
        if let Some(name) = n.name() {
            if !used.contains(name.text()) {
                ctx.report_fix(
                    "UnusedLabel",
                    name,
                    "Nothing jumps to this label",
                    Safety::Safe,
                    vec![delete(n.start()..name.next_leaf().and_then(Node::next_leaf).map_or(name.end(), Node::start))],
                );
            }
        }
    }
}

fn switch_arms<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let arms: Vec<Node<'a>> = node.find_all(Kind::SwitchExpressionArm).collect();
    if arms.len() < 2 {
        return;
    }
    let value = |a: &Node<'a>| a.child(Field::Expression);
    let same = value(&arms[0]).is_some_and(|first| arms.iter().all(|a| value(a).is_some_and(|v| v.same_code(first))));
    if !same {
        return;
    }
    let last_kept = arms[arms.len() - 2];
    let end = last_kept.next_sibling().filter(|s| s.text() == ",").map_or(last_kept.end(), Node::end);
    ctx.report_fix(
        "RedundantSwitchExpressionArms",
        arms[0].start()..end,
        "Every arm returns the same value",
        Safety::Safe,
        vec![delete(arms[0].start()..arms[arms.len() - 1].start())],
    );
}

fn merge_and<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let not_null = left.is(Kind::NegatedPattern) && left.child(Field::Pattern).is_some_and(|p| p.is(Kind::ConstantPattern) && p.text().trim() == "null");
    if not_null && right.ty().is_some() {
        if let Some(op) = node.operator() {
            ctx.report_fix(
                "MergeAndPattern",
                left.start()..op.end(),
                "The type test already excludes null",
                Safety::Safe,
                vec![delete(left.start()..right.start())],
            );
        }
    } else if left.ty().is_some() && right.is(Kind::RecursivePattern) {
        if let Some(op) = node.operator() {
            ctx.report_fix(
                "MergeAndPattern",
                op,
                "The property pattern can join the type pattern",
                Safety::Safe,
                if left.is(Kind::TypePattern) && right.ty().is_none() { vec![Edit { range: left.end()..right.start(), text: " ".into() }] } else { vec![] },
            );
        }
    }
}

fn math_clamp<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !(m.name == "Clamp" && m.container.is_named("System", "Math")) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [_, min, max] = args[..] else { return };
    if let (Some(a), Some(b)) = (ctx.model.constant(min).and_then(Const::as_int), ctx.model.constant(max).and_then(Const::as_int)) {
        if a > b {
            ctx.report("MathClampMinGreaterThanMax", args[0].start()..args[2].end(), "The minimum is above the maximum");
        }
    }
}
