//! ReSharper's stricter declaration, nullability and usage warnings.
use cslint_lint::project::Nullable;
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{Access, Const, Flags, MemberKind, MemberRef, Origin, Special, TypeKind};
use cslint_lint::semantic::ty::{Ann, TyKind};
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::edits::{receiver, replace_operation, type_name, without_attribute, without_declaration, without_element, without_word};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check { ids: &["FieldHidesInterfacePropertyWithDefaultImplementation"], kinds: &[Kind::VariableDeclarator], run: hides_default_property },
    Check {
        ids: &["RedundantDeclarationSemicolon"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::EnumDeclaration, Kind::InterfaceDeclaration],
        run: declaration_semicolon,
    },
    Check {
        ids: &["OperatorWithoutMatchedCheckedOperator"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration],
        run: unmatched_checked_operator,
    },
    Check { ids: &["PossibleInvalidOperationExceptionCollectionWasModified"], kinds: &[Kind::ForeachStatement], run: modified_while_enumerated },
    Check { ids: &["TryStatementsCanBeMerged"], kinds: &[Kind::TryStatement], run: nested_try },
    Check {
        ids: &["ImmutableArrayWithCollectionInitializer"],
        kinds: &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
        run: immutable_array_initializer,
    },
    Check { ids: &["PossiblyUnintendedSideEffectsInsideConditionalInvocation"], kinds: &[Kind::InvocationExpression], run: conditional_side_effects },
    Check { ids: &["CanSimplifyStringEscapeSequence"], kinds: &[Kind::StringLiteral, Kind::StringContent], run: long_escapes },
    Check { ids: &["EmptyExtensionBlock", "MoveToExtensionBlock"], kinds: &[Kind::ClassDeclaration], run: extension_blocks },
    Check {
        ids: &["IntroduceOptionalParameters.Global", "IntroduceOptionalParameters.Local"],
        kinds: &[Kind::ConstructorDeclaration],
        run: optional_constructor_parameters,
    },
    Check { ids: &["RedundantAttributeSuffix"], kinds: &[Kind::Attribute], run: attribute_suffix },
    Check {
        ids: &["SealedMemberInSealedClass"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration, Kind::EventDeclaration],
        run: sealed_member,
    },
    Check {
        ids: &["RedundantVirtualModifier", "RedundantAbstractModifier"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration, Kind::EventDeclaration],
        run: interface_modifier,
    },
    Check {
        ids: &["UnusedTypeParameter"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::RecordDeclaration,
            Kind::DelegateDeclaration,
            Kind::MethodDeclaration,
            Kind::LocalFunctionStatement,
        ],
        run: unused_type_parameter,
    },
    Check { ids: &["StaticMemberInGenericType"], kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration], run: static_in_generic },
    Check { ids: &["RedundantSetsRequiredMembersAttribute"], kinds: &[Kind::ConstructorDeclaration], run: sets_required },
    Check { ids: &["RedundantSuppressNullableWarningExpression"], kinds: &[Kind::PostfixUnaryExpression], run: redundant_bang },
    Check { ids: &["ThreadStaticFieldHasInitializer", "ThreadStaticAtInstanceField"], kinds: &[Kind::VariableDeclarator], run: thread_static },
    Check { ids: &["StaticMemberInitializerReferesToMemberBelow"], kinds: &[Kind::VariableDeclarator], run: static_below },
    Check {
        ids: &["ParameterOnlyUsedForPreconditionCheck.Global", "ParameterOnlyUsedForPreconditionCheck.Local"],
        kinds: &[Kind::Parameter],
        run: precondition_parameter,
    },
    Check { ids: &["SuspiciousParameterNameInArgumentNullException"], kinds: &[Kind::ObjectCreationExpression], run: argument_null_name },
    Check { ids: &["UnusedLocalFunction", "UnusedLocalFunction.Compiler"], kinds: &[Kind::LocalFunctionStatement], run: unused_local_function },
    Check { ids: &["UnusedLocalFunctionParameter"], kinds: &[Kind::LocalFunctionStatement], run: unused_local_parameter },
    Check { ids: &["UseNameofForDependencyProperty"], kinds: &[Kind::InvocationExpression], run: dependency_property_name },
    Check { ids: &["UseNullableAttributesSupportedByCompiler"], kinds: &[Kind::Attribute], run: nullable_attribute },
    Check { ids: &["UnusedLocalFunctionReturnValue"], kinds: &[Kind::LocalFunctionStatement], run: local_return_unused },
    Check { ids: &["RedundantWithExpression"], kinds: &[Kind::WithExpression], run: with_expression },
    Check { ids: &["RedundantNullableDirective", "IDE0240", "UnusedNullableDirective"], kinds: &[Kind::CompilationUnit], run: nullable_directive },
    Check { ids: &["ShebangDirectiveBadPlacement"], kinds: &[Kind::CompilationUnit], run: shebang_directive },
    Check { ids: &["CA2266", "CA2267"], kinds: &[Kind::CompilationUnit], run: file_based_entry },
    Check { ids: &["RedundantRecordClassKeyword"], kinds: &[Kind::RecordDeclaration], run: record_class_keyword },
    Check { ids: &["PureAttributeOnVoidMethod"], kinds: &[Kind::MethodDeclaration], run: pure_void_method },
    Check { ids: &["PossiblyUnintendedUsageParameterlessGetExpressionType"], kinds: &[Kind::InvocationExpression], run: parameterless_get_expression_type },
    Check { ids: &["MathAbsMethodIsRedundant"], kinds: &[Kind::InvocationExpression], run: math_abs_redundant },
    Check { ids: &["GCSuppressFinalizeForTypeWithoutDestructor"], kinds: &[Kind::InvocationExpression], run: gc_suppress_finalize },
    Check {
        ids: &["OperationContractWithoutServiceContract", "OneWayOperationContractWithReturnType"],
        kinds: &[Kind::MethodDeclaration],
        run: operation_contract,
    },
    Check { ids: &["PartialMethodWithSinglePart", "PartialMethodParameterNameMismatch"], kinds: &[Kind::MethodDeclaration], run: partial_method },
    Check {
        ids: &["PartialTypeWithSinglePart"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration],
        run: partial_type,
    },
    Check { ids: &["RedundantStringToCharArrayCall"], kinds: &[Kind::ForeachStatement], run: string_to_char_array },
    Check { ids: &["SpinLockInReadonlyField"], kinds: &[Kind::VariableDeclarator], run: spinlock_readonly },
    Check { ids: &["UnassignedGetOnlyAutoProperty"], kinds: &[Kind::PropertyDeclaration], run: unassigned_get_only },
    Check { ids: &["RedundantExplicitPositionalPropertyDeclaration"], kinds: &[Kind::PropertyDeclaration], run: positional_property },
    Check { ids: &["DuplicateKeyCollectionInitialization"], kinds: &[Kind::InitializerExpression], run: duplicate_keys },
    Check { ids: &["UsageOfDefaultStructEquality"], kinds: &[Kind::InvocationExpression], run: default_struct_equality },
    Check { ids: &["ReferenceEqualsWithValueType"], kinds: &[Kind::InvocationExpression], run: reference_equals_value },
    Check { ids: &["ReturnOfUsingVariable"], kinds: &[Kind::ReturnStatement], run: return_of_using },
    Check { ids: &["EventNeverInvoked"], kinds: &[Kind::VariableDeclarator], run: event_never_invoked },
    Check { ids: &["EventUnsubscriptionViaAnonymousDelegate"], kinds: &[Kind::AssignmentExpression], run: event_unsubscription },
    Check { ids: &["AccessToStaticMemberViaDerivedType"], kinds: &[Kind::MemberAccessExpression], run: static_via_derived },
    Check {
        ids: &["ConditionalAccessQualifierIsNonNullableAccordingToAPIContract"],
        kinds: &[Kind::ConditionalAccessExpression],
        run: conditional_access_nonnull,
    },
    Check { ids: &["LocalFunctionHidesMethod"], kinds: &[Kind::LocalFunctionStatement], run: local_hides_method },
    Check {
        ids: &["NonAtomicCompoundOperator"],
        kinds: &[Kind::AssignmentExpression, Kind::PostfixUnaryExpression, Kind::PrefixUnaryExpression],
        run: non_atomic_compound,
    },
    Check { ids: &["RedundantPartialMethodEmptyImplementation"], kinds: &[Kind::MethodDeclaration], run: partial_empty_impl },
    Check { ids: &["UnusedAnonymousMethodSignature"], kinds: &[Kind::AnonymousMethodExpression], run: unused_anon_signature },
    Check { ids: &["UnusedParameterInPartialMethod"], kinds: &[Kind::MethodDeclaration], run: unused_partial_param },
    Check { ids: &["WithExpressionModifiesAllMembers"], kinds: &[Kind::WithExpression], run: with_modifies_all },
    Check { ids: &["AssignmentInsteadOfDiscard"], kinds: &[Kind::AssignmentExpression], run: assignment_instead_of_discard },
    Check { ids: &["BaseMethodCallWithDefaultParameter"], kinds: &[Kind::InvocationExpression], run: base_default_param },
    Check { ids: &["CapturedPrimaryConstructorParameterIsMutable"], kinds: &[Kind::Parameter], run: captured_primary_param },
    Check {
        ids: &[
            "ConditionIsAlwaysTrueOrFalse",
            "ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract",
            "PossibleNullReferenceException",
            "PossibleInvalidOperationException",
            "ExpressionIsAlwaysNull",
            "AssignNullToNotNullAttribute",
            "CS8607",
            "IntVariableOverflowInCheckedContext",
            "IntVariableOverflowInUncheckedContext",
            "SuspiciousMathSignMethod",
            "ValueRangeAttributeViolation",
        ],
        kinds: &[Kind::CompilationUnit],
        run: certain_conditions,
    },
    Check { ids: &["ConstantConditionalAccessQualifier"], kinds: &[Kind::ConditionalAccessExpression], run: constant_conditional_access },
    Check { ids: &["EnumerableSumInExplicitUncheckedContext"], kinds: &[Kind::InvocationExpression], run: sum_unchecked },
    Check { ids: &["FormatStringProblem"], kinds: &[Kind::InvocationExpression], run: format_string_problem },
    Check { ids: &["FunctionRecursiveOnAllPaths"], kinds: &[Kind::MethodDeclaration], run: recursive_all_paths },
    Check { ids: &["IndexingByInvalidRange"], kinds: &[Kind::RangeExpression], run: invalid_range },
    Check { ids: &["IteratorMethodResultIsIgnored"], kinds: &[Kind::InvocationExpression], run: iterator_result_ignored },
    Check { ids: &["MethodOverloadWithOptionalParameter", "OptionalParameterHierarchyMismatch"], kinds: &[Kind::MethodDeclaration], run: optional_param_rules },
    Check { ids: &["PossiblyImpureMethodCallOnReadonlyVariable"], kinds: &[Kind::InvocationExpression], run: impure_readonly_call },
    Check {
        ids: &["PropertyFieldKeywordIsNeverAssigned", "PropertyFieldKeywordIsNeverUsed"],
        kinds: &[Kind::PropertyDeclaration],
        run: property_field_keyword,
    },
    Check { ids: &["RedundantCapacityArgument"], kinds: &[Kind::ObjectCreationExpression], run: redundant_capacity },
    Check { ids: &["StringSpanComparison"], kinds: &[Kind::BinaryExpression], run: string_span_comparison },
    Check { ids: &["UnassignedReadonlyField.Compiler"], kinds: &[Kind::VariableDeclarator], run: unassigned_readonly },
    Check { ids: &["UselessBinaryOperation"], kinds: &[Kind::BinaryExpression], run: useless_binary_op },
    Check { ids: &["RedundantOverflowCheckingContext"], kinds: &[Kind::CheckedExpression, Kind::CheckedStatement], run: redundant_overflow_context },
    Check { ids: &["ReplaceObjectPatternWithVarPattern"], kinds: &[Kind::IsPatternExpression], run: object_pattern_to_var },
    Check { ids: &["LongLiteralEndingLowerL"], kinds: &[Kind::IntegerLiteral], run: long_literal_suffix },
    Check { ids: &["ByRefArgumentIsVolatileField"], kinds: &[Kind::Argument], run: volatile_by_ref },
    Check { ids: &["NegativeIndex"], kinds: &[Kind::InvocationExpression], run: negative_index },
    Check { ids: &["InterpolatedStringExpressionIsNotIFormattable"], kinds: &[Kind::InterpolatedStringExpression], run: interpolated_not_formattable },
    Check { ids: &["NotNullOrRequiredMemberIsNotInitialized"], kinds: &[Kind::ConstructorDeclaration], run: required_not_initialized },
    Check { ids: &["NotResolvedInText"], kinds: &[Kind::Attribute], run: not_resolved_in_text },
    Check { ids: &["OperatorIsCanBeUsed"], kinds: &[Kind::BinaryExpression], run: operator_is_can_be_used },
    Check {
        ids: &["RedundantNullnessAttributeWithNullableReferenceTypes"],
        kinds: &[Kind::Parameter, Kind::PropertyDeclaration],
        run: redundant_nullness_attribute,
    },
    Check { ids: &["ReturnValueOfPureMethodIsNotUsed"], kinds: &[Kind::InvocationExpression], run: pure_return_unused },
    Check {
        ids: &["UnusedField.Compiler", "NotAccessedField.Compiler", "UnassignedField.Compiler"],
        kinds: &[Kind::VariableDeclarator],
        run: field_compiler_warnings,
    },
    Check { ids: &["FunctionNeverReturns", "IteratorNeverReturns"], kinds: &[Kind::MethodDeclaration], run: method_never_returns },
    Check { ids: &["PossibleInterfaceMemberAmbiguity"], kinds: &[Kind::InterfaceDeclaration], run: interface_member_ambiguity },
    Check { ids: &["UseNullableReferenceTypesAnnotationSyntax"], kinds: &[Kind::Parameter, Kind::PropertyDeclaration], run: use_nullable_syntax },
    Check { ids: &["VariableLengthStringHexEscapeSequence"], kinds: &[Kind::StringLiteral], run: variable_length_hex },
    Check { ids: &["BaseMemberHasParams"], kinds: &[Kind::MethodDeclaration], run: base_member_has_params },
    Check { ids: &["ClassCannotBeInstantiated"], kinds: &[Kind::ClassDeclaration], run: class_cannot_be_instantiated },
    Check { ids: &["ReturnTypeCanBeNotNullable"], kinds: &[Kind::MethodDeclaration], run: return_type_not_nullable },
    Check { ids: &["VariableCanBeNotNullable"], kinds: &[Kind::VariableDeclarator], run: variable_not_nullable },
    Check { ids: &["StructLacksIEquatable.Global", "StructLacksIEquatable.Local"], kinds: &[Kind::StructDeclaration], run: struct_lacks_iequatable },
    Check { ids: &["DefaultStructEqualityIsUsed.Global", "DefaultStructEqualityIsUsed.Local"], kinds: &[Kind::StructDeclaration], run: default_equality_used },
    Check { ids: &["MergeNestedPropertyPatterns"], kinds: &[Kind::PropertyPatternClause], run: merge_nested_patterns },
    Check { ids: &["RedundantAttributeParentheses"], kinds: &[Kind::Attribute], run: attribute_parentheses },
    Check { ids: &["RedundantAttributeUsageProperty"], kinds: &[Kind::Attribute], run: attribute_usage_property },
    Check { ids: &["RedundantQueryOrderByAscendingKeyword"], kinds: &[Kind::OrderByClause], run: query_ascending },
    Check { ids: &["ReplaceSliceWithRangeIndexer"], kinds: &[Kind::InvocationExpression], run: slice_range_indexer },
    Check { ids: &["UseDiscardAssignment"], kinds: &[Kind::LocalDeclarationStatement], run: use_discard_assignment },
    Check { ids: &["UseEmptyTypesField"], kinds: &[Kind::ArrayCreationExpression], run: use_empty_types },
    Check { ids: &["UseUtf8StringLiteral"], kinds: &[Kind::InvocationExpression], run: use_utf8_literal },
    Check { ids: &["InvokeAsExtensionMemberFromSameClass"], kinds: &[Kind::InvocationExpression], run: invoke_extension_same_class },
    Check { ids: &["ConvertConditionalTernaryExpressionToSwitchExpression"], kinds: &[Kind::ConditionalExpression], run: ternary_to_switch },
    Check { ids: &["DuplicatedSwitchExpressionArms"], kinds: &[Kind::SwitchExpression], run: duplicated_switch_arms },
    Check { ids: &["SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault"], kinds: &[Kind::SwitchExpression], run: switch_enum_default },
    Check { ids: &["ReplaceSequenceEqualWithConstantPattern"], kinds: &[Kind::InvocationExpression], run: sequence_equal_pattern },
    Check { ids: &["UseRawString"], kinds: &[Kind::VerbatimStringLiteral], run: use_raw_string },
    Check { ids: &["StructCanBeMadeReadOnly"], kinds: &[Kind::StructDeclaration], run: struct_can_be_readonly },
    Check { ids: &["RedundantReadonlyModifier"], kinds: &[Kind::MethodDeclaration], run: redundant_readonly_modifier },
    Check { ids: &["UseWithExpressionToCopyRecord", "UseWithExpressionToCopyStruct"], kinds: &[Kind::ObjectCreationExpression], run: copy_with_expression },
    Check { ids: &["UseWithExpressionToCopyAnonymousObject"], kinds: &[Kind::AnonymousObjectCreationExpression], run: copy_anonymous_with },
    Check { ids: &["ChangeFieldTypeToSystemThreadingLock"], kinds: &[Kind::VariableDeclarator], run: field_to_lock },
    Check { ids: &["CA1418"], kinds: &[Kind::Attribute], run: ca1418_platform_name },
    Check { ids: &["CA1857", "ConstantExpected"], kinds: &[Kind::InvocationExpression], run: constant_expected_args },
    Check { ids: &["CA2264"], kinds: &[Kind::InvocationExpression], run: throw_if_null_value },
    Check { ids: &["CA2265"], kinds: &[Kind::BinaryExpression], run: span_default_compare },
    Check { ids: &["GenericEnumeratorNotDisposed"], kinds: &[Kind::LocalDeclarationStatement], run: enumerator_not_disposed },
    Check {
        ids: &["OutParameterValueIsAlwaysDiscarded.Global", "OutParameterValueIsAlwaysDiscarded.Local"],
        kinds: &[Kind::MethodDeclaration],
        run: out_parameter_discarded,
    },
    Check {
        ids: &["AnnotationRedundancyAtValueType"],
        kinds: &[Kind::FieldDeclaration, Kind::Parameter, Kind::PropertyDeclaration],
        run: annotation_on_value_type,
    },
    Check {
        ids: &["MultipleNullableAttributesUsage"],
        kinds: &[Kind::FieldDeclaration, Kind::Parameter, Kind::PropertyDeclaration],
        run: multiple_nullable_attributes,
    },
    Check { ids: &["ContractAnnotationNotParsed"], kinds: &[Kind::Attribute], run: contract_annotation_parse },
    Check { ids: &["CanUseHashCodeCombine"], kinds: &[Kind::InvocationExpression], run: tuple_hashcode_combine },
    Check { ids: &["DefaultValueAttributeForOptionalParameter"], kinds: &[Kind::Parameter], run: default_value_optional },
    Check { ids: &["RedundantDictionaryContainsKeyBeforeAdding"], kinds: &[Kind::IfStatement], run: dictionary_contains_before_add },
    Check {
        ids: &[
            "RedundantNotNullConstraint",
            "RedundantNullableAnnotationOnReferenceTypeConstraint",
            "RedundantNullableAnnotationOnTypeConstraintHasNonNullableBaseType",
            "RedundantNullableAnnotationOnTypeConstraintHasNonNullableTypeKind",
        ],
        kinds: &[Kind::TypeParameterConstraintsClause],
        run: constraints_nullability,
    },
    Check { ids: &["RedundantNullableTypeMark"], kinds: &[Kind::IsExpression, Kind::IsPatternExpression], run: nullable_type_mark },
    Check { ids: &["RedundantParams"], kinds: &[Kind::MethodDeclaration], run: redundant_params },
    Check { ids: &["RedundantWithCancellation"], kinds: &[Kind::InvocationExpression], run: redundant_with_cancellation },
    Check { ids: &["ShortLivedHttpClient"], kinds: &[Kind::ObjectCreationExpression], run: short_lived_http_client },
    Check { ids: &["AllUnderscoreLocalParameterName"], kinds: &[Kind::Parameter], run: all_underscore_parameter },
    Check { ids: &["MeaninglessDefaultParameterValue"], kinds: &[Kind::Parameter], run: meaningless_default_param },
    Check { ids: &["LambdaShouldNotCaptureContext"], kinds: &[Kind::InvocationExpression], run: lambda_capture_context },
    Check { ids: &["PrivateFieldCanBeConvertedToLocalVariable"], kinds: &[Kind::VariableDeclarator], run: private_field_to_local },
    Check { ids: &["PatternIsRedundant"], kinds: &[Kind::OrPattern], run: redundant_or_pattern },
    Check { ids: &["NonConstantEqualityExpressionHasConstantResult"], kinds: &[Kind::BinaryExpression], run: enum_bitmask_constant_result },
    Check { ids: &["ValueTupleHashCodeIgnoresElements"], kinds: &[Kind::InvocationExpression], run: tuple_hashcode_ignores_elements },
    Check {
        ids: &["AnnotationConflictInHierarchy", "AnnotationRedundancyInHierarchy"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration],
        run: hierarchy_annotations,
    },
    Check { ids: &["AsyncIteratorInvocationWithoutAwaitForeach"], kinds: &[Kind::InvocationExpression], run: async_iterator_ignored },
    Check { ids: &["PossibleInfiniteInheritance"], kinds: &[Kind::ClassDeclaration, Kind::RecordDeclaration], run: infinite_inheritance },
    Check { ids: &["PossibleUnintendedLinearSearchInSet"], kinds: &[Kind::InvocationExpression], run: linear_search_set },
    Check { ids: &["PossiblyMistakenUseOfCancellationToken"], kinds: &[Kind::InvocationExpression], run: mistaken_cancellation },
    Check { ids: &["OptionalParameterRefOut"], kinds: &[Kind::Parameter], run: optional_ref_out },
    Check { ids: &["RedundantAccessorBody"], kinds: &[Kind::AccessorDeclaration], run: redundant_accessor_body },
    Check { ids: &["RedundantCollectionInitializerElementBraces"], kinds: &[Kind::InitializerExpression], run: collection_element_braces },
    Check { ids: &["RedundantImmediateDelegateInvocation"], kinds: &[Kind::InvocationExpression], run: immediate_delegate_invocation },
    Check { ids: &["RedundantSpreadElement"], kinds: &[Kind::SpreadElement], run: redundant_spread },
    Check { ids: &["RedundantEmptyWithElement"], kinds: &[Kind::WithElement], run: redundant_empty_with },
    Check { ids: &["ExtractCommonPropertyPattern"], kinds: &[Kind::PropertyPatternClause], run: extract_common_pattern },
    Check { ids: &["InvocationIsSkipped"], kinds: &[Kind::InvocationExpression], run: invocation_skipped },
    Check { ids: &["PreferExplicitlyProvidedTupleComponentName"], kinds: &[Kind::MemberAccessExpression], run: tuple_component_name },
    Check { ids: &["RawStringCanBeSimplified"], kinds: &[Kind::RawStringLiteral], run: raw_string_simplify },
    Check { ids: &["UsingStatementResourceInitializationExpression"], kinds: &[Kind::InvocationExpression], run: using_object_initializer },
    Check {
        ids: &["InconsistentOrderOfLocks"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration],
        run: inconsistent_lock_order,
    },
    Check {
        ids: &["ReadAccessInDoubleCheckLocking", "PossibleMultipleWriteAccessInDoubleCheckLocking", "NonVolatileFieldInDoubleCheckLocking"],
        kinds: &[Kind::LockStatement],
        run: read_access_double_check,
    },
    Check { ids: &["RedundantOverload.Global", "RedundantOverload.Local"], kinds: &[Kind::MethodDeclaration], run: redundant_overload },
    Check { ids: &["UseFormatSpecifierInFormatString"], kinds: &[Kind::InvocationExpression], run: format_specifier_in_string },
    Check { ids: &["ConvertClosureToMethodGroup"], kinds: &[Kind::LambdaExpression, Kind::AnonymousMethodExpression], run: convert_closure_method_group },
    Check { ids: &["JoinNullCheckWithUsage"], kinds: &[Kind::IfStatement], run: join_null_check },
    Check { ids: &["ReplaceConditionalExpressionWithNullCoalescing"], kinds: &[Kind::ConditionalExpression], run: conditional_null_coalescing },
    Check { ids: &["ReplaceWithOfType"], kinds: &[Kind::InvocationExpression], run: replace_with_of_type },
    Check { ids: &["UseSwitchCasePatternVariable"], kinds: &[Kind::CaseLabel], run: switch_case_pattern_variable },
    Check { ids: &["UseUnsignedRightShiftOperator"], kinds: &[Kind::CastExpression], run: unsigned_right_shift },
    Check { ids: &["UseWithExpressionToCopyTuple"], kinds: &[Kind::TupleExpression], run: copy_tuple_with },
    Check { ids: &["WithExpressionInsteadOfInitializer"], kinds: &[Kind::WithExpression], run: with_instead_initializer },
    Check { ids: &["ArrangeVarKeywordsInDeconstructingDeclaration"], kinds: &[Kind::AssignmentExpression], run: arrange_var_deconstruction },
    Check { ids: &["ArrangeDefaultValueWhenTypeNotEvident"], kinds: &[Kind::AssignmentExpression], run: arrange_default_not_evident },
    Check { ids: &["ReplaceAutoPropertyWithComputedProperty"], kinds: &[Kind::PropertyDeclaration], run: computed_property },
    Check { ids: &["ConvertConstructorToMemberInitializers"], kinds: &[Kind::ConstructorDeclaration], run: constructor_to_initializers },
    Check { ids: &["CanReplaceCastWithVariableType"], kinds: &[Kind::VariableDeclarator], run: cast_to_variable_type },
    Check { ids: &["MoreSpecificForeachVariableTypeAvailable"], kinds: &[Kind::ForeachStatement], run: more_specific_foreach },
    Check { ids: &["ReplaceWithPrimaryConstructorParameter"], kinds: &[Kind::FieldDeclaration], run: primary_parameter_field },
    Check { ids: &["TypeParameterCanBeVariant"], kinds: &[Kind::InterfaceDeclaration, Kind::DelegateDeclaration], run: type_parameter_variance },
    Check { ids: &["UseCancellationTokenForIAsyncEnumerable"], kinds: &[Kind::ForeachStatement], run: async_enumerable_cancellation },
    Check { ids: &["CA2016", "MethodSupportsCancellation"], kinds: &[Kind::InvocationExpression], run: forward_cancellation_token },
    Check { ids: &["AsyncVoidThrowException"], kinds: &[Kind::ThrowStatement], run: async_void_rethrow },
    Check { ids: &["ConvertIfDoToWhile"], kinds: &[Kind::IfStatement], run: if_do_to_while },
    Check { ids: &["DisposeOnUsingVariable"], kinds: &[Kind::InvocationExpression], run: dispose_on_using },
    Check { ids: &["ReturnOfTaskProducedByUsingVariable"], kinds: &[Kind::ReturnStatement], run: return_task_of_using },
    Check { ids: &["RedundantCallerArgumentExpressionDefaultValue"], kinds: &[Kind::InvocationExpression], run: redundant_caller_expression_arg },
    Check { ids: &["RedundantAlwaysMatchSubpattern"], kinds: &[Kind::Subpattern], run: always_match_subpattern },
    Check { ids: &["RedundantIsBeforeRelationalPattern"], kinds: &[Kind::IsPatternExpression], run: redundant_is_relational },
    Check { ids: &["RedundantFixedPointerDeclaration"], kinds: &[Kind::FixedStatement], run: redundant_fixed_pointer },
    Check { ids: &["MoveVariableDeclarationInsideLoopCondition"], kinds: &[Kind::VariableDeclarator], run: move_variable_into_loop_condition },
    Check { ids: &["NotAccessedOutParameterVariable"], kinds: &[Kind::LocalDeclarationStatement], run: not_accessed_out_parameter },
    Check { ids: &["MemberInitializerValueIgnored"], kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration], run: member_initializer_ignored },
    Check { ids: &["PossibleMistakenSystemTypeArgument"], kinds: &[Kind::InvocationExpression], run: mistaken_system_type_argument },
    Check { ids: &["PossibleUnintendedQueryableAsEnumerable"], kinds: &[Kind::InvocationExpression], run: queryable_as_enumerable },
    Check { ids: &["InvokeAsExtensionMember"], kinds: &[Kind::InvocationExpression], run: invoke_extension_member },
    Check { ids: &["UnreachableSwitchCaseDueToIntegerAnalysis"], kinds: &[Kind::SwitchStatement], run: unreachable_switch_case },
    Check {
        ids: &["SuspiciousTypeConversion.Global"],
        kinds: &[Kind::InvocationExpression, Kind::ForeachStatement, Kind::CastExpression, Kind::IsPatternExpression],
        run: suspicious_type_conversion,
    },
    Check { ids: &["NotDisposedResource"], kinds: &[Kind::VariableDeclarator], run: not_disposed_resource },
    Check { ids: &["NotDisposedResourceIsReturned"], kinds: &[Kind::ReturnStatement], run: resource_returned },
    Check { ids: &["NotDisposedResourceIsReturnedByProperty"], kinds: &[Kind::PropertyDeclaration], run: resource_returned_by_property },
    Check { ids: &["PossibleStructMemberModificationOfNonVariableStruct"], kinds: &[Kind::AssignmentExpression], run: struct_member_modification },
    Check { ids: &["PossiblyMissingIndexerInitializerComma"], kinds: &[Kind::AssignmentExpression], run: missing_indexer_comma },
    Check { ids: &["DuplicatedStatements"], kinds: &[Kind::IfStatement], run: duplicated_statements },
    Check { ids: &["CanReplaceCastWithTypeArgument", "CanReplaceCastWithLambdaReturnType"], kinds: &[Kind::CastExpression], run: cast_style_hint },
    Check {
        ids: &["InheritdocInvalidUsage"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration, Kind::EventDeclaration],
        run: invalid_inheritdoc,
    },
    Check { ids: &["UnusedPositionalParameterCompiler"], kinds: &[Kind::RecordDeclaration], run: unused_positional_parameter },
    Check { ids: &["FormatSpecifierCapturesRightBraces"], kinds: &[Kind::InvocationExpression, Kind::Interpolation], run: format_braces },
    Check { ids: &["PatternNeverMatches"], kinds: &[Kind::IsPatternExpression, Kind::SwitchExpressionArm, Kind::CaseLabel], run: pattern_never_matches },
    Check { ids: &["PatternAlwaysMatches"], kinds: &[Kind::IsPatternExpression, Kind::SwitchExpressionArm, Kind::CaseLabel], run: pattern_always_matches },
    Check { ids: &["PatternIsAlwaysTrueOrFalse"], kinds: &[Kind::IsPatternExpression], run: pattern_bool },
    Check { ids: &["IsExpressionAlwaysFalse", "IsExpressionAlwaysTrue"], kinds: &[Kind::IsExpression], run: is_expression_constant },
    Check { ids: &["SuppressNullableWarningExpressionAsInvertedIsExpression"], kinds: &[Kind::IsExpression], run: suppress_as_inverted_is },
    Check { ids: &["NotObservableAnnotationRedundancy"], kinds: &[Kind::PropertyDeclaration], run: not_observable_annotation },
    Check { ids: &["UseNameofExpressionForPartOfTheString"], kinds: &[Kind::StringLiteral, Kind::VerbatimStringLiteral], run: use_nameof_part },
    Check { ids: &["AccessRightsInText", "StaticProblemInText", "MultipleResolveCandidatesInText"], kinds: &[Kind::Attribute], run: debugger_display_text },
    Check { ids: &["AddressOfMarshalByRefObject"], kinds: &[Kind::Argument], run: marshal_by_ref_argument },
    Check { ids: &["ConstructorInitializerLoop"], kinds: &[Kind::ConstructorDeclaration], run: constructor_initializer_loop },
    Check { ids: &["UselessComparisonToIntegralConstant"], kinds: &[Kind::BinaryExpression], run: useless_integral_comparison },
    Check { ids: &["MoveToExistingPositionalDeconstructionPattern"], kinds: &[Kind::RecursivePattern], run: move_to_positional_deconstruction },
    Check { ids: &["SwitchStatementForEnumMissesDefaultSection"], kinds: &[Kind::SwitchStatement], run: enum_switch_missing_default },
];

fn suffix(access: Access) -> &'static str {
    if access == Access::Private { "Local" } else { "Global" }
}

fn attribute_simple<'a>(name: Node<'a>) -> &'a str {
    let text = name.text();
    let last = text.rsplit('.').next().unwrap_or(text);
    last.strip_suffix("Attribute").unwrap_or(last)
}

fn attribute_suffix<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let text = name.text();
    if text.len() > "Attribute".len() && text.ends_with("Attribute") {
        let range = name.end() - 9..name.end();
        ctx.report_fix(
            "RedundantAttributeSuffix",
            range.clone(),
            "The `Attribute` suffix is not needed",
            Safety::Safe,
            vec![Edit { range, text: String::new() }],
        );
    }
}

fn sealed_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(sealed) = node.modifiers().find(|m| m.text() == "sealed") else { return };
    if ctx.model.member_at(node).is_some_and(|m| m.container.is_sealed()) {
        ctx.report_fix("SealedMemberInSealedClass", sealed, "A sealed class already makes every override sealed", Safety::Safe, vec![without_word(sealed)]);
    }
}

fn interface_modifier<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.container.is_interface()) else { return };
    let _ = m;
    for modifier in node.modifiers() {
        match modifier.text() {
            "virtual" if !node.has_modifier("static") => {
                ctx.report_fix("RedundantVirtualModifier", modifier, "Interface members are virtual already", Safety::Safe, vec![without_word(modifier)])
            }
            "abstract" if !node.has_modifier("static") => {
                ctx.report_fix("RedundantAbstractModifier", modifier, "Interface members are abstract already", Safety::Safe, vec![without_word(modifier)])
            }
            _ => {}
        }
    }
}

/// Removes a type parameter nothing in the declaration uses, when no reference passes it explicitly.
fn remove_type_parameter<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, p: &cslint_lint::semantic::symbol::TypeParamRef<'a>) -> Vec<Edit> {
    let owner = match ctx.model.member_at(node) {
        Some(m) if !m.type_params.is_empty() => {
            let single = m.container.decls.get().is_some_and(|d| d.len() == 1);
            if !single || m.is_externally_visible() || m.is_override() || m.explicit_interface.is_some() || ctx.usage.may_mean(m.name) {
                return vec![];
            }
            Sym::Member(m)
        }
        _ => match ctx.model.type_at(node) {
            Some(t) if t.type_params.get().is_some_and(|p| !p.is_empty()) => {
                let single = t.decls.get().is_some_and(|d| d.len() == 1);
                let outer = t.container.is_none_or(|c| c.decls.get().is_some_and(|d| d.len() == 1));
                if !single || !outer || t.is_externally_visible() || ctx.usage.may_mean(t.name) {
                    return vec![];
                }
                Sym::Type(t)
            }
            _ => return vec![],
        },
    };
    let params: &[cslint_lint::semantic::symbol::TypeParamRef<'a>] = match owner {
        Sym::Member(m) => m.type_params,
        Sym::Type(t) => t.type_params.get().copied().unwrap_or(&[]),
        _ => &[],
    };
    let Some(index) = params.iter().position(|x| std::ptr::eq(*x, *p)) else { return vec![] };
    let Some(decl) = p.decl.filter(|d| node.contains(*d)) else { return vec![] };
    let Some(list) = decl.parent().filter(|l| l.is(Kind::TypeParameterList)) else { return vec![] };
    let mut edits =
        if list.find_all(Kind::TypeParameter).count() == 1 { vec![delete(list.range())] } else { vec![cslint_rules_base::edits::without_element(decl)] };
    for clause in node.find_all(Kind::TypeParameterConstraintsClause) {
        let named = clause.walk().find(|n| n.is(Kind::Identifier)).is_some_and(|n| n.text() == p.name);
        if named {
            edits.push(delete(whole_lines(clause)));
        }
    }
    // Explicit type arguments at references go too.
    for (ref_node, _) in ctx.model.nodes().filter(|(n, i)| n.is(Kind::GenericName) && i.sym == owner) {
        let Some(args) = ref_node.find(Kind::TypeArgumentList) else { continue };
        let items: Vec<Node<'a>> = args.named().collect();
        if items.len() != params.len() {
            return vec![];
        }
        if params.len() == 1 {
            if let Some(name) = ref_node.name() {
                edits.push(delete(name.end()..args.end()));
            }
        } else {
            edits.push(cslint_rules_base::edits::without_element(items[index]));
        }
    }
    edits
}

fn unused_type_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let decls: Vec<Node<'a>> =
        node.child(Field::TypeParameters).or_else(|| node.find(Kind::TypeParameterList)).into_iter().flat_map(|l| l.find_all(Kind::TypeParameter)).collect();
    if decls.is_empty() {
        return;
    }
    let params: &[cslint_lint::semantic::symbol::TypeParamRef<'a>] = match ctx.model.member_at(node) {
        Some(m) if !m.type_params.is_empty() => m.type_params,
        _ => ctx.model.type_at(node).and_then(|t| t.type_params.get()).copied().unwrap_or(&[]),
    };
    for p in params {
        let used = node.walk().any(|n| {
            n != node
                && ctx.model.sym(n) == Sym::Param(p)
                && !n.parent().is_some_and(|par| par.is(Kind::TypeParameter) || par.is(Kind::TypeParameterConstraintsClause))
        });
        if !used {
            if let Some(name) = p.decl.and_then(Node::name) {
                let edits = remove_type_parameter(ctx, node, p);
                ctx.report_fix("UnusedTypeParameter", name, format!("Type parameter `{}` is never used", p.name), Safety::Suggestion, edits);
            }
        }
    }
}

fn static_in_generic<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let params = m.container.all_type_params();
    if params.is_empty() || !m.is_static() || m.is_const() {
        return;
    }
    let uses_param = |p: cslint_lint::semantic::symbol::TypeParamRef<'a>| params.iter().any(|q| std::ptr::eq(*q, p));
    let depends_on_type = m.ty.contains_param(&uses_param) || node.walk().any(|n| matches!(ctx.model.sym(n), Sym::Param(p) if uses_param(p)));
    if depends_on_type {
        return;
    }
    let auto_property = node.is(Kind::PropertyDeclaration)
        && m.is_property()
        && node
            .child(Field::Accessors)
            .is_some_and(|l| l.find_all(Kind::AccessorDeclaration).all(|a| a.body().is_none() && !a.has(Kind::ArrowExpressionClause)));
    if m.is_field() || auto_property {
        if let Some(name) = node.name() {
            let what = if m.is_field() { "field" } else { "property" };
            ctx.report("StaticMemberInGenericType", name, format!("Each generic instantiation gets its own static {what}"));
        }
    }
}

fn sets_required<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let required = m.container.members().all.iter().any(|m| m.flags.has(Flags::REQUIRED));
    if required {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            if attribute_simple(name) != "SetsRequiredMembers" {
                continue;
            }
            let end = name.end() - name.text().len() as u32 + (name.text().rsplit('.').next().unwrap_or("").len() as u32);
            ctx.report_fix(
                "RedundantSetsRequiredMembersAttribute",
                name.start()..end,
                "The type has no required members",
                Safety::Safe,
                vec![without_attribute(a)],
            );
        }
    }
}

fn redundant_bang<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "!" {
        return;
    }
    if !ctx.model.nullable_at(node).annotations {
        return;
    }
    if node.parent().is_some_and(|p| p.is(Kind::Argument) && p.modifiers().any(|m| matches!(m.text(), "out" | "ref"))) {
        return;
    }
    let Some(operand) = node.expr() else { return };
    if node.parent().is_some_and(|p| p.is(Kind::ArrowExpressionClause) && p.parent_kind() == Kind::AccessorDeclaration) {
        return;
    }
    let direct = operand.unparen();
    if (direct.is(Kind::Identifier) || direct.is(Kind::MemberAccessExpression))
        && ctx.model.sym(direct).member().is_some_and(|m| m.is_field() || m.is_property())
    {
        return;
    }
    if is_non_null(ctx, operand) {
        if let Some(op) = node.operator() {
            ctx.report_fix(
                "RedundantSuppressNullableWarningExpression",
                op,
                "The expression is not nullable",
                Safety::Safe,
                vec![cslint_rules_base::edits::without_operator(op)],
            );
        }
    }
}

/// Whether an expression is known not to be null, following `var` initializers.
fn is_non_null<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let ty = ctx.model.ty(expr);
    let constrained = matches!(ty.kind, TyKind::Param(p) if {
        let c = p.constraints();
        c.class && !c.class_nullable || c.value || c.not_null || c.unmanaged || c.ref_struct || c.types.iter().any(|t| t.ann != Ann::Nullable)
    });
    if ty.is_known()
        && !ty.has_error()
        && ty.nullable_underlying().is_none()
        && (ty.is_value_type() || ty.ann == Ann::NotNull && (!ty.is_type_param() || constrained))
    {
        return true;
    }
    if expr.is(Kind::Identifier) {
        if let Some(local) = ctx.model.local(expr).filter(|l| l.kind == LocalKind::Local) {
            let Some(value) = local.decl.child(Field::Value) else { return false };
            // `var` drops the annotation, so look at what it was given; later writes could make it null.
            let reassigned = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && access_of(n) != Use::Read);
            return !reassigned && is_non_null(ctx, value);
        }
    }
    false
}

fn field_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.parent().filter(|p| p.is(Kind::VariableDeclaration)).and_then(Node::parent).filter(|f| f.is(Kind::FieldDeclaration))
}

fn thread_static<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    let attributes: Vec<Node<'a>> = field
        .find_all(Kind::AttributeList)
        .filter(|l| l.find_all(Kind::Attribute).any(|a| a.name().is_some_and(|n| attribute_simple(n) == "ThreadStatic")))
        .collect();
    if attributes.is_empty() {
        return;
    }
    if field.has_modifier("static") {
        if let Some(value) = node.child(Field::Value) {
            ctx.report("ThreadStaticFieldHasInitializer", value, "The initializer runs only for the first thread");
        }
    } else {
        for list in attributes {
            let attribute = list.find_all(Kind::Attribute).find(|a| a.name().is_some_and(|n| attribute_simple(n) == "ThreadStatic"));
            let edits = attribute.map(without_attribute).into_iter().collect();
            ctx.report_fix("ThreadStaticAtInstanceField", list, "`[ThreadStatic]` only works on static fields", Safety::Safe, edits);
        }
    }
}

fn static_below<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if !m.is_field() || !m.is_static() {
        return;
    }
    let Some(value) = node.child(Field::Value) else { return };
    for n in value.walk().filter(|n| n.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])) {
        let Sym::Member(target) = ctx.model.sym(n) else { continue };
        if target.is_static()
            && !target.is_const()
            && target.kind != MemberKind::Method
            && target.container == m.container
            && target.decl.is_some_and(|d| d.start() > node.start())
        {
            let at = if n.is(Kind::MemberAccessExpression) { n.name().unwrap_or(n) } else { n };
            ctx.report("StaticMemberInitializerReferesToMemberBelow", at, "The referenced static member is not initialized yet");
        }
    }
}

fn is_null_check<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>, local: LocalRef<'a>) -> bool {
    let c = condition.unparen();
    let mentions = |n: Node<'a>| n.walk().filter_map(|x| ctx.model.local(x)).any(|l| l == local);
    match c.kind() {
        Kind::BinaryExpression if matches!(c.op(), "==" | "!=") => [c.left(), c.right()].iter().flatten().any(|s| s.is(Kind::NullLiteral)) && mentions(c),
        Kind::IsPatternExpression => mentions(c) && c.child(Field::Pattern).is_some_and(|p| matches!(p.text().trim(), "null" | "not null")),
        Kind::InvocationExpression => {
            let name = c.expr().and_then(Node::name).map(Node::text).unwrap_or("");
            matches!(name, "IsNullOrEmpty" | "IsNullOrWhiteSpace" | "ThrowIfNull" | "ThrowIfNullOrEmpty" | "ThrowIfNullOrWhiteSpace") && mentions(c)
        }
        _ => false,
    }
}

fn throws_argument<'a>(ctx: &Ctx<'a, '_>, branch: Node<'a>) -> bool {
    branch.walk().any(|x| {
        x.is(Kind::ObjectCreationExpression)
            && ctx
                .model
                .ty(x)
                .def()
                .is_some_and(|d| d.namespace == "System" && matches!(d.name, "ArgumentException" | "ArgumentNullException" | "ArgumentOutOfRangeException"))
    })
}

fn precondition_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(local) = ctx.model.declared(node).filter(|l| l.kind == LocalKind::Parameter) else { return };
    let Some(owner) = node.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::LocalFunctionStatement)) else { return };
    let uses: Vec<Node<'a>> =
        ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && owner.contains(*n) && *n != node).map(|(n, _)| n).collect();
    if uses.is_empty() {
        return;
    }
    let guarded = |use_node: Node<'a>| -> bool {
        // `nameof(param)` inside the thrown argument exception belongs to the guard.
        let in_nameof = use_node
            .ancestors()
            .take_while(|a| !a.is(Kind::IfStatement))
            .any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"));
        let mut at = Some(use_node);
        while let Some(n) = at {
            if n.is(Kind::IfStatement) {
                let condition = n.condition();
                let ok = condition.is_some_and(|c| is_null_check(ctx, c, local)) && n.child(Field::Consequence).is_some_and(|b| throws_argument(ctx, b));
                if !ok {
                    return false;
                }
                if in_nameof {
                    return true;
                }
                return n.child(Field::Consequence).is_some_and(|b| !b.contains(use_node)) && condition.is_some_and(|c| c.contains(use_node));
            }
            at = n.parent();
        }
        false
    };
    if !uses.iter().all(|u| guarded(*u)) {
        return;
    }
    let Some(name) = node.name() else { return };
    let local_id = match ctx.model.enclosing_member(node) {
        Some(m) => suffix(m.access.min(m.container.effective_access())),
        None => "Local",
    };
    ctx.report(&format!("ParameterOnlyUsedForPreconditionCheck.{local_id}"), name, format!("`{}` is only checked, never used", local.name));
}

fn argument_null_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.ty(node).is_named("System", "ArgumentNullException", 0) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [only] = args[..] else { return };
    let (at, name) = if only.is(Kind::StringLiteral) {
        let text = only.text();
        let inner = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or("");
        if inner.is_empty() || inner.contains(['\\', '"']) {
            return;
        }
        (only.start() + 1..only.end() - 1, inner)
    } else if only.is(Kind::InvocationExpression) && only.text().starts_with("nameof(") {
        let Some(inner) = only.walk().rev().find(|n| n.is(Kind::Identifier)) else { return };
        (inner.range(), inner.text())
    } else {
        return;
    };
    let Some(guard) = node.ancestors().find(|a| a.is(Kind::IfStatement)) else { return };
    let checked: Vec<&'a str> = guard
        .condition()
        .into_iter()
        .flat_map(|c| c.walk())
        .filter_map(|n| ctx.model.local(n).filter(|l| l.kind == LocalKind::Parameter).map(|l| l.name))
        .collect();
    let bare_eq = |a: &str, b: &str| a.strip_prefix('@').unwrap_or(a) == b.strip_prefix('@').unwrap_or(b);
    if checked.is_empty() || checked.iter().any(|c| bare_eq(c, name)) {
        return;
    }
    let edits = if checked.len() == 1 {
        let replacement = if Kind::keyword(checked[0]).is_some() { format!("@{}", checked[0]) } else { checked[0].to_string() };
        vec![Edit { range: at.clone(), text: replacement }]
    } else {
        vec![]
    };
    let message = format!("`{name}` is not the parameter checked here");
    ctx.report_fix("SuspiciousParameterNameInArgumentNullException", at, message, Safety::Suggestion, edits);
}

/// Every reference to a local function, outside its own body.
fn local_function_uses<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> Vec<Node<'a>> {
    ctx.model
        .nodes()
        .filter(|(n, i)| i.sym == Sym::Member(m) && n.is_any(&[Kind::Identifier, Kind::GenericName]) && !node.contains(*n))
        .map(|(n, _)| n)
        .collect()
}

fn nullable_attribute<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(d) = node.name().and_then(|n| ctx.model.ty(n).def()) else { return };
    if d.namespace != "JetBrains.Annotations" || node.args().next().is_some() {
        return;
    }
    if node.name().is_none_or(|n| n.text().contains('.')) {
        return;
    }
    let name = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    let target = match name {
        "NotNull" | "ItemNotNull" => "NotNull",
        _ => return,
    };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let return_target = owner.is_any(&[Kind::MethodDeclaration, Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration, Kind::DestructorDeclaration]);
    let replacement =
        if return_target { format!("return: System.Diagnostics.CodeAnalysis.{target}") } else { format!("System.Diagnostics.CodeAnalysis.{target}") };
    ctx.report_fix(
        "UseNullableAttributesSupportedByCompiler",
        node,
        format!("Use the compiler's `{target}` attribute"),
        Safety::Suggestion,
        vec![replace(node, replacement)],
    );
}

fn dependency_property_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.is_named("System.Windows", "DependencyProperty") && m.name == "Register") else { return };
    let _ = m;
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    if !arg.kind().is_string_literal() {
        return;
    }
    let Some(text) = ctx.model.constant(arg).and_then(cslint_lint::semantic::symbol::Const::as_str) else { return };
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    if !t.members().named(text).iter().any(|m| m.is_property() || m.is_field()) {
        return;
    }
    ctx.report_fix(
        "UseNameofForDependencyProperty",
        arg,
        format!("Use `nameof({text})` so renames update the registration"),
        Safety::Safe,
        vec![replace(arg, format!("nameof({text})"))],
    );
}

fn unused_local_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    for param in node.params() {
        let Some(name) = param.name() else { continue };
        if name.text() == "_" || name.text().starts_with('_') {
            continue;
        }
        let Some(local) = ctx.model.declared(param) else { continue };
        let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && !param.contains(n));
        if !used {
            ctx.report("UnusedLocalFunctionParameter", name, format!("Local function parameter `{}` is never used", name.text()));
        }
    }
}

fn unused_local_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if local_function_uses(ctx, node, m).is_empty() {
        if let Some(name) = node.name() {
            ctx.report("UnusedLocalFunction", name, format!("Local function `{}` is never used", m.name));
            let edits = without_declaration(ctx, node);
            ctx.report_fix("UnusedLocalFunction.Compiler", name, format!("Local function `{}` is never used", m.name), Safety::Safe, edits);
        }
    }
}

/// Changes a local function whose result nobody reads to `void`.
fn void_local_function<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, ty: Node<'a>, uses: &[Node<'a>]) -> Vec<Edit> {
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return vec![] };
    let returns: Vec<Node<'a>> = body.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).collect();
    let mut edits = vec![replace(ty, "void")];
    // Fixes that discard the old value at call sites would then assign `void`.
    for u in uses {
        let call = u.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(*u));
        if let Some(first) = call.and_then(Node::parent).filter(|p| p.is(Kind::ExpressionStatement)).map(Node::first_leaf) {
            edits.push(replace(first, first.text()));
        }
    }
    for r in returns {
        if let Some(value) = r.expr() {
            // Without its block, a `return` that goes away would leave its condition without a body.
            let Some(edit) = cslint_rules_base::edits::discard(ctx, r, value).filter(|e| !e.text.is_empty() || r.parent_kind() == Kind::Block) else {
                return vec![];
            };
            edits.push(edit);
        }
    }
    edits
}

fn local_return_unused<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.ty.is_void() || m.ty.is_type_param() {
        return;
    }
    let uses = local_function_uses(ctx, node, m);
    if uses.is_empty() {
        return;
    }
    let discarded = |n: Node<'a>| {
        let parent = n.parent()?;
        let call = if parent.is(Kind::InvocationExpression) && parent.expr() == Some(n) { parent } else { return None };
        let out = call.parent()?;
        (out.is(Kind::ExpressionStatement)).then_some(())
    };
    if uses.iter().all(|u| discarded(*u).is_some()) {
        if let Some(ty) = node.ty() {
            let edits = void_local_function(ctx, node, ty, &uses);
            let message = format!("No caller uses the result of `{}`", m.name);
            ctx.report_fix("UnusedLocalFunctionReturnValue", ty, message, Safety::Safe, edits);
        }
    }
}

fn with_expression<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(init) = node.child(Field::Initializer).filter(|i| i.named().next().is_none() && !i.has_comments()) else { return };
    let Some(expr) = node.expr() else { return };
    if !ctx.model.ty(expr).is_value_type() {
        return;
    }
    let between = &node.file().text[expr.end() as usize..init.start() as usize];
    let Some(offset) = between.find("with") else { return };
    ctx.report_fix(
        "RedundantWithExpression",
        expr.end() + offset as u32..init.end(),
        "A copy with no changes is the value itself",
        Safety::Safe,
        vec![delete(expr.end()..init.end())],
    );
}

fn file_based_entry<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let file = ctx.file;
    let directive = |prefix: &str| {
        file.directives
            .iter()
            .any(|d| d.kind == DirectiveKind::Other && file.text[d.start as usize..d.end as usize].trim_start_matches('\u{feff}').starts_with(prefix))
    };
    for d in &file.directives {
        let start = d.start as usize;
        let end = d.end as usize;
        let raw = file.text[start..end].split("//").next().unwrap_or("").trim_end();
        let body = raw.strip_prefix("#:").unwrap_or("").trim_end();
        let (kind, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
        let Some(rest_at) = raw.find(rest) else { continue };
        let rest_start = start + rest_at;
        let (value_start, value_end, spaced) = match kind {
            "property" => {
                let Some(eq) = rest.find('=') else { continue };
                let after = &rest[eq + 1..];
                let lead = after.len() - after.trim_start().len();
                let value = after.trim();
                (rest_start + eq + 1 + lead, rest_start + eq + 1 + lead + value.len(), after.contains(char::is_whitespace))
            }
            "package" => {
                let Some(at) = rest.find('@') else { continue };
                let after = &rest[at + 1..];
                let lead = after.len() - after.trim_start().len();
                let value = after.trim();
                (rest_start + at + 1 + lead, rest_start + at + 1 + lead + value.len(), after.contains(char::is_whitespace))
            }
            "sdk" | "project" | "ref" | "include" | "exclude" => {
                let lead = rest.len() - rest.trim_start().len();
                let value = rest.trim();
                (rest_start + lead, rest_start + lead + value.len(), value.contains(char::is_whitespace))
            }
            _ => continue,
        };
        let value = &file.text[value_start..value_end];
        if spaced && !(value.starts_with('"') && value.ends_with('"')) {
            ctx.report_directive_fix(
                "CA2267",
                value_start as u32..value_end as u32,
                "Quote whitespace in a file-based program directive value",
                vec![Edit { range: value_start as u32..value_end as u32, text: format!("\"{value}\"") }],
            );
        }
    }
    if !directive("#:") || directive("#!") || !node.has(Kind::GlobalStatement) {
        return;
    }
    ctx.report_fix(
        "CA2266",
        node.first_leaf(),
        "Start the file-based entry point with a shebang",
        Safety::Suggestion,
        vec![insert(0, "#!/usr/bin/env dotnet\n")],
    );
}

fn shebang_directive<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    for d in &ctx.file.directives {
        let text = &ctx.file.text[d.start as usize..d.end as usize];
        if text.starts_with("#!") && !ctx.file.text[..d.start as usize].trim_matches('\u{feff}').trim().is_empty() {
            ctx.report("ShebangDirectiveBadPlacement", d.start..d.end, "The shebang directive must be on the first line");
        }
    }
}

fn nullable_directive<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let file = ctx.file;
    let project = ctx.project;
    for d in file.directives.iter().filter(|d| d.kind == DirectiveKind::Nullable && d.active) {
        let before =
            if d.start == 0 { if file.generated { Nullable::default() } else { project.info.nullable } } else { project.nullable_at(file, d.start - 1) };
        let after = project.nullable_at(file, d.end);
        if before == after {
            for id in ["RedundantNullableDirective", "IDE0240", "UnusedNullableDirective"] {
                ctx.report_directive_fix(id, d.start..d.end, "The nullable context is already this", vec![Edit { range: d.start..d.end, text: String::new() }]);
            }
        }
    }
}

fn find_word(haystack: &str, word: &str) -> Option<usize> {
    haystack.match_indices(word).find_map(|(i, _)| {
        let before = haystack[..i].chars().next_back();
        let after = haystack[i + word.len()..].chars().next();
        let ident = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        (!ident(before) && !ident(after)).then_some(i)
    })
}

fn record_class_keyword<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let text = &ctx.file.text[node.start() as usize..name.start() as usize];
    let Some(record) = find_word(text, "record") else { return };
    let tail = &text[record + "record".len()..];
    if let Some(i) = find_word(tail, "class") {
        let start = node.start() + (record + "record".len() + i) as u32;
        let mut end = start + 5;
        if ctx.file.text.as_bytes().get(end as usize) == Some(&b' ') {
            end += 1;
        }
        ctx.report_fix(
            "RedundantRecordClassKeyword",
            start..start + 5,
            "`class` is the default for `record`",
            Safety::Safe,
            vec![Edit { range: start..end, text: String::new() }],
        );
    }
}

fn attr_simple<'a>(name: Node<'a>) -> &'a str {
    attribute_simple(name)
}

fn parameterless_get_expression_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr() else { return };
    let name = if callee.is(Kind::MemberAccessExpression) {
        callee.name()
    } else if callee.is(Kind::Identifier) {
        Some(callee)
    } else {
        None
    };
    let Some(name) = name.filter(|n| n.text() == "GetExpressionType") else { return };
    if node.args().next().is_some() {
        return;
    }
    let scope = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration());
    let contexts: Vec<&str> = ctx
        .model
        .locals()
        .filter(|l| l.ty.def().is_some_and(|d| d.name == "IResolveContext"))
        .filter(|l| scope.is_none_or(|s| l.function() == Some(s) || l.function().is_some_and(|f| s.contains(f))))
        .map(|l| l.name)
        .collect();
    if contexts.is_empty() {
        return;
    }
    let edits = if contexts.len() == 1 && node.last_leaf().text() == ")" { vec![insert(node.last_leaf().start(), contexts[0].to_string())] } else { vec![] };
    ctx.report_fix(
        "PossiblyUnintendedUsageParameterlessGetExpressionType",
        name,
        "Pass the available IResolveContext to GetExpressionType",
        Safety::Suggestion,
        edits,
    );
}

fn pure_void_method<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.member_at(node).is_some_and(|m| m.ty.is_void()) {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            if let Some(name) = a.name().filter(|n| attr_simple(*n) == "Pure") {
                ctx.report("PureAttributeOnVoidMethod", name, "A `void` method has no return value to be pure about");
            }
        }
    }
}

fn math_abs_call<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    ctx.model.call(node).is_some_and(|m| m.name == "Abs" && m.container.namespace == "System" && m.container.name == "Math")
}

fn non_negative<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    if expr.is(Kind::InvocationExpression) && math_abs_call(ctx, expr) {
        return true;
    }
    if expr.is(Kind::CastExpression) {
        if let Some(inner) = expr.expr() {
            let ty = ctx.model.ty(inner);
            if ty.is_known() && matches!(ty.special(), Special::Char | Special::Byte | Special::UInt16 | Special::UInt32 | Special::UInt64 | Special::UIntPtr) {
                return true;
            }
        }
    }
    false
}

fn math_abs_redundant<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !math_abs_call(ctx, node) {
        return;
    }
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    if non_negative(ctx, arg) {
        ctx.report("MathAbsMethodIsRedundant", arg, "The argument is already non-negative");
    }
}

fn hierarchy_has_destructor<'a>(def: &'a cslint_lint::semantic::symbol::TypeSymbol<'a>) -> bool {
    let mut t = Some(def);
    while let Some(d) = t {
        if d.members().all.iter().any(|m| m.kind == MemberKind::Destructor) {
            return true;
        }
        t = d.base().and_then(|b| b.def());
    }
    false
}

fn gc_suppress_finalize<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !(m.name == "SuppressFinalize" && m.container.namespace == "System" && m.container.name == "GC") {
        return;
    }
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    if let Some(def) = ctx.model.ty(arg).def() {
        if !hierarchy_has_destructor(def) {
            ctx.report("GCSuppressFinalizeForTypeWithoutDestructor", arg, "This type has no finalizer to suppress");
        }
    }
}

fn type_has_service_contract<'a>(container: &'a cslint_lint::semantic::symbol::TypeSymbol<'a>) -> bool {
    let mut t = Some(container);
    while let Some(d) = t {
        if d.attribute("ServiceContractAttribute").is_some() || d.attribute("ServiceContract").is_some() {
            return true;
        }
        t = d.container;
    }
    false
}

fn operation_contract<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let mut is_operation = false;
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            if attr_simple(name) != "OperationContract" {
                continue;
            }
            is_operation = true;
            let compact: String = a.text().chars().filter(|c| !c.is_whitespace()).collect();
            if compact.contains("IsOneWay=true") && !m.ty.is_void() {
                if let Some(ty) = node.ty() {
                    let edits = a
                        .walk()
                        .filter(|n| n.is(Kind::AttributeArgument))
                        .find(|arg| arg.text().chars().filter(|c| !c.is_whitespace()).collect::<String>().contains("IsOneWay=true"))
                        .map(|arg| vec![without_element(arg)])
                        .unwrap_or_default();
                    ctx.report_fix("OneWayOperationContractWithReturnType", ty, "A one-way operation cannot return a value", Safety::Suggestion, edits);
                }
            }
        }
    }
    if is_operation && !type_has_service_contract(m.container) {
        if let Some(name) = node.name() {
            let owner = m.container.decls.get().and_then(|d| d.first()).copied().filter(|o| std::ptr::eq(o.file(), ctx.file));
            let edits = owner.map(|o| cslint_rules_base::edits::with_attribute(ctx, o, "System.ServiceModel", "ServiceContract")).unwrap_or_default();
            ctx.report_fix("OperationContractWithoutServiceContract", name, "The containing type has no `[ServiceContract]`", Safety::Suggestion, edits);
        }
    }
}

fn method_sig<'a>(node: Node<'a>) -> Option<String> {
    let name = node.name()?.text();
    let mut sig = String::from(name);
    sig.push('`');
    let tpc = node.child(Field::TypeParameters).map_or(0, |l| l.find_all(Kind::TypeParameter).count());
    sig.push_str(&tpc.to_string());
    sig.push('(');
    for p in node.params() {
        for m in p.modifiers() {
            let t = m.text();
            if matches!(t, "ref" | "out" | "in" | "params" | "this") {
                sig.push_str(t);
                sig.push(' ');
            }
        }
        let ty = p.ty()?.text();
        sig.extend(ty.chars().filter(|c| !c.is_whitespace()));
        sig.push(',');
    }
    sig.push(')');
    Some(sig)
}

fn direct_members<'a>(ctype: Node<'a>) -> impl Iterator<Item = Node<'a>> {
    ctype.walk().filter(move |n| {
        (n.kind().is_member_declaration() || n.kind().is_type_declaration()) && n.ancestors().find(|a| a.kind().is_type_declaration()) == Some(ctype)
    })
}
fn type_members<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Node<'a>> {
    let Some(t) = ctx.model.type_at(node).or_else(|| ctx.model.enclosing_type(node)) else { return Vec::new() };
    let Some(decls) = t.decls.get() else { return Vec::new() };
    decls.iter().flat_map(|d| direct_members(*d)).collect()
}

fn partial_method<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has_modifier("partial") {
        return;
    }
    // Only a private `void` method without attributes may lack an implementation.
    let classic = || {
        ctx.model.member_at(node).is_some_and(|m| m.ty.is_void())
            && node.find_all(Kind::AttributeList).next().is_none()
            && !node.modifiers().any(|m| matches!(m.text(), "public" | "private" | "protected" | "internal" | "extern"))
    };
    if node.body().is_none() && !classic() {
        return;
    }
    let Some(sig) = method_sig(node) else { return };
    let others: Vec<Node<'a>> = type_members(ctx, node)
        .into_iter()
        .filter(|n| n.is(Kind::MethodDeclaration) && *n != node && n.has_modifier("partial") && method_sig(*n).as_deref() == Some(sig.as_str()))
        .collect();
    if node.body().is_none() {
        let implemented = others.iter().any(|n| n.body().is_some());
        if !implemented {
            if let Some(partial) = node.modifiers().find(|m| m.text() == "partial") {
                let m = ctx.model.member_at(node);
                let used = m.is_some_and(|m| ctx.model.nodes().any(|(n, i)| i.sym.member() == Some(m) && !node.contains(n)));
                let edits = if used { vec![] } else { vec![delete(whole_lines(node))] };
                ctx.report_fix("PartialMethodWithSinglePart", partial, "The partial method has no implementing declaration", Safety::Suggestion, edits);
            }
        }
        return;
    }
    let Some(decl) = others.iter().find(|n| n.body().is_none()) else { return };
    for (mine, theirs) in node.params().zip(decl.params()) {
        let (Some(a), Some(b)) = (mine.name(), theirs.name()) else { continue };
        if a.text() != b.text() {
            let edits = ctx.model.declared(mine).map_or(vec![], |l| cslint_rules_base::edits::renamed(ctx, node, a, l, b.text()));
            let message = "The parameter name differs from the defining declaration";
            ctx.report_fix("PartialMethodParameterNameMismatch", a, message, Safety::Safe, edits);
            break;
        }
    }
}

fn partial_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(partial) = node.modifiers().find(|m| m.text() == "partial") else { return };
    if node.child(Field::Body).is_none() {
        return;
    }
    let Some(t) = ctx.model.type_at(node) else { return };
    if type_members(ctx, node).into_iter().any(|n| n.kind().is_member_declaration() && n.has_modifier("partial")) {
        return;
    }
    if t.decls.get().is_some_and(|d| d.len() == 1) && !cslint_rules_style::unity::is_generated_from(ctx, t) {
        // Generators look for attributes and may add the other part.
        let generated = node.descendants().any(|n| n.is(Kind::Attribute)) || t.name == "Program";
        let edits = if generated { vec![] } else { vec![without_word(partial)] };
        ctx.report_fix("PartialTypeWithSinglePart", partial, "The partial type has only one part", Safety::Suggestion, edits);
    }
}

fn string_to_char_array<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.ty().is_none_or(|t| t.is(Kind::ImplicitType)) {
        return;
    }
    let Some(expr) = node.child(Field::Expression) else { return };
    if !expr.is(Kind::InvocationExpression) {
        return;
    }
    let Some(m) = ctx.model.call(expr) else { return };
    if m.name != "ToCharArray" || m.container.namespace != "System" || m.container.name != "String" || expr.args().next().is_some() {
        return;
    }
    let Some(member) = expr.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    if let Some(name) = member.name() {
        ctx.report_fix(
            "RedundantStringToCharArrayCall",
            name,
            "A string is already enumerable over its characters",
            Safety::Safe,
            member.expr().map(|r| delete(r.end()..expr.end())).into_iter().collect(),
        );
    }
}

fn spinlock_readonly<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    if !field.has_modifier("readonly") {
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if !(m.ty.def().is_some_and(|d| d.namespace == "System.Threading" && d.name == "SpinLock")) {
        return;
    }
    if let Some(ty) = node.parent().and_then(|v| v.ty()) {
        ctx.report("SpinLockInReadonlyField", ty, "Locking a `readonly` `SpinLock` field operates on a copy");
    }
}

fn unassigned_get_only<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.flags.any(Flags::ABSTRACT | Flags::EXTERN | Flags::PARTIAL) || m.container.is_interface() || m.getter.is_none() || m.setter.is_some() {
        return;
    }
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    let Some(getter) = accessors.iter().find(|a| a.name().is_some_and(|n| n.is(Kind::KwGet))) else { return };
    if getter.body().is_some() {
        return;
    }
    if accessors.iter().any(|a| a.name().is_some_and(|n| n.is_any(&[Kind::KwSet, Kind::KwInit]))) {
        return;
    }
    if node.child(Field::Value).is_some() {
        return;
    }
    let written = ctx.usage.member(m).writes > 0
        || ctx
            .model
            .nodes()
            .any(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && access_of(cslint_lint::usage::access_expression(n)) != Use::Read);
    if !written {
        if let Some(name) = node.name() {
            let edits = if cslint_rules_base::edits::can_initialize(m) { vec![insert(node.end(), " = default!;")] } else { vec![] };
            ctx.report_fix("UnassignedGetOnlyAutoProperty", name, "The get-only auto-property is never assigned", Safety::Suggestion, edits);
        }
    }
}

fn positional_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(record) = node.ancestors().find(|a| a.is(Kind::RecordDeclaration)) else { return };
    let Some(name) = node.name() else { return };
    let pname = name.text();
    let Some(param) = record.params().find(|p| p.name().is_some_and(|n| n.text() == pname)) else { return };
    let (Some(prop_ty), Some(param_ty)) = (node.ty(), param.ty()) else { return };
    if !ctx.model.ty(prop_ty).same(ctx.model.ty(param_ty)) {
        return;
    }
    let Some(value) = node.child(Field::Value) else { return };
    if !value.is(Kind::Identifier) || value.text() != pname {
        return;
    }
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    if accessors.len() != 2
        || !accessors.iter().all(|a| a.body().is_none())
        || !accessors.iter().any(|a| a.name().is_some_and(|n| n.is(Kind::KwGet)))
        || !accessors.iter().any(|a| a.name().is_some_and(|n| n.is(Kind::KwInit)))
    {
        return;
    }
    let plain = !node.has(Kind::AttributeList) && node.has_modifier("public") && node.modifiers().count() == 1;
    let edits = if plain { vec![delete(whole_lines(node))] } else { vec![] };
    ctx.report_fix("RedundantExplicitPositionalPropertyDeclaration", node.range(), "The record already declares this positional property", Safety::Safe, edits);
}

fn duplicate_keys<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut seen: Vec<String> = Vec::new();
    for elem in node.named() {
        let key = if elem.is(Kind::AssignmentExpression) {
            let Some(left) = elem.left().filter(|l| l.is(Kind::ElementBindingExpression)) else { continue };
            left.walk().find(|n| ctx.model.constant(*n).is_some())
        } else if elem.is(Kind::InitializerExpression) {
            elem.named().next().filter(|n| ctx.model.constant(*n).is_some())
        } else {
            None
        };
        let Some(key) = key else { continue };
        let Some(c) = ctx.model.constant(key) else { continue };
        let sig = format!("{c:?}");
        if seen.contains(&sig) {
            ctx.report("DuplicateKeyCollectionInitialization", key, "This key was already initialized");
        } else {
            seen.push(sig);
        }
    }
}

fn default_struct_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.kind != MemberKind::Method
        || !matches!(m.name, "Equals" | "GetHashCode")
        || m.container.namespace != "System"
        || !matches!(m.container.name, "Object" | "ValueType")
    {
        return;
    }
    let Some(member) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = member.expr() else { return };
    let Some(def) = ctx.model.ty(receiver).def() else { return };
    if def.kind != TypeKind::Struct {
        return;
    }
    if let Some(name) = member.name() {
        let message = format!("`{}` uses default struct equality", def.name);
        let edits = (|| {
            let recv_ty = ctx.model.ty(receiver);
            let ty_text = cslint_rules_base::edits::spell_type(ctx, node, recv_ty);
            if m.name == "GetHashCode" && node.args().next().is_none() {
                return Some(vec![replace(
                    node,
                    format!("global::System.Collections.Generic.EqualityComparer<{ty_text}>.Default.GetHashCode({})", receiver.text()),
                )]);
            }
            if m.name == "Equals" {
                let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
                if let [arg] = args[..] {
                    if ctx.model.ty(arg).same(recv_ty) {
                        return Some(vec![replace(
                            node,
                            format!("global::System.Collections.Generic.EqualityComparer<{ty_text}>.Default.Equals({}, {})", receiver.text(), arg.text()),
                        )]);
                    }
                }
            }
            None
        })()
        .unwrap_or_default();
        ctx.report_fix("UsageOfDefaultStructEquality", name, message, Safety::Safe, edits);
    }
}

fn reference_equals_value<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "ReferenceEquals" || m.container.namespace != "System" || m.container.name != "Object" {
        return;
    }
    for arg in node.args().filter_map(Node::expr) {
        let ty = ctx.model.ty(arg);
        if ty.is_known() && ty.is_value_type() && ty.nullable_underlying().is_none() && !ty.is_type_param() {
            let idle = node.args().filter_map(Node::expr).all(cslint_rules_base::edits::steady);
            let edits = if idle { vec![replace(node, "false")] } else { vec![] };
            ctx.report_fix("ReferenceEqualsWithValueType", arg, "Each argument is boxed separately; `ReferenceEquals` is always false", Safety::Safe, edits);
        }
    }
}

fn using_captures<'a>(local: LocalRef<'a>, ret: Node<'a>) -> bool {
    for a in local.decl.ancestors() {
        if a.is(Kind::LocalDeclarationStatement) && a.has(Kind::KwUsing) {
            return true;
        }
        if a.is(Kind::UsingStatement) {
            return a.child(Field::Body).is_some_and(|b| b.contains(ret) && !b.contains(local.decl));
        }
        if a.is(Kind::MethodDeclaration) || a.is(Kind::LocalFunctionStatement) || a.kind().is_lambda() {
            break;
        }
    }
    false
}

fn return_of_using<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr().map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(expr) else { return };
    if !matches!(local.kind, LocalKind::Local | LocalKind::Using) || !using_captures(local, node) {
        return;
    }
    let statement = local.decl.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement));
    let edits = statement.and_then(|s| s.find(Kind::KwUsing)).map(|kw| vec![without_word(kw)]).unwrap_or_default();
    ctx.report_fix("ReturnOfUsingVariable", expr, format!("`{}` is disposed before the caller receives it", local.name), Safety::Suggestion, edits);
}

fn event_never_invoked<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)).and_then(Node::parent).filter(|f| f.is(Kind::EventFieldDeclaration)) else {
        return;
    };
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Event {
        return;
    }
    let invoked = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && !field.contains(n) && access_of(n) == Use::Read);
    if !invoked {
        if let Some(name) = node.name() {
            let u = ctx.usage.member(m);
            let unused = u.reads == 0 && u.writes == 0;
            let edits = if unused
                && !m.is_override()
                && ctx.project.implemented(m).is_empty()
                && m.attributes().is_empty()
                && field.walk().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1
                && std::ptr::eq(field.file(), ctx.file)
            {
                vec![delete(field.range())]
            } else {
                vec![]
            };
            ctx.report_fix("EventNeverInvoked", name, "The event is never invoked", Safety::Suggestion, edits);
        }
    }
}

fn event_unsubscription<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "-=" {
        return;
    }
    let Some(left) = node.left().map(Node::unparen) else { return };
    let Some(Sym::Member(m)) = Some(ctx.model.sym(left)) else { return };
    if !m.is_event() {
        return;
    }
    let Some(right) = node.right() else { return };
    if right.kind().is_lambda() || right.is(Kind::AnonymousMethodExpression) {
        ctx.report("EventUnsubscriptionViaAnonymousDelegate", node.range(), "Removing a new anonymous delegate removes nothing");
    }
}

fn static_via_derived<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(qualifier) = node.expr() else { return };
    let Sym::Type(derived) = ctx.model.sym(qualifier) else { return };
    let sym = ctx.model.sym(node);
    let sym = if matches!(sym, Sym::None) { node.name().map_or(sym, |n| ctx.model.sym(n)) } else { sym };
    let Sym::Member(m) = sym else { return };
    if !(m.is_static() || m.is_const()) || derived == m.container {
        return;
    }
    if !ctx.project.base_chain(derived.self_ty()).skip(1).any(|b| b.def() == Some(m.container)) {
        return;
    }
    if ctx.model.enclosing_type(node).is_some_and(|e| e == m.container || ctx.project.base_chain(e.self_ty()).skip(1).any(|b| b.def() == Some(m.container))) {
        return;
    }
    let plain = m.container.arity == 0 && m.container.container.is_none();
    let edits = if plain { vec![replace(qualifier, type_name(ctx, node, m.container.namespace, m.container.name))] } else { vec![] };
    ctx.report_fix("AccessToStaticMemberViaDerivedType", qualifier.range(), format!("`{}` is declared on `{}`", m.name, m.container.name), Safety::Safe, edits);
}

fn conditional_access_nonnull<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(qualifier) = node.expr() else { return };
    if constant_qualifier(qualifier) {
        return;
    }
    let ty = ctx.model.ty(qualifier);
    if ty.is_reference_type() && !ty.is_type_param() && ty.ann == Ann::NotNull {
        if let Some(op) = node.operator() {
            // `x?.Length` is an `int?`, `x.Length` is not.
            let lifted = ctx.model.ty(node).nullable_underlying().is_some() && node.parent_kind() != Kind::ExpressionStatement;
            let question = Some(op.start()).filter(|at| !lifted && ctx.file.text[*at as usize..].starts_with('?'));
            let edits = question.map(|at| delete(at..at + 1)).into_iter().collect();
            let message = "The qualifier is non-nullable; the null check is redundant";
            ctx.report_fix("ConditionalAccessQualifierIsNonNullableAccordingToAPIContract", op, message, Safety::Suggestion, edits);
        }
    }
}

fn local_hides_method<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let Some(container) = ctx.model.enclosing_type(node) else { return };
    let hides = container.members().all.iter().any(|x| x.kind == MemberKind::Method && x.name == m.name && x.decl != Some(node));
    if hides {
        if let Some(name) = node.name() {
            let wanted = cslint_rules_base::edits::fresh_variant(name, name.text());
            let edits = cslint_rules_base::naming::renamed(ctx, name, Sym::Member(m), &wanted);
            ctx.report_fix("LocalFunctionHidesMethod", name, format!("Local function `{}` hides a method of the same name", m.name), Safety::Safe, edits);
        }
    }
}

fn volatile_field<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let expr = expr.unparen();
    let sym = ctx.model.sym(expr);
    let sym = if matches!(sym, Sym::None) { expr.name().map_or(sym, |n| ctx.model.sym(n)) } else { sym };
    match sym {
        Sym::Member(m) => m.is_field() && m.flags.has(Flags::VOLATILE),
        _ => false,
    }
}

fn non_atomic_compound<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::AssignmentExpression) {
        let compound = matches!(node.op(), "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" | ">>>=");
        if !compound {
            return;
        }
        let Some(left) = node.left() else { return };
        if !volatile_field(ctx, left) {
            return;
        }
        let end = node.operator().map_or(node.end(), Node::end);
        ctx.report("NonAtomicCompoundOperator", left.start()..end, "A compound operation on a `volatile` field is not atomic");
        return;
    }
    if !matches!(node.op(), "++" | "--") {
        return;
    }
    let Some(expr) = node.expr() else { return };
    if volatile_field(ctx, expr) {
        ctx.report("NonAtomicCompoundOperator", node.range(), "An increment or decrement of a `volatile` field is not atomic");
    }
}

fn partial_empty_impl<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has_modifier("partial") {
        return;
    }
    let Some(body) = node.body().filter(|b| b.is(Kind::Block) && b.named().next().is_none() && !b.has_comments()) else { return };
    let _ = body;
    let Some(sig) = method_sig(node) else { return };
    let defined = type_members(ctx, node)
        .into_iter()
        .any(|n| n.is(Kind::MethodDeclaration) && n.body().is_none() && n.has_modifier("partial") && method_sig(n).as_deref() == Some(sig.as_str()));
    if defined {
        ctx.report_fix(
            "RedundantPartialMethodEmptyImplementation",
            node.range(),
            "The empty partial method implementation is redundant",
            Safety::Safe,
            without_declaration(ctx, node),
        );
    }
}

fn unused_anon_signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(params) = node.child(Field::Parameters) else { return };
    let list: Vec<Node<'a>> = params.find_all(Kind::Parameter).collect();
    if list.is_empty() {
        return;
    }
    let Some(body) = node.body() else { return };
    let mut any_used = false;
    for p in &list {
        let Some(local) = ctx.model.declared(*p) else { continue };
        if body.walk().any(|n| ctx.model.sym(n) == Sym::Local(local)) {
            any_used = true;
            break;
        }
    }
    if !any_used {
        // Without parameters it fits more delegates, but none with `out` parameters, and has no type of its own.
        let natural = node
            .outer_paren()
            .parent()
            .is_some_and(|d| d.is(Kind::VariableDeclarator) && d.parent().and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType)))
            || ctx.model.converted(node).def().and_then(|d| d.invoke()).is_none();
        let chosen = natural || node.outer_paren().parent_kind() == Kind::Argument || list.iter().any(|p| p.has_modifier("out"));
        let edits = if chosen { vec![] } else { vec![delete(params.range())] };
        let message = "None of the signature parameters are used; omit the signature";
        ctx.report_fix("UnusedAnonymousMethodSignature", params.range(), message, Safety::Safe, edits);
    }
}

fn unused_partial_param<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has_modifier("partial") || node.body().is_none() {
        return;
    }
    let Some(sig) = method_sig(node) else { return };
    let paired = type_members(ctx, node)
        .into_iter()
        .find(|n| n.is(Kind::MethodDeclaration) && n.body().is_none() && n.has_modifier("partial") && method_sig(*n).as_deref() == Some(sig.as_str()));
    let Some(paired) = paired.filter(|n| std::ptr::eq(n.file(), ctx.file)) else { return };
    let Some(body) = node.body() else { return };
    let Some(member) = ctx.model.member_at(node) else { return };
    let same = |other: MemberRef<'a>| other.name == member.name && other.container.self_ty().same(member.container.self_ty());
    let called = ctx.model.nodes().any(|(n, _)| {
        n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(same)
            || n.is(Kind::Identifier) && ctx.model.member(n).is_some_and(|m| same(m) && m.decl != Some(node) && m.decl != Some(paired))
    });
    let remove = |method: Node<'a>, param: Node<'a>| -> Option<cslint_lint::Edit> {
        let list: Vec<Node<'a>> = method.child(Field::Parameters)?.find_all(Kind::Parameter).collect();
        let index = list.iter().position(|p| *p == param)?;
        let range = if let Some(next) = list.get(index + 1) {
            if ctx.file.comments_in(param.end()..next.start()).next().is_some() {
                return None;
            }
            param.start()..next.start()
        } else if let Some(prev) = index.checked_sub(1).and_then(|i| list.get(i)) {
            if ctx.file.comments_in(prev.end()..param.start()).next().is_some() {
                return None;
            }
            prev.end()..param.end()
        } else {
            param.start()..param.end()
        };
        Some(delete(range))
    };
    for (index, p) in node.params().enumerate() {
        let Some(local) = ctx.model.declared(p) else { continue };
        if !body.walk().any(|n| ctx.model.sym(n) == Sym::Local(local)) {
            if let Some(name) = p.name() {
                let edits = if called {
                    vec![]
                } else {
                    let declaration = paired.params().nth(index);
                    let own = remove(node, p);
                    let other = declaration.and_then(|d| remove(paired, d));
                    match (own, other) {
                        (Some(a), Some(b)) => vec![a, b],
                        _ => vec![],
                    }
                };
                ctx.report_fix("UnusedParameterInPartialMethod", name, format!("Parameter `{}` is never used", local.name), Safety::Safe, edits);
            }
        }
    }
}

fn with_modifies_all<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(init) = node.child(Field::Initializer) else { return };
    let Some(expr) = node.expr() else { return };
    let Some(def) = ctx.model.ty(expr).def().filter(|d| d.is_record()) else { return };
    let mut target: Vec<&'a str> = Vec::new();
    for m in &def.members().all {
        if m.is_static() {
            continue;
        }
        let writable = match m.kind {
            MemberKind::Property => m.setter.is_some_and(|s| s.access != Access::Private),
            MemberKind::Field => !m.is_const() && !m.flags.has(Flags::READONLY),
            _ => false,
        };
        if writable {
            target.push(m.name);
        }
    }
    if target.is_empty() {
        return;
    }
    let mut assigned: Vec<&'a str> = Vec::new();
    for elem in init.named() {
        let Some(a) = elem.is(Kind::AssignmentExpression).then_some(elem) else { return };
        let Some(left) = a.left().map(Node::unparen).filter(|l| l.is(Kind::Identifier)) else { return };
        let name = left.text();
        if !target.contains(&name) {
            return;
        }
        assigned.push(name);
    }
    let mut assigned_sorted = assigned.clone();
    assigned_sorted.sort_unstable();
    let mut target_sorted = target.clone();
    target_sorted.sort_unstable();
    target_sorted.dedup();
    if assigned.len() == assigned_sorted.len() && assigned_sorted == target_sorted {
        let between = &ctx.file.text[expr.end() as usize..init.start() as usize];
        if let Some(offset) = between.find("with") {
            let start = expr.end() + offset as u32;
            let creation = expr.unparen();
            let edits = if creation.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]) {
                vec![replace(node, format!("{} {}", creation.text(), init.text()))]
            } else {
                vec![]
            };
            ctx.report_fix(
                "WithExpressionModifiesAllMembers",
                start..start + 4,
                "Every accessible member is modified; construct a new value instead",
                Safety::Safe,
                edits,
            );
        }
    }
}

fn assignment_instead_of_discard<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let Some(left) = node.left().map(Node::unparen) else { return };
    if !left.is(Kind::Identifier) || left.text() != "_" {
        return;
    }
    let declared = ctx.model.local(left).is_some_and(|l| l.decl.is(Kind::VariableDeclarator));
    if !declared {
        return;
    }
    let end = node.operator().map_or(node.end(), Node::end);
    let edits = ctx.model.local(left).map(|local| {
        let wanted = cslint_rules_base::edits::fresh_name(node, "value");
        let mut names: Vec<Node<'a>> = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier)).map(|(n, _)| n).collect();
        if let Some(name) = local.decl.name() {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.into_iter().map(|n| replace(n, wanted.as_str())).collect::<Vec<Edit>>()
    });
    ctx.report_fix("AssignmentInsteadOfDiscard", left.start()..end, "`_` is a local variable here, not a discard", Safety::Safe, edits.unwrap_or_default());
}

fn base_default_param<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    if !callee.expr().is_some_and(|r| r.is(Kind::Base)) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    let supplied = node.args().count();
    if supplied < m.params.len() && m.params[supplied..].iter().all(|p| p.is_optional()) {
        ctx.report("BaseMethodCallWithDefaultParameter", node.end().saturating_sub(1)..node.end(), "The base call relies on default parameter values");
    }
}

fn captured_primary_param<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.parent().filter(|p| p.is(Kind::ParameterList)) else { return };
    let Some(ctype) = list.parent().filter(|t| t.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration])) else { return };
    let Some(local) = ctx.model.declared(node) else { return };
    // A member with the parameter's name already captures it.
    if ctx.model.type_at(ctype).is_some_and(|t| !ctx.project.lookup(t.self_ty(), local.name).is_empty() || t.members().all.iter().any(|m| m.name == local.name))
    {
        return;
    }
    let mutated =
        ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && ctype.contains(n) && n != node && access_of(n) != Use::Read);
    if mutated {
        if let Some(name) = node.name() {
            let edits = (|| {
                let close = ctype.last_leaf();
                if close.text() != "}" {
                    return None;
                }
                let field_name = cslint_rules_base::edits::fresh_name(node, &format!("_{}", local.name));
                let ty = cslint_rules_base::edits::spell_type(ctx, node, local.ty);
                let field = format!("private {ty} {field_name} = {};", local.name);
                let mut edits = cslint_rules_base::edits::new_members(ctx, ctype, std::slice::from_ref(&field));
                if edits.is_empty() {
                    edits.push(insert(close.start(), format!("{field} ")));
                }
                for (n, i) in ctx.model.nodes() {
                    if i.sym == Sym::Local(local)
                        && n.is(Kind::Identifier)
                        && n != name
                        && ctype.contains(n)
                        && !n.ancestors().take_while(|a| *a != ctype).any(|a| a.is(Kind::BaseList))
                    {
                        edits.push(replace(n, field_name.clone()));
                    }
                }
                Some(edits)
            })()
            .unwrap_or_default();
            ctx.report_fix(
                "CapturedPrimaryConstructorParameterIsMutable",
                name,
                format!("`{}` is captured and mutated; use a field", local.name),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

fn certain_conditions<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    use cslint_lint::values::{Fact, analyze};
    let found = analyze(ctx.model, node);
    for c in found.conditions {
        if c.by_contract {
            let defensive = c.node.text().contains("null!")
                || c.node.ancestors().any(|a| {
                    a.is(Kind::InvocationExpression)
                        && a.expr().is_some_and(|e| {
                            e.is(Kind::MemberAccessExpression)
                                && e.name().is_some_and(|n| n.text() == "Assert")
                                && e.expr().is_some_and(|r| matches!(r.text(), "Debug" | "Trace"))
                        })
                });
            if defensive {
                continue;
            }
            let message = format!("The nullable annotations say that this is always {}", c.value);
            // Defensive checks against what callers pass anyway are worth keeping.
            ctx.report("ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract", c.node, message);
        } else {
            let edits = cslint_rules_base::edits::settled(ctx, c.node, c.value);
            ctx.report_fix("ConditionIsAlwaysTrueOrFalse", c.node, format!("This is always {}", c.value), Safety::Suggestion, edits);
        }
    }
    for (fact, at) in found.facts {
        if fact == Fact::NullArgument {
            let bang = at.is_any(&[
                Kind::NullLiteral,
                Kind::DefaultExpression,
                Kind::Identifier,
                Kind::MemberAccessExpression,
                Kind::InvocationExpression,
                Kind::ElementAccessExpression,
                Kind::ParenthesizedExpression,
            ]);
            let edits = if bang { vec![replace(at, format!("{}!", at.text()))] } else { vec![] };
            let message = "The method does not accept `null` for this parameter";
            ctx.report_fix("AssignNullToNotNullAttribute", at, message, Safety::Safe, edits);
            continue;
        }
        if fact == Fact::EmptyNullable {
            let edits = at.expr().map(|receiver| vec![replace(at, format!("{}.GetValueOrDefault()", receiver.text()))]).unwrap_or_default();
            ctx.report_fix("PossibleInvalidOperationException", at, "The nullable may have no value here", Safety::Suggestion, edits);
            continue;
        }
        if fact == Fact::NullDereference {
            let inner = at.unparen();
            let direct = inner.is(Kind::Identifier)
                || inner.kind().is_literal()
                || inner.is_any(&[Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ElementAccessExpression, Kind::ConditionalAccessExpression]);
            let ty = ctx.model.ty(at);
            let promised = ty.ann == Ann::NotNull || ty.is_type_param() && ty.ann != Ann::Nullable;
            let nonnull = promised && ty.is_reference_type() && !ty.has_error();
            let text = if direct { format!("{}!", inner.text()) } else { format!("({})!", inner.text()) };
            let forgiven = at.text().ends_with('!') || at.is(Kind::PostfixUnaryExpression) && at.op() == "!";
            let edits = if nonnull || forgiven { vec![] } else { vec![replace(at, text)] };
            ctx.report_fix("PossibleNullReferenceException", at, format!("`{}` may be `null` here", at.text()), Safety::Suggestion, edits);
            continue;
        }
        if fact == Fact::AlwaysNull {
            ctx.report_fix("ExpressionIsAlwaysNull", at, format!("`{}` is always `null` here", at.text()), Safety::Safe, vec![replace(at, "null")]);
            continue;
        }
        let (id, message) = match fact {
            Fact::NullDereference => unreachable!(),
            Fact::EmptyNullable => ("PossibleInvalidOperationException", "The nullable may have no value here".to_string()),
            Fact::AlwaysNull => ("ExpressionIsAlwaysNull", format!("`{}` is always `null` here", at.text())),
            Fact::NullArgument => unreachable!(),
            Fact::Disallowed => ("CS8607", "This may be `null`, which `[DisallowNull]` forbids".to_string()),
            Fact::Overflow { checked: true } => ("IntVariableOverflowInCheckedContext", "The result does not fit its type, so this throws".to_string()),
            Fact::Overflow { checked: false } => ("IntVariableOverflowInUncheckedContext", "The result does not fit its type and wraps around".to_string()),
            Fact::OutOfRange => ("ValueRangeAttributeViolation", "The annotation rules this value out".to_string()),
            Fact::Sign(sign) => ("SuspiciousMathSignMethod", format!("`Math.Sign` always returns {sign} here")),
        };
        ctx.report(id, at, message);
    }
}

fn hides_default_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(field), Some(name)) = (ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Field), node.name()) else { return };
    let Some(owner) = node.ancestors().find(|a| a.kind().is_type_declaration()) else { return };
    let direct = owner.find(Kind::BaseList).into_iter().flat_map(|l| l.walk()).filter_map(|n| ctx.model.ty(n).def()).filter(|d| d.is_interface());
    let inherited = ctx.project.all_interfaces(field.container.self_ty());
    let hidden = direct.chain(inherited.iter().filter_map(|t| t.def())).find_map(|d| {
        let named = owner.find(Kind::BaseList).is_some_and(|l| l.walk().any(|n| ctx.model.ty(n).def() == Some(d)));
        if !named {
            return None;
        }
        d.members()
            .named(field.name)
            .iter()
            .copied()
            .find(|p| p.is_property() && !p.is_static() && !p.flags.has(Flags::ABSTRACT) && has_accessor_body(p.decl))
            .map(|p| (d, p))
    });
    if let Some((interface, property)) = hidden {
        let implemented = field.container.members().all.iter().any(|m| m.explicit_interface.is_some() && m.name == field.name);
        if implemented {
            return;
        }
        let message = format!("`{}` does not implement the property with a default in `{}`", field.name, interface.name);
        let edits = (|| {
            if property.setter.is_some() && field.flags.has(Flags::READONLY) {
                return None;
            }
            let ty = cslint_rules_base::edits::spell_type(ctx, node, property.ty);
            let mut accessors = String::new();
            if property.getter.is_some() {
                accessors.push_str(&format!("get => {}; ", field.name));
            }
            if property.setter.is_some() {
                accessors.push_str(&format!("set => {} = value; ", field.name));
            }
            let member = format!("{ty} {}.{} {{ {accessors}}}", interface.name, field.name);
            let mut edits = cslint_rules_base::edits::new_members(ctx, owner, std::slice::from_ref(&member));
            if edits.is_empty() {
                let close = owner.last_leaf();
                if close.text() != "}" {
                    return None;
                }
                edits.push(insert(close.start(), format!("{member} ")));
            }
            edits.push(replace(name, name.text()));
            Some(edits)
        })()
        .unwrap_or_default();
        ctx.report_fix("FieldHidesInterfacePropertyWithDefaultImplementation", name, message, Safety::Suggestion, edits);
    }
}

fn has_accessor_body<'a>(property: Option<Node<'a>>) -> bool {
    property.is_some_and(|p| {
        p.has(Kind::ArrowExpressionClause) || p.walk().any(|a| a.is(Kind::AccessorDeclaration) && (a.body().is_some() || a.has(Kind::ArrowExpressionClause)))
    })
}

fn declaration_semicolon<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let last = node.leaves().last();
    let semicolon = last.filter(|l| l.text() == ";").or_else(|| node.next_leaf().filter(|l| l.text() == ";"));
    // `RedundantTypeDeclarationBody` replaces an empty body with the semicolon.
    let filled = |close: Node<'a>| close.text() == "}" && close.prev_leaf().is_some_and(|l| l.text() != "{");
    if let Some(semicolon) = semicolon.filter(|s| s.prev_leaf().is_some_and(filled)) {
        ctx.report_fix("RedundantDeclarationSemicolon", semicolon, "The declaration ends at its brace", Safety::Safe, vec![delete(semicolon.range())]);
    }
}

fn unmatched_checked_operator<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let shape = |o: Node<'a>| {
        let keyword = o.children().find(|c| c.text() == "operator")?;
        let next = keyword.next_leaf()?;
        let checked = next.text() == "checked";
        let symbol = if checked { next.next_leaf()? } else { next };
        Some((keyword, checked, symbol.text(), o.params().count()))
    };
    let operators: Vec<_> = node
        .children()
        .flat_map(|c| if c.is(Kind::OperatorDeclaration) { vec![c] } else { c.find_all(Kind::OperatorDeclaration).collect() })
        .filter_map(shape)
        .collect();
    if !operators.iter().any(|o| o.1) {
        return;
    }
    for (keyword, checked, symbol, arity) in &operators {
        let checkable = matches!((*symbol, *arity), ("+" | "-" | "*" | "/", 2) | ("-" | "++" | "--", 1));
        if checkable && !checked && !operators.iter().any(|o| o.1 && o.2 == *symbol && o.3 == *arity) {
            let decl = keyword.ancestors().find(|a| a.is(Kind::OperatorDeclaration));
            let edits = decl
                .filter(|d| std::ptr::eq(d.file(), ctx.file))
                .map(|d| {
                    let text = d.text();
                    let checked_text = text.replacen("operator ", "operator checked ", 1);
                    let indent = ctx.file.indent_at(d.start());
                    let nl = ctx.file.newline();
                    vec![insert(d.end(), format!("{nl}{indent}{checked_text}"))]
                })
                .unwrap_or_default();
            ctx.report_fix(
                "OperatorWithoutMatchedCheckedOperator",
                *keyword,
                format!("Other operators have a `checked` version, `{symbol}` has none"),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

/// Library methods that change the collection they are called on.
fn mutates<'a>(m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    m.container.namespace.starts_with("System.Collections")
        && matches!(
            m.name,
            "Add"
                | "AddRange"
                | "AddFirst"
                | "AddLast"
                | "Clear"
                | "Dequeue"
                | "Enqueue"
                | "Insert"
                | "InsertRange"
                | "Pop"
                | "Push"
                | "Remove"
                | "RemoveAll"
                | "RemoveAt"
                | "RemoveRange"
                | "TryAdd"
        )
}

fn modified_while_enumerated<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(mut source), Some(body)) = (node.expr().map(Node::unparen), node.body()) else { return };
    // These still enumerate the collection itself.
    while let Some(m) = ctx.model.call(source).filter(|m| m.container.is_named("System.Linq", "Enumerable") && source.is(Kind::InvocationExpression)) {
        if !matches!(m.name, "Where" | "Select" | "Skip" | "Take" | "SkipWhile" | "TakeWhile" | "OfType" | "Cast") {
            return;
        }
        let Some(inner) = source.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr) else { return };
        source = inner.unparen();
    }
    if !source.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) || ctx.model.is_type_name(source) {
        return;
    }
    let Some(collection) = ctx.model.ty(source).def().filter(|d| d.namespace == "System.Collections.Generic") else { return };
    let methods: &[&str] = match collection.name {
        "List" => &["Add", "AddRange", "Clear", "Insert", "InsertRange", "Remove", "RemoveAll", "RemoveAt", "RemoveRange", "Reverse", "Sort"],
        "HashSet" => &["Add"],
        "Queue" => &["Enqueue"],
        _ => return,
    };
    let leaves = |n: Node<'a>| {
        n.ancestors()
            .take_while(|a| node.contains(*a) && *a != node)
            .filter(|a| a.is(Kind::Block))
            .any(|b| b.named().last().is_some_and(|l| l.is_any(&[Kind::BreakStatement, Kind::ReturnStatement, Kind::ThrowStatement, Kind::GotoStatement])))
    };
    let changes: Vec<Node<'a>> = body
        .walk_same_function()
        .filter_map(|n| match n.kind() {
            Kind::InvocationExpression => {
                let access = n.expr().filter(|e| e.is(Kind::MemberAccessExpression))?;
                let name = access.name()?;
                (access.expr()?.same_code(source) && methods.contains(&name.text())).then_some(name)
            }
            Kind::ElementAccessExpression if collection.name == "List" => {
                let written = access_of(n) != Use::Read && n.expr()?.same_code(source);
                n.find(Kind::BracketedArgumentList).filter(|_| written)
            }
            _ => None,
        })
        .filter(|n| !leaves(*n))
        .collect();
    let edits = if source.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
        ctx.model
            .ty(source)
            .args()
            .first()
            .copied()
            .map(|elem| {
                let ty = cslint_rules_base::edits::spell_type(ctx, source, elem);
                vec![replace(source, format!("new System.Collections.Generic.List<{ty}>({})", source.text()))]
            })
            .unwrap_or_default()
    } else {
        vec![]
    };
    for at in changes {
        ctx.report_fix(
            "PossibleInvalidOperationExceptionCollectionWasModified",
            at,
            "Changing the collection makes the loop around it throw",
            Safety::Suggestion,
            edits.clone(),
        );
    }
}

fn nested_try<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(block) = node.body().or_else(|| node.find(Kind::Block)) else { return };
    let statements: Vec<Node<'a>> = block.named().collect();
    let [inner] = statements[..] else { return };
    if node.has(Kind::FinallyClause)
        && !node.has(Kind::CatchClause)
        && inner.is(Kind::TryStatement)
        && inner.has(Kind::CatchClause)
        && !inner.has(Kind::FinallyClause)
    {
        ctx.report_fix(
            "TryStatementsCanBeMerged",
            node.first_leaf(),
            "One `try` can have both the `catch` and the `finally`",
            Safety::Safe,
            vec![delete(node.start()..inner.start()), delete(inner.end()..block.end())],
        );
    }
}

fn immutable_array_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let filled = node.child(Field::Initializer).or_else(|| node.find(Kind::InitializerExpression)).filter(|i| i.named().next().is_some());
    if let Some(initializer) = filled.filter(|_| ctx.model.ty(node).is_named("System.Collections.Immutable", "ImmutableArray", 1)) {
        let values: Vec<String> = initializer.named().map(|n| n.text().to_string()).collect();
        let edits = if values.is_empty() || values.iter().any(|v| v.contains("//")) {
            vec![]
        } else {
            vec![replace(node, format!("System.Collections.Immutable.ImmutableArray.Create({})", values.join(", ")))]
        };
        ctx.report_fix(
            "ImmutableArrayWithCollectionInitializer",
            initializer,
            "A new `ImmutableArray` has no storage, so adding to it throws",
            Safety::Suggestion,
            edits,
        );
    }
}

fn conditional_side_effects<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.call(node).is_some_and(|m| m.attribute("ConditionalAttribute").is_some()) {
        return;
    }
    let changes: Vec<Node<'a>> = node
        .args()
        .flat_map(Node::walk_same_function)
        .filter_map(|n| match n.kind() {
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(n.op(), "++" | "--") => Some(n),
            Kind::InvocationExpression if ctx.model.call(n).is_some_and(mutates) => n.expr().and_then(|e| e.name().or(Some(e))),
            _ => None,
        })
        .collect();
    for at in changes {
        ctx.report("PossiblyUnintendedSideEffectsInsideConditionalInvocation", at, "This does not happen in builds that leave the call out");
    }
}

/// `\u000A` is `\n` and `\U00000041` is `\u0041`.
fn long_escapes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    let holder = if node.is(Kind::StringContent) { node.parent().map_or("", Node::text) } else { text };
    let opening = holder.split('"').next().unwrap_or("");
    if opening.contains('@') || holder[opening.len()..].starts_with("\"\"\"") {
        return;
    }
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        let digits = match bytes[i + 1] {
            b'u' => 4,
            b'U' => 8,
            b'x' => bytes[i + 2..].iter().take(4).take_while(|b| b.is_ascii_hexdigit()).count(),
            _ => 0,
        };
        let end = i + 2 + digits;
        if let Some(code) = text.get(i + 2..end).filter(|_| digits > 0).and_then(|d| u32::from_str_radix(d, 16).ok()) {
            let short = match code {
                0 => Some("\\0".to_string()),
                7 => Some("\\a".to_string()),
                8 => Some("\\b".to_string()),
                9 => Some("\\t".to_string()),
                10 => Some("\\n".to_string()),
                11 => Some("\\v".to_string()),
                12 => Some("\\f".to_string()),
                13 => Some("\\r".to_string()),
                _ if digits == 8 && code <= 0xFFFF => Some(format!("\\u{code:04X}")),
                _ => None,
            };
            if let Some(short) = short {
                let range = node.start() + i as u32..node.start() + end as u32;
                ctx.report_fix(
                    "CanSimplifyStringEscapeSequence",
                    range.clone(),
                    format!("`{short}` is shorter"),
                    Safety::Safe,
                    vec![Edit { range, text: short }],
                );
            }
        }
        i = end;
    }
}

fn extension_blocks<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let blocks: Vec<Node<'a>> =
        node.children().flat_map(|c| if c.is(Kind::ExtensionDeclaration) { vec![c] } else { c.find_all(Kind::ExtensionDeclaration).collect() }).collect();
    for block in &blocks {
        let members = block.children().skip_while(|c| !c.text().starts_with('{'));
        if members.flat_map(|c| if c.first_named().is_some() { vec![c] } else { vec![] }).next().is_none() {
            ctx.report_fix("EmptyExtensionBlock", *block, "The extension block has no members", Safety::Safe, vec![delete(whole_lines(*block))]);
        }
    }
    let methods: Vec<Node<'a>> =
        node.children().flat_map(|c| if c.is(Kind::MethodDeclaration) { vec![c] } else { c.find_all(Kind::MethodDeclaration).collect() }).collect();
    for method in methods {
        let (Some(first), Some(name)) = (method.params().next().filter(|p| p.has_modifier("this")), method.name()) else { continue };
        let modifiers = |p: Node<'a>| p.modifiers().map(Node::text).filter(|m| *m != "this").collect::<Vec<_>>();
        let target = blocks.iter().find(|b| {
            b.params().next().is_some_and(|p| {
                let same_type = p.ty().zip(first.ty()).is_some_and(|(a, b)| a.same_code(b));
                same_type && p.name().map(Node::text) == first.name().map(Node::text) && modifiers(p) == modifiers(first)
            })
        });
        if let Some(block) = target {
            let edits = (|| {
                let text = method.text();
                let param_start = (first.start() - method.start()) as usize;
                let param_end = (first.end() - method.start()) as usize;
                let mut head = text[..param_start].to_string();
                head = head.replacen("static ", "", 1);
                let mut tail = &text[param_end..];
                if let Some(rest) = tail.strip_prefix(',') {
                    tail = rest.trim_start();
                }
                let moved = format!("{head}{tail}");
                let close = block.last_leaf();
                if close.text() != "}" {
                    return None;
                }
                let line_start = ctx.file.text[..method.start() as usize].rfind('\n').map_or(0, |i| i + 1);
                let line_end = ctx.file.text[method.end() as usize..].find('\n').map_or(ctx.file.text.len(), |i| method.end() as usize + i);
                let only =
                    ctx.file.text[line_start..method.start() as usize].trim().is_empty() && ctx.file.text[method.end() as usize..line_end].trim().is_empty();
                let remove = if only { delete(line_start as u32..line_end as u32) } else { delete(method.range()) };
                Some(vec![remove, insert(close.start(), format!("{moved} "))])
            })()
            .unwrap_or_default();
            ctx.report_fix("MoveToExtensionBlock", name, "An extension block for this receiver already exists", Safety::Suggestion, edits);
        }
    }
}

fn optional_constructor_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(initializer) = node.find(Kind::ConstructorInitializer).filter(|i| i.has(Kind::This)) else { return };
    let (Some(m), Some(target)) = (ctx.model.member_at(node), ctx.model.call(initializer)) else { return };
    if !node.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments()) || !m.attributes().is_empty() {
        return;
    }
    let own: Vec<Node<'a>> = node.params().collect();
    let args: Vec<Node<'a>> = initializer.args().collect();
    let forwarded = !own.is_empty()
        && args.len() > own.len()
        && args.len() == target.params.len()
        && own.iter().zip(&args).enumerate().all(|(i, (p, a))| {
            a.name().is_none()
                && a.expr().is_some_and(|e| e.is(Kind::Identifier) && p.name().is_some_and(|n| n.text() == e.text()))
                && m.params[i].name == target.params[i].name
                && m.params[i].ty.same(target.params[i].ty)
        });
    let extra = &args[own.len().min(args.len())..];
    if !forwarded || !extra.iter().all(|a| a.name().is_none() && a.expr().is_some_and(|e| ctx.model.constant(e).is_some())) {
        return;
    }
    if let (Some(first), Some(last)) = (extra.first(), extra.last()) {
        let id = if m.access == Access::Private { "IntroduceOptionalParameters.Local" } else { "IntroduceOptionalParameters.Global" };
        ctx.report(id, first.start()..last.end(), "Default values on the other constructor make this one unnecessary");
    }
}

fn constant_qualifier<'a>(node: Node<'a>) -> bool {
    match node.kind() {
        k if k.is_literal() => !node.is(Kind::NullLiteral),
        Kind::InterpolatedStringExpression
        | Kind::ObjectCreationExpression
        | Kind::ImplicitObjectCreationExpression
        | Kind::AnonymousObjectCreationExpression => true,
        _ => false,
    }
}

fn constant_conditional_access<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(qualifier) = node.expr() else { return };
    if constant_qualifier(qualifier) {
        if let Some(op) = node.operator() {
            let ty = ctx.model.ty(node);
            let edits = if ty.has_error() {
                vec![]
            } else {
                let mut text = node.text().to_string();
                let offset = (op.start() - node.start()) as usize;
                if text.as_bytes().get(offset) == Some(&b'?') {
                    text.remove(offset);
                    let cast = cslint_rules_base::edits::spell_type(ctx, node, ty);
                    vec![replace(node, format!("(({cast}){text})"))]
                } else {
                    vec![]
                }
            };
            ctx.report_fix("ConstantConditionalAccessQualifier", op, "The qualifier is never null; the conditional access is unnecessary", Safety::Safe, edits);
        }
    }
}

fn in_unchecked_context<'a>(node: Node<'a>) -> bool {
    for a in node.ancestors() {
        if a.is(Kind::CheckedStatement) || a.is(Kind::CheckedExpression) {
            return a.has(Kind::KwUnchecked);
        }
        if a.kind().is_function_boundary() {
            break;
        }
    }
    false
}

fn sum_unchecked<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Sum" || m.container.namespace != "System.Linq" || m.container.name != "Enumerable" || !in_unchecked_context(node) {
        return;
    }
    if let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.name()) {
        ctx.report("EnumerableSumInExplicitUncheckedContext", callee, "`Enumerable.Sum` is called inside an explicit `unchecked` context");
    }
}

fn format_item_spans(content: &str, base: u32) -> Vec<(usize, u32, u32)> {
    let bytes = content.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                i += 2;
                continue;
            }
            let start = i;
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 {
                if let Ok(idx) = content[i + 1..j].parse::<usize>() {
                    if let Some(close) = content[j..].find('}') {
                        let end = j + close;
                        out.push((idx, base + start as u32, base + end as u32 + 1));
                        i = end + 1;
                        continue;
                    }
                }
            }
        } else if bytes[i] == b'}' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
            i += 2;
            continue;
        }
        i += 1;
    }
    out
}

fn is_format_call<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let Some(m) = ctx.model.call(node) else { return false };
    (m.container.namespace == "System" && m.container.name == "String" && m.name == "Format")
        || (m.container.namespace == "System" && m.container.name == "Console" && matches!(m.name, "WriteLine" | "Write"))
        || (m.container.namespace == "System.IO" && m.container.name == "TextWriter" && matches!(m.name, "WriteLine" | "Write"))
        || (m.container.namespace == "System.Text" && m.container.name == "StringBuilder" && m.name == "AppendFormat")
}

fn format_string_problem<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !is_format_call(ctx, node) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    if args.len() <= 1 {
        return;
    }
    let lit = args[0];
    if !matches!(lit.kind(), Kind::StringLiteral | Kind::VerbatimStringLiteral) {
        return;
    }
    let text = lit.text();
    let (skip, quote_len) = if text.starts_with('@') {
        (2, 1)
    } else if text.starts_with('"') {
        (1, 1)
    } else {
        return;
    };
    if text.len() < skip + quote_len {
        return;
    }
    let content_start = lit.start() + skip as u32;
    let content = &text[skip..text.len() - quote_len];
    let items = format_item_spans(content, content_start);
    let supplied = args.len() - 1;
    let mut used = vec![false; supplied];
    for (idx, start, end) in &items {
        if *idx >= supplied {
            let edits = vec![delete(*start..*end)];
            ctx.report_fix("FormatStringProblem", *start..*end, format!("No argument for format item {{{idx}}}"), Safety::Suggestion, edits);
        } else {
            used[*idx] = true;
        }
    }
    let raw: Vec<Node<'a>> = node.args().collect();
    for (i, arg) in args[1..].iter().enumerate() {
        if !used[i] {
            let raw_arg = raw.get(i + 1).copied();
            let edits = raw_arg
                .and_then(|a| {
                    let range = if let Some(next) = raw.get(i + 2) { a.start()..next.start() } else { raw.get(i)?.end()..a.end() };
                    Some(vec![delete(range)])
                })
                .unwrap_or_default();
            ctx.report_fix("FormatStringProblem", arg.range(), "Argument is not referenced by the format string", Safety::Suggestion, edits);
        }
    }
}

fn self_recursive<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    let expr = expr.unparen();
    if expr.is(Kind::InvocationExpression) {
        return ctx.model.call(expr) == Some(m);
    }
    if expr.is(Kind::ConditionalExpression) {
        let then = expr.child(Field::Consequence).is_some_and(|e| self_recursive(ctx, e, m));
        let els = expr.child(Field::Alternative).is_some_and(|e| self_recursive(ctx, e, m));
        return then && els;
    }
    false
}

fn recursive_all_paths<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let Some(body) = node.body() else { return };
    let recursive = if body.is(Kind::ArrowExpressionClause) {
        body.expr().is_some_and(|e| self_recursive(ctx, e, m))
    } else if body.is(Kind::Block) {
        let stmts: Vec<Node<'a>> = body.named().collect();
        let Some(last) = stmts.last() else { return };
        let earlier_control = stmts[..stmts.len() - 1].iter().any(|s| {
            matches!(
                s.kind(),
                Kind::ReturnStatement
                    | Kind::ThrowStatement
                    | Kind::IfStatement
                    | Kind::ForStatement
                    | Kind::ForeachStatement
                    | Kind::WhileStatement
                    | Kind::DoStatement
                    | Kind::SwitchStatement
                    | Kind::TryStatement
                    | Kind::LockStatement
                    | Kind::UsingStatement
                    | Kind::CheckedStatement
                    | Kind::UnsafeStatement
                    | Kind::FixedStatement
            )
        });
        !earlier_control && matches!(last.kind(), Kind::ReturnStatement | Kind::ExpressionStatement) && last.expr().is_some_and(|e| self_recursive(ctx, e, m))
    } else {
        false
    };
    if recursive {
        if let Some(name) = node.name() {
            ctx.report("FunctionRecursiveOnAllPaths", name, "Every path calls the method recursively");
        }
    }
}

fn invalid_range<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let (Some(l), Some(r)) = (
        ctx.model.constant(left).and_then(cslint_lint::semantic::symbol::Const::as_int),
        ctx.model.constant(right).and_then(cslint_lint::semantic::symbol::Const::as_int),
    ) else {
        return;
    };
    if l > r {
        ctx.report("IndexingByInvalidRange", left.range(), "The range start is greater than the range end");
    }
}

fn iterator_result_ignored<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !m.flags.has(Flags::ITERATOR) {
        return;
    }
    if !node.parent().is_some_and(|p| p.is(Kind::ExpressionStatement)) {
        return;
    }
    let Some(callee) = node.expr() else { return };
    let at = if callee.is_any(&[Kind::Identifier, Kind::GenericName]) {
        callee
    } else if let Some(n) = callee.name() {
        n
    } else {
        return;
    };
    let edits = node
        .parent()
        .filter(|p| std::ptr::eq(p.file(), ctx.file))
        .map(|stmt| vec![replace(stmt, format!("foreach (var _ in {}) {{ }}", node.text()))])
        .unwrap_or_default();
    ctx.report_fix("IteratorMethodResultIsIgnored", at, "An iterator only runs when its result is enumerated", Safety::Suggestion, edits);
}

fn optional_param_rules<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Method {
        return;
    }
    let container = m.container;
    for (i, param) in m.params.iter().enumerate() {
        if !param.is_optional() {
            continue;
        }
        let Some(decl) = param.decl else { continue };
        let hidden = container.members().all.iter().any(|other| {
            other.kind == MemberKind::Method
                && other.name == m.name
                && !std::ptr::eq(*other, m)
                && other.params.len() == i
                && other.params.iter().enumerate().all(|(j, op)| op.ty.same(m.params[j].ty))
                && other.container == container
        });
        if hidden {
            ctx.report("MethodOverloadWithOptionalParameter", decl.range(), "An overload without the optional parameter hides this default value");
        }
    }
    if let Some(base) = ctx.project.overridden(m) {
        for (i, param) in m.params.iter().enumerate() {
            if !param.is_optional() {
                continue;
            }
            let Some(base_param) = base.member.params.get(i) else { continue };
            if !base_param.is_optional() || param.default == base_param.default {
                continue;
            }
            if !(param.ty.is_numeric() || param.ty.is_string() || param.ty.special() == Special::Boolean || param.ty.is_enum()) {
                continue;
            }
            let Some(decl) = param.decl else { continue };
            let Some(value) = decl.child(Field::Value) else { continue };
            let before = &ctx.file.text[decl.start() as usize..value.start() as usize];
            let Some(eq) = before.rfind('=') else { continue };
            let start = decl.start() + eq as u32;
            let wanted = base_param.decl.and_then(|d| d.child(Field::Value)).map(Node::text).filter(|t| {
                let trimmed = t.trim_start_matches('-');
                trimmed.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'_') && !trimmed.is_empty()
                    || matches!(trimmed, "true" | "false" | "null")
                    || t.starts_with('"')
            });
            let edits = wanted.map(|t| vec![replace(value, t)]).unwrap_or_default();
            ctx.report_fix(
                "OptionalParameterHierarchyMismatch",
                start..value.end(),
                format!("Optional parameter default differs from the base method's value for `{}`", param.name),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

fn readonly_struct_receiver<'a>(ctx: &Ctx<'a, '_>, receiver: Node<'a>) -> Option<cslint_lint::semantic::symbol::TypeRef<'a>> {
    let ty = ctx.model.ty(receiver);
    let def = ty.def().filter(|d| d.is_struct() && d.special == Special::None)?;
    let receiver = receiver.unparen();
    let sym = ctx.model.sym(receiver);
    let sym = if matches!(sym, Sym::None) { receiver.name().map_or(sym, |n| ctx.model.sym(n)) } else { sym };
    match sym {
        Sym::Member(m) if m.is_field() && m.flags.has(Flags::READONLY) => Some(def),
        Sym::Local(l) if l.kind == LocalKind::Parameter && l.flags.has(Flags::REF_READONLY) => Some(def),
        _ => None,
    }
}

fn impure_readonly_call<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.kind != MemberKind::Method || m.is_static() {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr() else { return };
    let Some(def) = readonly_struct_receiver(ctx, receiver) else { return };
    // Nothing in a `readonly struct` changes it.
    if m.container != def || !matches!(def.origin, Origin::Source) || (m.flags | def.flags).has(Flags::READONLY) {
        return;
    }
    if let Some(name) = callee.name() {
        let sym = ctx.model.sym(receiver);
        let sym = if matches!(sym, Sym::None) { receiver.name().map_or(sym, |n| ctx.model.sym(n)) } else { sym };
        let modifier = match sym {
            Sym::Member(m) if m.is_field() && m.flags.has(Flags::READONLY) && !m.container.flags.has(Flags::READONLY) => {
                m.decl.and_then(|d| d.parent()?.parent()).filter(|d| d.is(Kind::FieldDeclaration)).and_then(|d| d.modifiers().find(|x| x.text() == "readonly"))
            }
            Sym::Local(l) if l.kind == LocalKind::Parameter && l.flags.has(Flags::REF_READONLY) => l.decl.modifiers().find(|x| x.text() == "in"),
            _ => None,
        };
        let edits = modifier.filter(|m| std::ptr::eq(m.file(), ctx.file)).map(without_word).into_iter().collect();
        let message = "Calling a potentially mutating struct method on a readonly variable copies the value";
        ctx.report_fix("PossiblyImpureMethodCallOnReadonlyVariable", name, message, Safety::Suggestion, edits);
    }
}

fn property_field_keyword<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    let has_get = accessors.iter().any(|a| a.name().is_some_and(|n| n.is(Kind::KwGet)));
    let has_set = accessors.iter().any(|a| a.name().is_some_and(|n| n.is(Kind::KwSet) || n.is(Kind::KwInit)));
    let mut uses: Vec<(Node<'a>, bool)> = Vec::new();
    for n in node.walk().filter(|n| n.is(Kind::Identifier) && n.text() == "field") {
        let Some(local) = ctx.model.local(n) else { continue };
        if local.kind == LocalKind::BackingField && local.decl == node {
            uses.push((n, access_of(n) != Use::Read));
        }
    }
    if uses.is_empty() {
        return;
    }
    if has_get && !has_set && uses.iter().all(|(_, write)| !*write) {
        ctx.report("PropertyFieldKeywordIsNeverAssigned", uses[0].0.range(), "The backing field is read but never assigned");
    } else if has_set && !has_get && uses.iter().all(|(_, write)| *write) {
        ctx.report("PropertyFieldKeywordIsNeverUsed", uses[0].0.range(), "The backing field is assigned but never read");
    }
}

fn redundant_capacity<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Sym::Member(ctor) = ctx.model.sym(node) else { return };
    if ctor.kind != MemberKind::Constructor || ctor.params.len() != 1 || ctor.params[0].name != "capacity" || !ctor.params[0].ty.is(Special::Int32) {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [arg] = args.as_slice() else { return };
    let Some(cap) = ctx.model.constant(*arg).and_then(cslint_lint::semantic::symbol::Const::as_int) else { return };
    let Some(init) = node.child(Field::Initializer) else { return };
    // `{ Size = 1 }` sets members of an object, whatever its capacity is.
    let elements = init.named().all(|e| !e.is(Kind::AssignmentExpression) || e.left().is_some_and(|l| !l.is(Kind::Identifier)));
    let count = init.named().count() as i128;
    if elements && cap >= 0 && count > cap {
        ctx.report_fix(
            "RedundantCapacityArgument",
            arg.range(),
            "More elements are supplied than the capacity argument",
            Safety::Safe,
            vec![delete(arg.range())],
        );
    }
}

fn string_span_comparison<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let lt = ctx.model.ty(left);
    let rt = ctx.model.ty(right);
    let span = |t: cslint_lint::semantic::ty::Ty<'a>| t.is(Special::Span) || t.is(Special::ReadOnlySpan);
    let (string_side, span_side) = if span(lt) && rt.is_string() {
        (right, left)
    } else if span(rt) && lt.is_string() {
        (left, right)
    } else {
        return;
    };
    let Some(op) = node.operator() else { return };
    let start = op.start().min(string_side.start());
    let end = op.end().max(string_side.end());
    let call = format!("{}.SequenceEqual({})", span_side.text(), string_side.text());
    let text = if node.op() == "!=" { format!("!{call}") } else { call };
    ctx.report_fix("StringSpanComparison", start..end, "A span compared to a string compares memory locations", Safety::Suggestion, vec![replace(node, text)]);
}

fn unassigned_readonly<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    if !field.has_modifier("readonly") || field.has_modifier("const") {
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.access != Access::Private || m.container.flags.any(Flags::PARTIAL | Flags::EXTERN) {
        return;
    }
    if node.child(Field::Value).is_some() {
        return;
    }
    let assigned = ctx.usage.member(m).writes > 0 || ctx.usage.member(m).by_ref;
    if !assigned {
        if let Some(name) = node.name() {
            let edits = if !m.flags.has(Flags::FIXED) && cslint_rules_base::edits::can_initialize(m) { vec![insert(node.end(), " = default")] } else { vec![] };
            ctx.report_fix("UnassignedReadonlyField.Compiler", name, format!("Readonly field `{}` is never assigned", m.name), Safety::Safe, edits);
        }
    }
}

fn zero_value_expression<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let expr = expr.unparen();
    if !expr.is(Kind::BinaryExpression) || expr.op() != "*" {
        return false;
    }
    let zero = |n: Option<Node<'a>>| n.and_then(|n| ctx.model.constant(n)).is_some_and(cslint_lint::semantic::symbol::Const::is_zero);
    zero(expr.left()) || zero(expr.right())
}

fn negative_index<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let ns = m.container.namespace;
    let name = m.name;
    let relevant = matches!(
        (ns, m.container.name, name),
        ("System", "String", "Substring" | "Remove" | "Insert")
            | ("System.Collections.Generic", "List`1" | "List", "RemoveAt" | "Insert" | "GetRange" | "RemoveRange")
            | ("System.Linq", "Enumerable", "Skip" | "Take" | "ElementAt" | "ElementAtOrDefault")
            | ("System", "Span`1" | "ReadOnlySpan`1" | "Span" | "ReadOnlySpan", "Slice")
            | ("System.Text", "StringBuilder", "Remove" | "Insert")
    );
    if !relevant {
        return;
    }
    for arg in node.args().filter_map(Node::expr) {
        if ctx.model.constant(arg).and_then(cslint_lint::semantic::symbol::Const::as_int).is_some_and(|v| v < 0) {
            ctx.report("NegativeIndex", arg, "A negative index throws `ArgumentOutOfRangeException`");
        }
    }
}

fn volatile_by_ref<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has_modifier("out") {
        return;
    }
    let Some(expr) = node.expr().filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(member) = ctx.model.member(expr).filter(|m| m.is_field() && m.flags.has(Flags::VOLATILE)) else { return };
    let Some(call) = node.ancestors().find(|a| a.is(Kind::InvocationExpression)) else { return };
    if let Some(m) = ctx.model.call(call) {
        if m.container.is_named("System.Threading", "Interlocked") || m.container.is_named("System.Threading", "Volatile") {
            return;
        }
    }
    let Some(stmt) =
        node.ancestors().take_while(|a| !a.kind().is_function_boundary()).find(|a| a.parent().is_some_and(|p| p.is_any(&[Kind::Block, Kind::SwitchSection])))
    else {
        return;
    };
    let name = cslint_rules_base::edits::fresh_name(node, "value");
    let edits = vec![insert(stmt.start(), format!("var {name} = {}; ", expr.text())), replace(expr, name)];
    ctx.report_fix(
        "ByRefArgumentIsVolatileField",
        node,
        format!("Passing volatile field `{}` by reference drops its guarantees", member.name),
        Safety::Suggestion,
        edits,
    );
}

fn long_literal_suffix<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    if !text.ends_with('l') {
        return;
    }
    let mut fixed = text.to_string();
    fixed.pop();
    fixed.push('L');
    ctx.report_fix("LongLiteralEndingLowerL", node, "Use an uppercase `L` for a long literal", Safety::Safe, vec![replace(node, fixed)]);
}

fn object_pattern_to_var<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(pattern) = node.child(Field::Pattern).filter(|p| p.is(Kind::RecursivePattern)) else { return };
    if pattern.ty().is_some() || pattern.find(Kind::PositionalPatternClause).is_some() || pattern.walk().any(|n| n.is(Kind::Subpattern)) {
        return;
    }
    let Some(name) = pattern.name().filter(|n| n.text() != "_") else { return };
    let Some(expr) = node.expr() else { return };
    let ty = ctx.model.ty(expr);
    let always = expr.is(Kind::Identifier) && ty.is_known() && ty.is_value_type() && ty.nullable_underlying().is_none();
    if !always {
        return;
    }
    ctx.report_fix(
        "ReplaceObjectPatternWithVarPattern",
        pattern,
        "The object pattern only names the value",
        Safety::Suggestion,
        vec![replace(pattern, format!("var {}", name.text()))],
    );
}

fn overflow_sensitive<'a>(node: Node<'a>) -> bool {
    node.walk().any(|n| {
        (n.is(Kind::BinaryExpression) && matches!(n.op(), "+" | "-" | "*" | "/" | "%" | "<<" | ">>"))
            || (n.is(Kind::AssignmentExpression) && matches!(n.op(), "+=" | "-=" | "*=" | "/=" | "%=" | "<<=" | ">>="))
            || (n.is_any(&[Kind::PrefixUnaryExpression, Kind::PostfixUnaryExpression]) && matches!(n.op(), "++" | "--" | "-" | "+"))
            || n.is_any(&[Kind::CastExpression, Kind::CheckedExpression, Kind::CheckedStatement])
    })
}

fn redundant_overflow_context<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.is(Kind::CheckedExpression) {
        return;
    }
    let keyword = node.first_leaf();
    if !matches!(keyword.text(), "checked" | "unchecked") {
        return;
    }
    let Some(inner) = node.named().next() else { return };
    if !inner.is(Kind::InvocationExpression) || overflow_sensitive(inner) {
        return;
    }
    let Some(m) = ctx.model.call(inner) else { return };
    if !m.type_params.is_empty() || m.is_extension() {
        return;
    }
    ctx.report_fix(
        "RedundantOverflowCheckingContext",
        keyword,
        "The overflow checking context does not affect the code inside it",
        Safety::Safe,
        vec![replace(node, inner.text())],
    );
}

fn useless_binary_op<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "+" | "-") {
        return;
    }
    let (Some(left), Some(right), Some(op)) = (node.left(), node.right(), node.operator()) else { return };
    if zero_value_expression(ctx, right) {
        ctx.report("UselessBinaryOperation", op.start()..right.end(), "Adding or subtracting zero is useless");
    } else if zero_value_expression(ctx, left) {
        ctx.report("UselessBinaryOperation", left.start()..op.end(), "Adding or subtracting zero is useless");
    }
}

fn interpolated_not_formattable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    for hole in node.children().filter(|c| c.is(Kind::Interpolation)) {
        let Some(format) = hole.find(Kind::InterpolationFormat) else { continue };
        let Some(expr) = hole.expr() else { continue };
        let ty = ctx.model.ty(expr);
        if !ty.is_known() || ty.is_type_param() || ty.has_error() || ty.nullable_underlying().is_some() {
            continue;
        }
        let Some(def) = ty.def() else { continue };
        if !(def.is_sealed() || ty.is_value_type()) || def.is_interface() || def.is_delegate() {
            continue;
        }
        let formattable = ty.is_named("System", "IFormattable", 0) || ctx.project.all_interfaces(ty).iter().any(|i| i.is_named("System", "IFormattable", 0));
        if !formattable {
            ctx.report("InterpolatedStringExpressionIsNotIFormattable", format.range(), format!("`{}` does not implement `IFormattable`", def.name));
        }
    }
}

fn required_not_initialized<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Constructor || !method_has_attr_node(node, "SetsRequiredMembers") {
        return;
    }
    let required: Vec<_> = m.container.members().all.iter().filter(|x| x.flags.has(Flags::REQUIRED)).copied().collect();
    if required.is_empty() {
        return;
    }
    let body = node.body();
    for req in required {
        let assigned = body.is_some_and(|b| b.walk().any(|n| ctx.model.sym(n) == Sym::Member(req) && n.is(Kind::Identifier) && access_of(n) != Use::Read));
        if !assigned {
            if let Some(name) = node.name() {
                ctx.report("NotNullOrRequiredMemberIsNotInitialized", name, format!("Required member `{}` is not initialized in every path", req.name));
            }
            return;
        }
    }
}

fn method_has_attr_node<'a>(node: Node<'a>, simple: &str) -> bool {
    node.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| a.name().is_some_and(|n| attribute_simple(n) == simple))
}

fn not_resolved_in_text<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if attribute_simple(name) != "CallerArgumentExpression" {
        return;
    }
    let Some(lit) = node.args().next().and_then(Node::expr).filter(|e| e.is(Kind::StringLiteral)) else { return };
    let text = lit.text();
    if text.len() < 2 || !text.starts_with('"') || !text.ends_with('"') {
        return;
    }
    let target = &text[1..text.len() - 1];
    if target.is_empty() || target.contains(['\\', '"']) {
        return;
    }
    let Some(owner) = node.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::LocalFunctionStatement)) else { return };
    let resolved = owner.params().any(|p| p.name().is_some_and(|n| n.text() == target));
    if resolved {
        return;
    }
    let edits = owner.params().next().and_then(|p| p.name()).map(|p| vec![replace(lit, format!("\"{}\"", p.text()))]).unwrap_or_default();
    ctx.report_fix("NotResolvedInText", lit.start() + 1..lit.end() - 1, format!("Cannot resolve symbol `{target}`"), Safety::Suggestion, edits);
}

/// Member<'a> names in a `DebuggerDisplay` format string that are simple enough to resolve.
fn debugger_display_names(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'{' {
            i += 1;
            continue;
        }
        if bytes.get(i + 1) == Some(&b'{') {
            i += 2;
            continue;
        }
        let Some(close) = text[i + 1..].find('}').map(|n| i + 1 + n) else { break };
        let hole = &text[i + 1..close];
        let expr = hole.split([',', ':']).next().unwrap_or("").trim();
        let expr = expr.strip_prefix("this.").unwrap_or(expr);
        let name_end = expr.bytes().enumerate().find_map(|(i, b)| (i > 0 && !(b == b'_' || b.is_ascii_alphanumeric())).then_some(i)).unwrap_or(expr.len());
        if name_end > 0 {
            let name = &expr[..name_end];
            let first = name.as_bytes()[0];
            let rest = expr[name_end..].trim();
            let simple_call = rest.starts_with('(') && rest.ends_with(')') && !rest[1..rest.len() - 1].contains(['(', ')']);
            if (first == b'_' || first.is_ascii_alphabetic()) && (rest.is_empty() || simple_call) {
                out.push(name);
            }
        }
        i = close + 1;
    }
    out
}

fn debugger_display_text<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if attribute_simple(name) != "DebuggerDisplay" {
        return;
    }
    let Some(owner) = node.parent().and_then(Node::parent).filter(|o| o.kind().is_type_declaration()) else { return };
    let Some(t) = ctx.model.type_at(owner) else { return };
    let Some(lit) = node.args().next().and_then(Node::expr).filter(|e| e.kind().is_string_literal()) else { return };
    let Some(text) = ctx.model.constant(lit).and_then(Const::as_str) else { return };
    let ty = t.self_ty();
    for name in debugger_display_names(text) {
        let found = ctx.project.lookup(ty, name);
        if found.is_empty() {
            continue;
        }
        if found.len() > 1 {
            ctx.report("MultipleResolveCandidatesInText", lit, format!("`{name}` resolves to {} members", found.len()));
            continue;
        }
        let member = found[0].member;
        if member.is_static() {
            ctx.report("StaticProblemInText", lit, format!("`{name}` is static, but an instance member is expected here"));
        } else if member.access.min(member.container.effective_access()) == Access::Private && member.container != t {
            ctx.report("AccessRightsInText", lit, format!("`{name}` is not accessible from here"));
        }
    }
}

fn is_gettype_call<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    if !node.is(Kind::InvocationExpression) || node.args().next().is_some() {
        return false;
    }
    let Some(m) = ctx.model.call(node) else { return false };
    if m.name != "GetType" || m.container.namespace != "System" || m.container.name != "Object" || !m.params.is_empty() {
        return false;
    }
    let Some(callee) = node.expr() else { return false };
    if callee.is(Kind::MemberAccessExpression) {
        callee.name().is_some_and(|n| n.text() == "GetType")
    } else {
        callee.is(Kind::Identifier) && callee.text() == "GetType"
    }
}

fn operator_is_can_be_used<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let matches = (left.is(Kind::TypeofExpression) && is_gettype_call(ctx, right)) || (right.is(Kind::TypeofExpression) && is_gettype_call(ctx, left));
    if matches {
        let (ty, call) = if left.is(Kind::TypeofExpression) { (left, right) } else { (right, left) };
        // `is` tests assignability, so it matches `GetType() == typeof(T)` only for sealed or value types.
        let target = ty.ty().or_else(|| ty.first_named()).map(|n| ctx.model.ty(n));
        if !target.and_then(|t| t.def()).is_some_and(|d| d.is_sealed() || d.is_value_type()) {
            return;
        }
        let object = call.expr().and_then(Node::expr);
        let not = if node.op() == "!=" { "not " } else { "" };
        let named = ty.ty().or_else(|| ty.first_named()).filter(|_| not.is_empty() || ctx.project.info.lang_version.at_least(9));
        let edits = object.zip(named).map(|(o, t)| replace_operation(node, &format!("{} is {not}{}", o.text(), t.text()))).into_iter().collect();
        ctx.report_fix("OperatorIsCanBeUsed", node.range(), "The `is` operator expresses this type check more directly", Safety::Suggestion, edits);
    }
}

fn redundant_nullness_attribute<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.nullable_at(ctx.file, node.start()).annotations {
        return;
    }
    let ty = match node.kind() {
        Kind::Parameter => ctx.model.declared(node).map(|l| l.ty),
        Kind::PropertyDeclaration => ctx.model.member_at(node).map(|m| m.ty),
        _ => None,
    };
    let Some(ty) = ty else { return };
    if !ty.is_known() || !ty.is_reference_type() || ty.is_type_param() || ty.nullable_underlying().is_some() {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        let redundant = list.find_all(Kind::Attribute).any(|a| {
            a.name().is_some_and(|n| match attribute_simple(n) {
                "NotNull" => ty.ann == Ann::NotNull,
                "CanBeNull" => ty.ann == Ann::Nullable,
                _ => false,
            })
        });
        if redundant {
            let same = |a: &Node<'a>| a.name().is_some_and(|n| matches!(attribute_simple(n), "NotNull" | "CanBeNull"));
            let edits = list.find_all(Kind::Attribute).find(same).map(without_attribute).into_iter().collect();
            let message = "The nullability attribute repeats the declared type";
            ctx.report_fix("RedundantNullnessAttributeWithNullableReferenceTypes", list.range(), message, Safety::Safe, edits);
        }
    }
}

fn pure_method<'a>(m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    if m.ty.is_void() {
        return false;
    }
    if m.attributes().iter().any(|a| a.ty.def().is_some_and(|d| d.name == "PureAttribute")) {
        return true;
    }
    if !m.is_static() && matches!((m.name, m.params.len()), ("ToString" | "GetHashCode", 0) | ("Equals", 1)) {
        return true;
    }
    match (m.container.namespace, m.container.name) {
        ("System", "Math" | "String") | ("System.Linq", "Enumerable") => true,
        ("System", "Array") => m.name == "Empty",
        ("System.Collections.Generic", _) => matches!(m.name, "Contains" | "ContainsKey" | "ContainsValue" | "IndexOf"),
        _ => false,
    }
}

fn pure_return_unused<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.parent().is_some_and(|p| p.is(Kind::ExpressionStatement)) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    if !pure_method(m) {
        return;
    }
    let Some(callee) = node.expr() else { return };
    let at = if callee.is(Kind::MemberAccessExpression) {
        let Some(n) = callee.name() else { return };
        n
    } else if callee.is_any(&[Kind::Identifier, Kind::GenericName]) {
        callee
    } else {
        return;
    };
    let edits = node.parent().filter(|s| s.parent().is_some_and(|p| p.is(Kind::Block))).map_or(vec![], |s| vec![delete(whole_lines(s))]);
    ctx.report_fix("ReturnValueOfPureMethodIsNotUsed", at, "The pure method's result is discarded", Safety::Suggestion, edits);
}

fn field_compiler_warnings<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.attributes().len() != field.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).count()
        || m.attributes().iter().any(|a| a.ty.def().is_none_or(|d| d.name != "ThreadStaticAttribute"))
    {
        return;
    }
    if m.kind != MemberKind::Field
        || m.access != Access::Private
        || m.container.flags.any(Flags::PARTIAL | Flags::EXTERN)
        || m.container.attribute("InlineArrayAttribute").is_some()
    {
        return;
    }
    let mut referenced = false;
    let mut read = false;
    let mut write = false;
    // The compiler only mentions unread fields when every assigned value is a constant.
    let constant = |e: Node<'a>| ctx.model.constant(e).is_some();
    let mut constants = node.child(Field::Value).is_none_or(constant);
    for (n, i) in ctx.model.nodes() {
        if i.sym != Sym::Member(m) || !n.is(Kind::Identifier) || field.contains(n) {
            continue;
        }
        referenced = true;
        let mut access_node = n;
        while let Some(parent) = access_node.parent().filter(|p| {
            matches!(p.kind(), Kind::MemberAccessExpression | Kind::ElementAccessExpression | Kind::ParenthesizedExpression) && p.expr() == Some(access_node)
        }) {
            access_node = parent;
        }
        match access_of(access_node) {
            Use::Read => read = true,
            Use::Write => {
                write = true;
                constants &= access_node.parent().filter(|p| p.is(Kind::AssignmentExpression)).and_then(Node::right).is_some_and(constant);
            }
            Use::ReadWrite | Use::Ref => {
                read = true;
                write = true;
            }
        }
    }
    let assigned = write || node.child(Field::Value).is_some();
    let id = if read && assigned {
        return;
    } else if !referenced && !assigned {
        "UnusedField.Compiler"
    } else if read && !assigned {
        // `UnassignedReadonlyField.Compiler`.
        if field.has_modifier("readonly") {
            return;
        }
        "UnassignedField.Compiler"
    } else if constants {
        "NotAccessedField.Compiler"
    } else {
        return;
    };
    let Some(name) = node.name() else { return };
    let msg = match id {
        "UnusedField.Compiler" => format!("Field `{}` is never used", m.name),
        "UnassignedField.Compiler" => format!("Field `{}` is never assigned", m.name),
        _ => format!("Field `{}` is assigned but never read", m.name),
    };
    let edits = if id == "UnusedField.Compiler" {
        cslint_rules_base::edits::without_field(ctx, node)
    } else {
        // `= default` would only state the obvious; `RedundantDefaultMemberInitializer` removes it.
        vec![]
    };
    ctx.report_fix(id, name, msg, Safety::Safe, edits);
}

fn constant_condition_true<'a>(ctx: &Ctx<'a, '_>, condition: Option<Node<'a>>) -> bool {
    condition.is_some_and(|c| ctx.model.constant(c).is_some_and(|k| matches!(k, cslint_lint::semantic::symbol::Const::Bool(true))))
}

fn loop_exits<'a>(node: Node<'a>) -> bool {
    node.body().is_some_and(|body| {
        body.walk_same_function().any(|n| {
            if n.is_any(&[Kind::ReturnStatement, Kind::ThrowStatement, Kind::GotoStatement]) {
                return true;
            }
            if n.is(Kind::BreakStatement) {
                return n.ancestors().find(|a| a.kind().is_loop() || a.is(Kind::SwitchStatement)) == Some(node);
            }
            if n.is(Kind::YieldStatement) && n.has(Kind::KwBreak) {
                return true;
            }
            false
        })
    })
}

fn infinite_loop<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    match node.kind() {
        Kind::WhileStatement | Kind::ForStatement => {
            let condition = node.condition();
            let forever = match node.kind() {
                Kind::WhileStatement => constant_condition_true(ctx, condition),
                _ => condition.is_none() || constant_condition_true(ctx, condition),
            };
            forever && !loop_exits(node)
        }
        Kind::DoStatement => constant_condition_true(ctx, node.condition()) && !loop_exits(node),
        _ => false,
    }
}

fn body_infinite_loop<'a>(ctx: &Ctx<'a, '_>, body: Node<'a>) -> bool {
    if !body.is(Kind::Block) {
        return false;
    }
    let stmts: Vec<Node<'a>> = body.named().filter(|s| !s.is(Kind::LocalFunctionStatement)).collect();
    let Some(last) = stmts.last() else { return false };
    let earlier_exit = stmts[..stmts.len() - 1].iter().any(|s| {
        matches!(
            s.kind(),
            Kind::ReturnStatement
                | Kind::ThrowStatement
                | Kind::IfStatement
                | Kind::SwitchStatement
                | Kind::TryStatement
                | Kind::ForStatement
                | Kind::ForeachStatement
                | Kind::WhileStatement
                | Kind::DoStatement
                | Kind::GotoStatement
        )
    });
    !earlier_exit && infinite_loop(ctx, *last)
}

fn method_never_returns<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return };
    if !body_infinite_loop(ctx, body) {
        return;
    }
    let at = body.end().saturating_sub(1)..body.end();
    if m.flags.has(Flags::ITERATOR) {
        if !body.walk().any(|n| n.is(Kind::YieldStatement) && n.has(Kind::KwBreak)) {
            ctx.report("IteratorNeverReturns", at, "The iterator never completes");
        }
    } else {
        ctx.report("FunctionNeverReturns", at, "The function never returns");
    }
}

fn same_member_sig<'a>(a: cslint_lint::semantic::symbol::MemberRef<'a>, b: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    a.kind == b.kind
        && a.name == b.name
        && a.type_params.len() == b.type_params.len()
        && a.params.len() == b.params.len()
        && a.params.iter().zip(b.params.iter()).all(|(x, y)| x.ty.same(y.ty))
}

fn interface_member_ambiguity<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|t| t.is_interface()) else { return };
    let bases: Vec<cslint_lint::semantic::symbol::TypeRef<'a>> =
        ctx.project.all_interfaces(t.self_ty()).into_iter().filter_map(cslint_lint::semantic::ty::Ty::def).filter(|d| *d != t).collect();
    if bases.len() < 2 {
        return;
    }
    let own = |d: cslint_lint::semantic::symbol::TypeRef<'a>| -> Vec<cslint_lint::semantic::symbol::MemberRef<'a>> {
        d.members().all.iter().copied().filter(|m| m.container == d).collect()
    };
    let derived_from = |a: cslint_lint::semantic::symbol::TypeRef<'a>, b: cslint_lint::semantic::symbol::TypeRef<'a>| -> bool {
        a != b && ctx.project.all_interfaces(a.self_ty()).iter().any(|i| i.def() == Some(b))
    };
    let mut conflict: Option<cslint_lint::semantic::symbol::MemberRef<'a>> = None;
    'outer: for (i, a) in bases.iter().enumerate() {
        for b in bases.iter().skip(i + 1) {
            if derived_from(*a, *b) || derived_from(*b, *a) {
                continue;
            }
            for ma in own(*a) {
                for mb in own(*b) {
                    if same_member_sig(ma, mb) {
                        conflict = Some(ma);
                        break 'outer;
                    }
                }
            }
        }
    }
    if let Some(member) = conflict {
        if own(t).iter().any(|m| same_member_sig(m, member)) {
            return;
        }
        if let Some(decl) = node.name() {
            let edits = member
                .decl
                .filter(|d| std::ptr::eq(d.file(), ctx.file))
                .and_then(|d| {
                    let close = node.last_leaf();
                    if close.text() != "}" {
                        return None;
                    }
                    Some(vec![insert(close.start(), format!("new {} ", d.text()))])
                })
                .unwrap_or_default();
            ctx.report_fix(
                "PossibleInterfaceMemberAmbiguity",
                decl,
                format!("`{}` is inherited ambiguously through two base interfaces", member.name),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

fn use_nullable_syntax<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.nullable_at(ctx.file, node.start()).annotations {
        return;
    }
    let ty = match node.kind() {
        Kind::Parameter => ctx.model.declared(node).map(|l| l.ty),
        Kind::PropertyDeclaration => ctx.model.member_at(node).map(|m| m.ty),
        _ => None,
    };
    let Some(ty) = ty else { return };
    if !ty.is_known() || !ty.is_reference_type() || ty.is_type_param() || ty.nullable_underlying().is_some() {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            let simple = attribute_simple(name);
            let conflict = match simple {
                "NotNull" => ty.ann == Ann::Nullable,
                "CanBeNull" => ty.ann == Ann::NotNull,
                _ => false,
            };
            if !conflict {
                continue;
            }
            let text = name.text();
            if text.contains('.') && !text.contains("JetBrains.Annotations.") && !text.contains("System.Diagnostics.CodeAnalysis.") {
                continue;
            }
            let edits = vec![cslint_rules_base::edits::without_attribute(a)];
            let message = "The nullability attribute conflicts with the nullable annotation";
            ctx.report_fix("UseNullableReferenceTypesAnnotationSyntax", name, message, Safety::Suggestion, edits);
        }
    }
}

fn variable_length_hex<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    let bytes = text.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'"' {
        return;
    }
    let end = bytes.len() - 1;
    let mut i = 1;
    while i + 1 < end {
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        if bytes[i + 1] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i + 1] != b'x' {
            i += 2;
            continue;
        }
        let start_digits = i + 2;
        let mut j = start_digits;
        while j < end && j < start_digits + 4 && bytes[j].is_ascii_hexdigit() {
            j += 1;
        }
        if j > start_digits && j < end && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
            let start = node.start() + i as u32;
            let finish = node.start() + (j + 1) as u32;
            ctx.report_fix(
                "VariableLengthStringHexEscapeSequence",
                start..finish,
                "Avoid mixing variable-length hex escapes with following text",
                Safety::Safe,
                vec![Edit { range: start..finish - 1, text: format!("\\u{:0>4}", &text[start_digits..j]) }],
            );
            i = j + 1;
        } else {
            i = j.max(i + 2);
        }
    }
}

fn base_member_has_params<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Method || m.params.is_empty() {
        return;
    }
    let Some(base) = ctx.project.overridden(m) else { return };
    if !base.member.params.last().is_some_and(|p| p.is_params()) || m.params.last().is_some_and(|p| p.is_params()) {
        return;
    }
    let Some(parameter) = m.params.last().and_then(|p| p.decl) else { return };
    let Some(last) = parameter.name() else { return };
    let at = parameter.ty().map_or(last.start(), Node::start);
    let edits = vec![insert(at, "params ")];
    ctx.report_fix("BaseMemberHasParams", last, "The base member declares the last parameter with `params`", Safety::Safe, edits);
}

fn class_cannot_be_instantiated<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if !t.is_class() || t.is_static() || t.is_abstract() || t.is_record() {
        return;
    }
    let ctors: Vec<_> = t.members().all.iter().filter(|m| m.kind == MemberKind::Constructor).collect();
    if ctors.is_empty() || !ctors.iter().all(|m| m.access == Access::Private) {
        return;
    }
    if let Some(name) = node.name() {
        // A class that creates itself, like a singleton, hides its constructor on purpose.
        let creates = |n: Node<'a>| n.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]) && ctx.model.ty(n).def() == Some(t);
        let closed = node.walk().any(creates);
        let edits = ctors
            .iter()
            .find(|m| m.params.is_empty() && !closed)
            .and_then(|m| m.decl)
            .filter(|d| std::ptr::eq(d.file(), ctx.file))
            .map(|ctor| {
                if let Some(modifier) = ctor.modifiers().find(|m| m.text() == "private") {
                    vec![replace(modifier, "public")]
                } else if let Some(ctor_name) = ctor.name() {
                    vec![insert(ctor_name.start(), "public ")]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default();
        ctx.report_fix("ClassCannotBeInstantiated", name, format!("Class `{}` has only private constructors", t.name), Safety::Suggestion, edits);
    }
}

fn non_null_expr<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let expr = expr.unparen();
    if expr.kind().is_literal() {
        return !expr.is(Kind::NullLiteral);
    }
    if expr.is(Kind::InterpolatedStringExpression) {
        return true;
    }
    if expr.is(Kind::ConditionalExpression) {
        return expr.child(Field::Consequence).is_some_and(|e| non_null_expr(ctx, e)) && expr.child(Field::Alternative).is_some_and(|e| non_null_expr(ctx, e));
    }
    if matches!(
        expr.kind(),
        Kind::ObjectCreationExpression
            | Kind::ImplicitObjectCreationExpression
            | Kind::ArrayCreationExpression
            | Kind::AnonymousObjectCreationExpression
            | Kind::TypeofExpression
    ) {
        return true;
    }
    if expr.is(Kind::Identifier) {
        if let Some(local) = ctx.model.local(expr).filter(|l| l.kind == LocalKind::Local) {
            if let Some(value) = local.decl.child(Field::Value) {
                let written = ctx
                    .model
                    .nodes()
                    .any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !local.decl.contains(n) && access_of(n) != Use::Read);
                if !written && non_null_expr(ctx, value) {
                    return true;
                }
            }
        }
    }
    let ty = ctx.model.ty(expr);
    if ty.is_type_param() {
        let source = expr.unparen();
        let ok = match source.kind() {
            Kind::Identifier => ctx.model.local(source).is_some_and(|l| l.kind != LocalKind::Deconstruction),
            Kind::ElementAccessExpression => source.expr().is_some_and(|receiver| {
                let t = ctx.model.ty(receiver);
                !t.def().is_some_and(|d| d.attribute("InlineArrayAttribute").is_some())
                    && (t.element().is_some()
                        || t.def().is_some_and(|d| {
                            d.namespace == "System" && matches!(d.name, "Span" | "ReadOnlySpan" | "ArraySegment")
                                || d.namespace == "System.Collections.Generic" && matches!(d.name, "List" | "IList" | "IReadOnlyList")
                        }))
            }),
            _ => false,
        };
        if !ok {
            return false;
        }
    }
    ty.is_known() && !ty.has_error() && ty.nullable_underlying().is_none() && (ty.ann == Ann::NotNull || ty.is_value_type())
}

fn return_type_not_nullable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if !m.ty.is_reference_type() || m.ty.is_type_param() || m.ty.ann != Ann::Nullable || m.ty.nullable_underlying().is_some() {
        return;
    }
    let Some(body) = node.body() else { return };
    let all_nonnull = if body.is(Kind::ArrowExpressionClause) {
        body.expr().is_some_and(|e| non_null_expr(ctx, e))
    } else if body.is(Kind::Block) {
        let returns: Vec<Node<'a>> = body.walk_same_function().filter(|n| n.is(Kind::ReturnStatement)).collect();
        !returns.is_empty() && returns.iter().all(|r| r.expr().is_some_and(|e| non_null_expr(ctx, e)))
    } else {
        false
    };
    if !all_nonnull {
        return;
    }
    let inherited_nullable = ctx.project.overridden(m).is_some_and(|f| f.member.ty.ann == Ann::Nullable || member_jb_nullness(f.member) == Some(false))
        || ctx.project.implemented(m).iter().any(|f| f.member.ty.ann == Ann::Nullable || member_jb_nullness(f.member) == Some(false));
    if inherited_nullable {
        return;
    }
    let Some(ty_node) = node.ty() else { return };
    let text = ty_node.text();
    if let Some(idx) = text.rfind('?') {
        let start = ty_node.start() + idx as u32;
        ctx.report_fix(
            "ReturnTypeCanBeNotNullable",
            start..start + 1,
            format!("The return type of `{}` can be non-nullable", m.name),
            Safety::Safe,
            vec![delete(start..start + 1)],
        );
    }
}

fn variable_not_nullable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(var_decl) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)) else { return };
    if !var_decl.parent().is_some_and(|s| s.is(Kind::LocalDeclarationStatement)) {
        return;
    }
    let Some(local) = ctx.model.declared(node).filter(|l| l.kind == LocalKind::Local) else { return };
    if !(local.ty.is_reference_type() || local.ty.is_type_param()) || local.ty.ann != Ann::Nullable || local.ty.nullable_underlying().is_some() {
        return;
    }
    let Some(init) = node.child(Field::Value) else { return };
    if !non_null_expr(ctx, init) {
        return;
    }
    let written = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !node.contains(n) && access_of(n) != Use::Read);
    if written {
        return;
    }
    let Some(ty_node) = var_decl.ty() else { return };
    let text = ty_node.text();
    if let Some(idx) = text.rfind('?') {
        let start = ty_node.start() + idx as u32;
        ctx.report_fix(
            "VariableCanBeNotNullable",
            start..start + 1,
            format!("Variable `{}` can be declared as non-nullable", local.name),
            Safety::Safe,
            vec![delete(start..start + 1)],
        );
    }
}

fn has_custom_struct_equality<'a>(t: cslint_lint::semantic::symbol::TypeRef<'a>) -> bool {
    t.members().all.iter().any(|m| {
        m.container == t
            && ((m.kind == MemberKind::Method && m.is_override() && matches!(m.name, "Equals" | "GetHashCode"))
                || matches!(m.name, "op_Equality" | "op_Inequality"))
    })
}

fn implements_iequatable<'a>(ctx: &Ctx<'a, '_>, t: cslint_lint::semantic::symbol::TypeRef<'a>) -> bool {
    ctx.project.all_interfaces(t.self_ty()).iter().any(|i| i.def().is_some_and(|d| d.namespace == "System" && d.name == "IEquatable" && d.arity == 1))
}

fn struct_lacks_iequatable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if !t.is_struct() || !has_custom_struct_equality(t) || implements_iequatable(ctx, t) {
        return;
    }
    if let Some(name) = node.name() {
        let id = format!("StructLacksIEquatable.{}", suffix(t.access));
        ctx.report(&id, name, format!("`{}` has custom equality but does not implement `IEquatable<{}>`", t.name, t.name));
    }
}

fn uses_default_equality<'a>(ctx: &Ctx<'a, '_>, t: cslint_lint::semantic::symbol::TypeRef<'a>) -> bool {
    for (n, info) in ctx.model.nodes() {
        if !n.is(Kind::InvocationExpression) {
            continue;
        }
        let Sym::Member(m) = info.sym else { continue };
        if m.kind != MemberKind::Method
            || !matches!(m.name, "Equals" | "GetHashCode")
            || m.container.namespace != "System"
            || !matches!(m.container.name, "Object" | "ValueType")
        {
            continue;
        }
        let Some(receiver) = n.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.expr()) else { continue };
        if ctx.model.ty(receiver).def() == Some(t) {
            return true;
        }
    }
    false
}

fn default_equality_used<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if !t.is_struct() || has_custom_struct_equality(t) || implements_iequatable(ctx, t) {
        return;
    }
    if !uses_default_equality(ctx, t) {
        return;
    }
    if let Some(name) = node.name() {
        let id = format!("DefaultStructEqualityIsUsed.{}", suffix(t.access));
        ctx.report(&id, name, format!("`{}` uses default runtime equality", t.name));
    }
}

fn merge_nested_patterns<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let nested = node.ancestors().find(|a| a.is(Kind::Subpattern)).is_some_and(|s| s.name().is_some());
    if nested && node.find_all(Kind::Subpattern).next().is_some() {
        let edits = node
            .ancestors()
            .find(|a| a.is(Kind::Subpattern))
            .filter(|_| ctx.project.info.lang_version.at_least(10))
            .map_or(vec![], cslint_rules_base::edits::dotted_pattern);
        ctx.report_fix(
            "MergeNestedPropertyPatterns",
            node.start()..node.start() + 1,
            "Merge the nested property pattern into a dotted name",
            Safety::Safe,
            edits,
        );
    }
}

fn attribute_parentheses<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(args) = node.child(Field::Arguments).filter(|a| a.named().next().is_none()) else { return };
    ctx.report_fix(
        "RedundantAttributeParentheses",
        args.range(),
        "Parentheses are not needed for an attribute without arguments",
        Safety::Safe,
        vec![Edit { range: args.range(), text: String::new() }],
    );
}

fn attribute_usage_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.name().is_some_and(|n| attribute_simple(n) == "AttributeUsage") {
        return;
    }
    let targets = node
        .args()
        .find(|a| a.name().is_none())
        .and_then(|a| a.expr())
        .and_then(|e| ctx.model.constant(e))
        .and_then(cslint_lint::semantic::symbol::Const::as_int);
    for arg in node.args() {
        let Some(arg_name) = arg.name() else { continue };
        let Some(expr) = arg.expr() else { continue };
        let value = ctx.model.constant(expr);
        let redundant = match (arg_name.text(), value) {
            ("AllowMultiple", Some(cslint_lint::semantic::symbol::Const::Bool(false)))
            | ("Inherited", Some(cslint_lint::semantic::symbol::Const::Bool(true))) => true,
            // Inherited only matters for classes and methods.
            ("Inherited", Some(cslint_lint::semantic::symbol::Const::Bool(false))) => targets.is_some_and(|t| t & (4 | 64) == 0),
            _ => false,
        };
        if redundant {
            ctx.report_fix(
                "RedundantAttributeUsageProperty",
                arg.range(),
                format!("`{}` repeats the default value", arg_name.text()),
                Safety::Safe,
                vec![without_element(arg)],
            );
        }
    }
}

fn query_ascending<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    for ordering in node.children().filter(|c| c.is(Kind::Ordering)) {
        let Some(expr) = ordering.expr() else { continue };
        let tail = &ctx.file.text[expr.end() as usize..ordering.end() as usize];
        if let Some(offset) = find_word(tail, "ascending") {
            let start = expr.end() + offset as u32;
            let range = start..start + "ascending".len() as u32;
            ctx.report_fix(
                "RedundantQueryOrderByAscendingKeyword",
                range.clone(),
                "`ascending` is the default order",
                Safety::Safe,
                vec![Edit { range, text: String::new() }],
            );
        }
    }
}

fn slice_range_indexer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Slice" || m.container.namespace != "System" || !matches!(m.container.name, "Span" | "ReadOnlySpan" | "Memory" | "ReadOnlyMemory") {
        return;
    }
    if node.args().count() != 1 {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.name()) else { return };
    let used = !node.parent().is_some_and(|p| p.is(Kind::ExpressionStatement));
    let parts = node.expr().and_then(Node::expr).filter(|_| used).zip(node.args().next().and_then(Node::expr));
    let edits = parts
        .filter(|_| ctx.project.has_type("System.Range"))
        .map(|(on, from)| Edit { range: on.end()..node.end(), text: format!("[{}..]", receiver(from)) })
        .into_iter()
        .collect();
    ctx.report_fix("ReplaceSliceWithRangeIndexer", callee, "Use a range indexer instead of `Slice(start)`", Safety::Safe, edits);
}

fn use_discard_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(var_decl) = node.find(Kind::VariableDeclaration) else { return };
    let declarators: Vec<Node<'a>> = var_decl.find_all(Kind::VariableDeclarator).collect();
    let [declarator] = declarators.as_slice() else { return };
    let Some(name) = declarator.name() else { return };
    let Some(local) = ctx.model.declared(*declarator).filter(|l| l.kind == LocalKind::Local) else { return };
    // Other names may document the value; these say that nobody wants it.
    if declarator.child(Field::Value).is_none() || !matches!(local.name, "unused" | "_") || !var_decl.ty().is_some_and(|t| t.is(Kind::ImplicitType)) {
        return;
    }
    let used = ctx.model.nodes().any(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !node.contains(n));
    if used {
        return;
    }
    let taken = ctx.model.locals().any(|l| l != local && l.name == "_");
    let edits = if taken || node.has(Kind::KwUsing) { vec![] } else { vec![Edit { range: node.start()..name.end(), text: "_".into() }] };
    ctx.report_fix("UseDiscardAssignment", node.start()..name.end(), "Assign to a discard since the value is not read", Safety::Safe, edits);
}

fn use_empty_types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node.ty() else { return };
    let ranks: Vec<Node<'a>> = ty.find_all(Kind::ArrayRankSpecifier).collect();
    let [rank] = ranks[..] else { return };
    if rank.has(Kind::Comma) {
        return;
    }
    let zero = rank.first_named().and_then(|size| ctx.model.constant(size)).and_then(cslint_lint::semantic::symbol::Const::as_int) == Some(0);
    let is_type = ctx.model.ty(node).element().is_some_and(|e| e.is(Special::Type) || e.is_named("System", "Type", 0));
    if zero && is_type {
        let base = ty.text().split('[').next().unwrap_or(ty.text()).trim().trim_end_matches('?');
        let edits = if base.is_empty() { Vec::new() } else { vec![Edit { range: node.range(), text: format!("{base}.EmptyTypes") }] };
        ctx.report_fix("UseEmptyTypesField", node.range(), "Use `Type.EmptyTypes` for an empty `Type` array", Safety::Safe, edits);
    }
}

fn use_utf8_literal<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "GetBytes" || m.container.namespace != "System.Text" || m.container.name != "Encoding" {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [arg] = args.as_slice() else { return };
    if !arg.is(Kind::StringLiteral) {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let utf8 = callee.expr().and_then(|r| if r.is(Kind::MemberAccessExpression) { r.name() } else { None }).is_some_and(|n| n.text() == "UTF8");
    if utf8 {
        let edits = if ctx.project.info.lang_version.at_least(11) && !ctx.in_expression_tree(node) {
            vec![replace(node, format!("{}u8.ToArray()", arg.text()))]
        } else {
            vec![]
        };
        ctx.report_fix("UseUtf8StringLiteral", callee.range(), "Encode the string as a UTF-8 literal instead", Safety::Safe, edits);
    }
}

/// `x.F(y)` for `F(x, y)`, unless `x` has a member of its own with that name.
fn as_extension<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>, name: Node<'a>) -> Vec<Edit> {
    let args: Vec<Node<'a>> = node.args().collect();
    let (Some(first), Some(param)) = (args.first().copied(), m.params.first()) else { return vec![] };
    let Some(on) = first.expr().filter(|_| args.iter().all(|a| a.name().is_none()) && first.modifiers().next().is_none()) else { return vec![] };
    let ty = ctx.model.ty(on);
    let loose = on.kind().is_literal() || on.kind().is_lambda() || on.is_any(&[Kind::NullLiteral, Kind::DefaultExpression, Kind::CollectionExpression]);
    let fits = ty.is_known() && !ty.has_error() && (ty.same(param.ty) || m.type_params.is_empty() && ctx.project.implicit_reference(ty, param.ty));
    let plain = node.expr().is_some_and(|c| c.start() == name.start() || c.is(Kind::MemberAccessExpression));
    if loose || !fits || !plain || !ctx.project.lookup(ty, m.name).is_empty() || cslint_rules_base::extensions::contested(ctx, node, ty, m) {
        return vec![];
    }
    let rest = args.get(1).map_or(first.end(), |a| a.start());
    vec![Edit { range: node.start()..rest, text: format!("{}.{}(", receiver(on), name.text()) }]
}

fn invoke_extension_same_class<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !m.flags.has(Flags::EXTENSION) || ctx.model.enclosing_type(node) != Some(m.container) {
        return;
    }
    let Some(callee) = node.expr() else { return };
    let at = if callee.is(Kind::MemberAccessExpression) {
        let via_type = callee
            .expr()
            .is_some_and(|r| matches!(ctx.model.sym(r), Sym::Type(t) if t == m.container) || r.is(Kind::Identifier) && r.text() == m.container.name);
        if !via_type {
            return;
        }
        let Some(n) = callee.name() else { return };
        n
    } else if callee.is_any(&[Kind::Identifier, Kind::GenericName]) {
        callee
    } else {
        return;
    };
    let edits = as_extension(ctx, node, m, at);
    ctx.report_fix("InvokeAsExtensionMemberFromSameClass", at, "Call the extension method as an instance method", Safety::Safe, edits);
}

fn ternary_to_switch<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.child(Field::Alternative).is_some_and(|a| a.is(Kind::ConditionalExpression)) {
        return;
    }
    let mut conditions = 0usize;
    let mut subject: Option<&str> = None;
    let mut cur = Some(node);
    while let Some(c) = cur {
        if !c.is(Kind::ConditionalExpression) {
            break;
        }
        let Some(cond) = c.condition().filter(|c| c.is(Kind::BinaryExpression)) else { return };
        if !matches!(cond.op(), "==" | "!=") {
            return;
        }
        let Some(left) = cond.left() else { return };
        let text = left.unparen().text();
        if let Some(same) = subject {
            if same != text {
                return;
            }
        } else {
            subject = Some(text);
        }
        conditions += 1;
        cur = c.child(Field::Alternative);
    }
    if conditions < 2 {
        return;
    }
    let range = node.find(Kind::Question).map(Node::range).or_else(|| {
        let condition = node.condition()?;
        let consequence = node.child(Field::Consequence)?;
        let slice = &ctx.file.text[condition.end() as usize..consequence.start() as usize];
        slice.find('?').map(|i| condition.end() + i as u32..condition.end() + i as u32 + 1)
    });
    if let Some(range) = range {
        let edits = if ctx.project.info.lang_version.at_least(8) && !ctx.in_expression_tree(node) { switch_expression(ctx, node) } else { vec![] };
        ctx.report_fix(
            "ConvertConditionalTernaryExpressionToSwitchExpression",
            range,
            "Convert this conditional chain to a switch expression",
            Safety::Suggestion,
            edits,
        );
    }
}

/// `x == 1 ? a : x == 2 ? b : c` as a `switch` expression.
fn switch_expression<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Edit> {
    let mut cur = Some(node);
    let Some(first) = node.condition().and_then(Node::left) else { return vec![] };
    let nl = ctx.file.newline();
    let indent = ctx.file.indent_at(node.start());
    let mut arms = String::new();
    while let Some(c) = cur {
        let Some(cond) = c.condition().filter(|c| c.is(Kind::BinaryExpression) && matches!(c.op(), "==" | "!=")) else { break };
        let (Some(left), Some(right), Some(cons)) = (cond.left(), cond.right(), c.child(Field::Consequence)) else { return vec![] };
        if !left.unparen().same_code(first.unparen()) {
            return vec![];
        }
        let not = if cond.op() == "!=" { "not " } else { "" };
        arms += &format!("{indent}    {not}{} => {},{}", right.text(), cslint_rules_base::edits::operand(cons), nl);
        cur = c.child(Field::Alternative);
    }
    let Some(last) = cur else { return vec![] };
    arms += &format!("{indent}    _ => {},{}", cslint_rules_base::edits::operand(last), nl);
    let subject = cslint_rules_base::edits::receiver(first.unparen());
    vec![replace(node, format!("{subject} switch{nl}{indent}{{{nl}{arms}{indent}}}"))]
}

fn duplicated_switch_arms<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let arms: Vec<Node<'a>> = node.children().filter(|c| c.is(Kind::SwitchExpressionArm)).collect();
    let body_text = |arm: &Node<'a>| arm.expr().map(|e| e.text().split_whitespace().collect::<String>());
    for (i, arm) in arms.iter().enumerate() {
        if !arm.expr().is_some_and(|e| e.is_any(&[Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])) {
            continue;
        }
        let Some(body) = body_text(arm) else { continue };
        if body.is_empty() {
            continue;
        }
        let dup = arms[i + 1..].iter().any(|other| body_text(other).as_deref() == Some(body.as_str()));
        if dup {
            if let Some(pattern) = arm.child(Field::Pattern) {
                let next = arms.get(i + 1).filter(|n| body_text(n).as_deref() == Some(body.as_str()));
                let plain = |a: &Node<'a>| {
                    let guarded = a.has(Kind::WhenClause);
                    let all = a.child(Field::Pattern).is_none_or(|p| matches!(p.kind(), Kind::DiscardPattern | Kind::VarPattern) || p.text() == "_");
                    !guarded && !all && a.walk().all(|n| ctx.model.declared(n).is_none())
                };
                let joined = next.filter(|n| plain(arm) && plain(n)).and_then(|n| n.child(Field::Pattern).map(|p| (n, p)));
                let edits = joined.map_or(vec![], |(n, p)| vec![insert(pattern.end(), format!(" or {}", p.text())), delete(arm.end()..n.end())]);
                let message = "This switch arm has the same expression as another arm";
                ctx.report_fix("DuplicatedSwitchExpressionArms", pattern.range(), message, Safety::Safe, edits);
            }
            return;
        }
    }
}

fn switch_enum_default<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(subject) = node.expr() else { return };
    let ty = ctx.model.ty(subject);
    if !ty.is_enum() || ty.is_type_param() {
        return;
    }
    let Some(def) = ty.def().filter(|d| d.attribute("FlagsAttribute").is_none()) else { return };
    let arms: Vec<Node<'a>> = node.children().filter(|c| c.is(Kind::SwitchExpressionArm)).collect();
    let is_default = |arm: &Node<'a>| arm.child(Field::Pattern).is_some_and(|p| p.is(Kind::DiscardPattern) || p.text().trim() == "_");
    let default_throws = arms.iter().any(|arm| is_default(arm) && arm.expr().is_some_and(|b| b.is(Kind::ThrowExpression)));
    if !default_throws {
        return;
    }
    let patterns: Vec<&str> = arms.iter().filter(|a| !is_default(a)).filter_map(|a| a.child(Field::Pattern)).map(Node::text).collect();
    let members: Vec<&'a str> = def.members().all.iter().filter(|m| m.kind == MemberKind::EnumMember).map(|m| m.name).collect();
    if members.is_empty() {
        return;
    }
    let covered = |name: &str| patterns.iter().any(|p| find_word(p, name).is_some());
    let all_covered = members.iter().all(|name| covered(name));
    if all_covered {
        return;
    }
    let range = node.find(Kind::KwSwitch).map(Node::range).or_else(|| {
        let start = subject.end();
        let end = arms.first().map_or(node.end(), |n| n.start());
        let slice = &ctx.file.text[start as usize..end as usize];
        find_word(slice, "switch").map(|i| start + i as u32..start + i as u32 + "switch".len() as u32)
    });
    if let Some(range) = range {
        let missing: Vec<&str> = members.iter().copied().filter(|n| !covered(n)).collect();
        let default_arm = arms.iter().find(|a| is_default(a)).copied();
        let edits = default_arm.map_or(vec![], |d| {
            let Some(throw) = d.expr() else { return vec![] };
            let ty = cslint_rules_base::edits::spell_type(ctx, d, ctx.model.ty(subject));
            let nl = ctx.file.newline();
            let indent = ctx.file.indent_at(d.start());
            let line = ctx.file.line_range(d.line()).start;
            let alone = ctx.file.slice(line..d.start()).trim().is_empty();
            let arm = |n: &str| format!("{ty}.{n} => {}", throw.text());
            if alone {
                let text: String = missing.iter().map(|n| format!("{indent}{},{nl}", arm(n))).collect();
                vec![insert(line, text)]
            } else {
                let text: Vec<String> = missing.iter().map(|n| format!("{}, ", arm(n))).collect();
                vec![insert(d.start(), text.concat())]
            }
        });
        let message = "Some enum members reach the throwing default arm";
        ctx.report_fix("SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault", range, message, Safety::Safe, edits);
    }
}

fn sequence_equal_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "SequenceEqual" || m.container.namespace != "System" || m.container.name != "MemoryExtensions" {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [arg] = args.as_slice() else { return };
    if !arg.is(Kind::StringLiteral) {
        return;
    }
    let Some(receiver) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.expr()) else { return };
    let ty = ctx.model.ty(receiver);
    let char_span =
        (ty.is(Special::Span) || ty.is(Special::ReadOnlySpan)) && ty.args().first().is_some_and(|a| a.is(Special::Char) || a.is_named("System", "Char", 0));
    if !char_span {
        return;
    }
    let edits =
        if ctx.project.info.lang_version.at_least(11) { vec![replace_operation(node, &format!("{} is {}", receiver.text(), arg.text()))] } else { vec![] };
    ctx.report_fix("ReplaceSequenceEqualWithConstantPattern", node.range(), "Compare the span with a constant pattern instead", Safety::Safe, edits);
}

fn use_raw_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    if !text.starts_with("@\"") || !text.contains('\n') || text.contains("\"\"\"") {
        return;
    }
    let inner = &text[2..text.len().saturating_sub(1)];
    if inner.contains('"') {
        return;
    }
    let nl = if inner.contains("\r\n") { "\r\n" } else { "\n" };
    let edits = if ctx.project.info.lang_version.at_least(11) { vec![replace(node, format!("\"\"\"{nl}{inner}{nl}\"\"\""))] } else { vec![] };
    ctx.report_fix("UseRawString", node.range(), "A multiline verbatim string can use a raw string literal", Safety::Safe, edits);
}

fn struct_can_be_readonly<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if !t.is_struct() || t.flags.has(Flags::READONLY) || t.is_record() {
        return;
    }
    let fields: Vec<_> =
        t.members().all.iter().filter(|m| m.container == t && m.kind == MemberKind::Field && !m.is_static() && !m.flags.has(Flags::SYNTHESIZED)).collect();
    if fields.is_empty() || !fields.iter().all(|m| m.flags.has(Flags::READONLY)) {
        return;
    }
    let mutable = t
        .members()
        .all
        .iter()
        .any(|m| m.container == t && !m.is_static() && (m.kind == MemberKind::Property && m.setter.is_some() || m.kind == MemberKind::Event));
    if mutable {
        return;
    }
    if let Some(name) = node.name() {
        let at = node.children().find(|c| matches!(c.text(), "partial" | "ref" | "struct")).map_or(name.start(), Node::start);
        let message = format!("`{}` has no mutable instance state; mark it `readonly`", t.name);
        // `this = …` is an error in a read-only struct.
        let replaced = node.walk().any(|n| n.is(Kind::This) && access_of(n) != Use::Read);
        let edits = if replaced { vec![] } else { vec![insert(at, "readonly ")] };
        ctx.report_fix("StructCanBeMadeReadOnly", name, message, Safety::Safe, edits);
    }
}

/// Calls the method itself instead of a delegate for it.
fn invoked_target<'a>(call: Node<'a>, target: Option<Node<'a>>) -> Vec<Edit> {
    call.expr().zip(target).map(|(whole, t)| replace(whole, t.text())).into_iter().collect()
}

fn redundant_readonly_modifier<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if !m.container.flags.has(Flags::READONLY) {
        return;
    }
    if let Some(readonly) = node.modifiers().find(|m| m.text() == "readonly") {
        ctx.report_fix("RedundantReadonlyModifier", readonly, "The containing struct is already `readonly`", Safety::Safe, vec![without_word(readonly)]);
    }
}

fn direct_record_copy<'a>(ctx: &Ctx<'a, '_>, arg: Node<'a>, def: cslint_lint::semantic::symbol::TypeRef<'a>, member_name: &str) -> bool {
    let Some(access) = arg.is(Kind::MemberAccessExpression).then_some(arg) else { return false };
    let Some(name) = access.name() else { return false };
    if !name.text().eq_ignore_ascii_case(member_name) {
        return false;
    }
    let Some(receiver) = access.expr().map(Node::unparen).filter(|r| r.is(Kind::Identifier)) else { return false };
    ctx.model.ty(receiver).def() == Some(def)
}

/// `x with { B = 1 }` when every part of the state is either taken from `x` or given.
fn copied_with<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, def: cslint_lint::semantic::symbol::TypeRef<'a>, values: &[(&str, Node<'a>)]) -> Vec<Edit> {
    let state = def.members().all.iter().filter(|m| m.container == def && !m.is_static() && !m.flags.has(Flags::SYNTHESIZED));
    let mut state = state.filter(|m| m.kind == MemberKind::Field || m.kind == MemberKind::Property && m.flags.has(Flags::AUTO) || m.kind == MemberKind::Event);
    // Only source types show all of their state, and a base type may have more.
    let whole = matches!(def.origin, Origin::Source) && (def.is_struct() || ctx.project.base_chain(def.self_ty()).nth(1).is_none_or(|b| b.is_object()));
    let property = |name: &str| def.members().all.iter().find(|m| m.container == def && m.name.eq_ignore_ascii_case(name) && (m.is_field() || m.is_property()));
    // A copy of a ref struct keeps the lifetime of the original, a new one does not.
    let known = ctx.project.info.lang_version.at_least(10) && !ctx.in_expression_tree(node) && !def.flags.has(Flags::REF_LIKE);
    if !known || !whole || !state.all(|m| values.iter().any(|(n, _)| m.name.eq_ignore_ascii_case(n))) {
        return vec![];
    }
    let mut source: Option<Node<'a>> = None;
    let mut changes = Vec::new();
    for (name, value) in values {
        if direct_record_copy(ctx, *value, def, name) {
            let from = value.expr().map(Node::unparen);
            if source.is_some() && source.map(Node::text) != from.map(Node::text) {
                return vec![];
            }
            source = from;
        } else {
            let Some(p) = property(name).filter(|m| m.is_field() || m.setter.is_some()) else { return vec![] };
            changes.push(format!("{} = {}", p.name, value.text()));
        }
    }
    source.map_or(vec![], |s| vec![replace_operation(node, &format!("{} with {{ {} }}", s.text(), changes.join(", ")))])
}

fn copy_with_expression<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(def) = ctx.model.ty(node).def() else { return };
    let is_record = def.is_record() && !def.is_struct();
    let is_struct = def.is_struct() && !def.is_record();
    if !is_record && !is_struct {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    if !args.is_empty() {
        if is_struct && matches!(def.origin, Origin::Source) {
            return;
        }
        let Sym::Member(ctor) = ctx.model.sym(node) else { return };
        if ctor.kind != MemberKind::Constructor || args.len() != ctor.params.len() {
            return;
        }
        let mut copies = Vec::new();
        let mut changed = false;
        for (arg, param) in args.iter().zip(ctor.params.iter()) {
            if direct_record_copy(ctx, *arg, def, param.name) {
                copies.push(*arg);
            } else {
                changed = true;
            }
        }
        if changed {
            let id = if is_record { "UseWithExpressionToCopyRecord" } else { "UseWithExpressionToCopyStruct" };
            let named: Vec<(&str, Node<'a>)> = ctor.params.iter().map(|p| p.name).zip(args.iter().copied()).collect();
            let plain = node.child(Field::Initializer).is_none() && ctor.flags.has(Flags::PRIMARY) && node.args().all(|a| a.name().is_none());
            let edits = if plain { copied_with(ctx, node, def, &named) } else { vec![] };
            for arg in copies {
                ctx.report_fix(id, arg.range(), "Copy the value with a `with` expression instead", Safety::Safe, edits.clone());
            }
        }
        return;
    }
    if !is_struct {
        return;
    }
    let Some(init) = node.child(Field::Initializer) else { return };
    let mut copies = Vec::new();
    let mut changed = false;
    let mut any = false;
    for elem in init.named() {
        let Some(assign) = elem.is(Kind::AssignmentExpression).then_some(elem) else {
            changed = true;
            continue;
        };
        any = true;
        if assign.op() != "=" {
            changed = true;
            continue;
        }
        let Some(left) = assign.left().filter(|l| l.is(Kind::Identifier)) else {
            changed = true;
            continue;
        };
        let Some(right) = assign.right() else {
            changed = true;
            continue;
        };
        if direct_record_copy(ctx, right, def, left.text()) {
            copies.push(assign);
        } else {
            changed = true;
        }
    }
    if any && changed {
        let named: Vec<(&str, Node<'a>)> = init.named().filter_map(|a| Some((a.left()?.text(), a.right()?))).collect();
        let edits = if named.len() == init.named().count() { copied_with(ctx, node, def, &named) } else { vec![] };
        for copy in copies {
            ctx.report_fix("UseWithExpressionToCopyStruct", copy.range(), "Copy the struct with a `with` expression instead", Safety::Safe, edits.clone());
        }
    }
}

fn copy_anonymous_with<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    struct Member<'a> {
        node: Node<'a>,
        direct: bool,
        receiver: String,
        expr_text: String,
    }
    let members: Vec<Member<'a>> = node
        .children()
        .filter(|n| n.is(Kind::AnonymousObjectMember))
        .filter_map(|member| {
            let expr = member.expr()?;
            let name = member.name()?;
            let direct = expr.is(Kind::MemberAccessExpression)
                && expr.name().is_some_and(|n| n.text() == name.text())
                && expr.expr().is_some_and(|r| ctx.model.ty(r).tuple_elements().is_some());
            let receiver = if direct { expr.expr().map(|r| r.text().to_string()).unwrap_or_default() } else { String::new() };
            Some(Member { node: member, direct, receiver, expr_text: expr.text().to_string() })
        })
        .collect();
    for (i, member) in members.iter().enumerate() {
        if !member.direct || member.receiver.is_empty() {
            continue;
        }
        let prefix = format!("{}.", member.receiver);
        let has_changed_ref = members.iter().enumerate().any(|(j, other)| j != i && !other.direct && other.expr_text.contains(&prefix));
        if has_changed_ref {
            let same = members.iter().filter(|m| m.direct && !m.receiver.is_empty()).all(|m| m.receiver == member.receiver);
            let changed: Option<Vec<String>> =
                members.iter().filter(|m| !m.direct).map(|m| Some(format!("{} = {}", m.node.name()?.text(), m.node.expr()?.text()))).collect();
            let edits = changed
                .filter(|_| same)
                .map(|changed| vec![replace(node, format!("{} with {{ {} }}", member.receiver, changed.join(", ")))])
                .unwrap_or_default();
            ctx.report_fix(
                "UseWithExpressionToCopyAnonymousObject",
                member.node.range(),
                "Copy the anonymous object with a `with` expression instead",
                Safety::Safe,
                edits,
            );
        }
    }
}

fn field_to_lock<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Field || m.access != Access::Private || !m.ty.is(Special::Object) {
        return;
    }
    let Some(var_decl) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)) else { return };
    let Some(ty_node) = var_decl.ty() else { return };
    let created = node.child(Field::Value).is_some_and(|v| v.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]));
    if !created || !ctx.project.has_type("System.Threading.Lock") {
        return;
    }
    let mut locked = 0usize;
    for (n, info) in ctx.model.nodes() {
        if info.sym != Sym::Member(m) || !n.is(Kind::Identifier) || field.contains(n) {
            continue;
        }
        let in_lock = n.ancestors().find(|a| a.is(Kind::LockStatement)).and_then(|l| l.expr()).is_some_and(|e| e.contains(n));
        if !in_lock {
            return;
        }
        locked += 1;
    }
    if locked == 0 {
        return;
    }
    ctx.report_fix(
        "ChangeFieldTypeToSystemThreadingLock",
        ty_node.range(),
        "Use `System.Threading.Lock` for lock-only fields",
        Safety::Safe,
        cslint_rules_base::edits::to_lock(ctx, node),
    );
}

fn ca1418_platform_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if !matches!(attribute_simple(name), "SupportedOSPlatform" | "UnsupportedOSPlatform") {
        return;
    }
    let Some(lit) = node.args().next().and_then(Node::expr).filter(|e| e.is(Kind::StringLiteral)) else { return };
    let Some(cslint_lint::semantic::symbol::Const::Str(platform)) = ctx.model.constant(lit) else { return };
    let lower = platform.to_ascii_lowercase();
    let known = ["windows", "macos", "linux", "freebsd", "android", "ios", "tvos", "watchos", "maccatalyst", "browser", "wasi", "tizen"];
    let valid = known.iter().any(|k| lower == *k || lower.strip_prefix(k).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit() || c == '.')));
    if !valid {
        ctx.report("CA1418", node.range(), format!("Unknown platform name `{platform}`"));
    }
}

fn attr_int<'a>(attr: &cslint_lint::semantic::symbol::Attr<'a>, name: &str) -> Option<i128> {
    match attr.named_arg(name)? {
        cslint_lint::semantic::symbol::AttrValue::Const(c) => c.as_int(),
        _ => None,
    }
}

fn constant_expected_args<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    for (i, arg) in node.args().enumerate() {
        let Some(param) = m.params.get(i) else { break };
        let Some(attr) = param.attributes.iter().find(|a| a.is("ConstantExpectedAttribute")) else { continue };
        let Some(expr) = arg.expr() else { continue };
        let constant = ctx.model.constant(expr);
        let mut out_of_bounds = None;
        if let Some(cslint_lint::semantic::symbol::Const::Int(v)) = constant {
            let min = attr_int(attr, "Min");
            let max = attr_int(attr, "Max");
            if min.is_some_and(|lo| *v < lo) || max.is_some_and(|hi| *v > hi) {
                out_of_bounds = Some((min, max));
            }
        }
        let edits = param
            .decl
            .filter(|d| std::ptr::eq(d.file(), ctx.file))
            .and_then(|d| {
                d.walk().filter(|n| n.is(Kind::Attribute)).find(|a| {
                    a.name().is_some_and(|n| {
                        let t = n.text();
                        t == "ConstantExpected" || t.ends_with("ConstantExpectedAttribute")
                    })
                })
            })
            .map(|a| vec![without_attribute(a)])
            .unwrap_or_default();
        if constant.is_none() {
            let msg = "The argument should be a constant";
            ctx.report_fix("CA1857", expr.range(), msg, Safety::Suggestion, edits.clone());
            ctx.report_fix("ConstantExpected", expr.range(), msg, Safety::Suggestion, edits);
        } else if let Some((min, max)) = out_of_bounds {
            let msg = match (min, max) {
                (Some(lo), Some(hi)) => format!("The constant does not fit within {lo}..{hi}"),
                (Some(lo), None) => format!("The constant must be at least {lo}"),
                (None, Some(hi)) => format!("The constant must be at most {hi}"),
                _ => String::new(),
            };
            ctx.report_fix("CA1857", expr.range(), msg.clone(), Safety::Suggestion, edits.clone());
            ctx.report_fix("ConstantExpected", expr.range(), msg, Safety::Suggestion, edits);
        }
    }
}

fn throw_if_null_value<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "ThrowIfNull" || m.container.namespace != "System" || m.container.name != "ArgumentNullException" {
        return;
    }
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    let ty = ctx.model.ty(arg);
    if ty.is_known() && ty.is_value_type() && ty.nullable_underlying().is_none() && !ty.is_type_param() {
        let statement = node.outer_paren().parent().filter(|p| p.is(Kind::ExpressionStatement));
        let edits = statement.map(|s| vec![delete(whole_lines(s))]).unwrap_or_default();
        ctx.report_fix("CA2264", node.range(), "`ThrowIfNull` is called with a non-nullable value type", Safety::Safe, edits);
    }
}

fn span_default_compare<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let span = |n: Node<'a>| {
        let ty = ctx.model.ty(n);
        ty.is(Special::Span) || ty.is(Special::ReadOnlySpan)
    };
    if (span(left) && right.is(Kind::DefaultExpression)) || (span(right) && left.is(Kind::DefaultExpression)) {
        let value = if span(left) { left } else { right };
        let text = if node.op() == "!=" { format!("!{}.IsEmpty", value.text()) } else { format!("{}.IsEmpty", value.text()) };
        ctx.report_fix("CA2265", node.range(), "Comparing a span with `default` may not do what you expect", Safety::Safe, vec![replace(node, text)]);
    }
}

fn enumerator_not_disposed<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(var_decl) = node.find(Kind::VariableDeclaration) else { return };
    let declarators: Vec<Node<'a>> = var_decl.find_all(Kind::VariableDeclarator).collect();
    let [declarator] = declarators.as_slice() else { return };
    let Some(name) = declarator.name() else { return };
    let Some(local) = ctx.model.declared(*declarator) else { return };
    let Some(init) = declarator.child(Field::Value).filter(|v| v.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(init) else { return };
    if m.name != "GetEnumerator" {
        return;
    }
    let ret = m.ty;
    let is_enumerator = ret.is_named("System.Collections.Generic", "IEnumerator", 1) || ret.is_named("System.Collections", "IEnumerator", 0);
    if !is_enumerator || node.has(Kind::KwUsing) {
        return;
    }
    let disposed = ctx.model.nodes().any(|(n, info)| {
        info.sym == Sym::Local(local)
            && n.is(Kind::Identifier)
            && (n.ancestors().find(|a| a.is(Kind::UsingStatement)).is_some()
                || n.parent()
                    .filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(n))
                    .and_then(Node::parent)
                    .filter(|p| p.is(Kind::InvocationExpression))
                    .is_some_and(|p| p.expr().and_then(Node::name).is_some_and(|nm| nm.text() == "Dispose")))
    });
    if !disposed {
        ctx.report_fix("GenericEnumeratorNotDisposed", name, "The enumerator is never disposed", Safety::Suggestion, vec![insert(node.start(), "using ")]);
    }
}

fn out_parameter_discarded<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Method {
        return;
    }
    let u = ctx.usage.member(m);
    if u.out_discarded == 0 || u.out_used > 0 {
        return;
    }
    for param in m.params.iter().filter(|p| p.flags.has(Flags::OUT)) {
        let Some(name) = param.decl.and_then(Node::name) else { continue };
        let id = format!("OutParameterValueIsAlwaysDiscarded.{}", suffix(m.access));
        ctx.report(&id, name, format!("Out value of `{}` is discarded at every call site", param.name));
    }
}

fn node_value_type<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<cslint_lint::semantic::ty::Ty<'a>> {
    match node.kind() {
        Kind::Parameter => ctx.model.declared(node).map(|l| l.ty),
        Kind::PropertyDeclaration => ctx.model.member_at(node).map(|m| m.ty),
        Kind::FieldDeclaration => {
            let decl = node.find(Kind::VariableDeclaration)?;
            let ty_node = decl.ty()?;
            Some(ctx.model.ty(ty_node))
        }
        _ => None,
    }
}

fn node_decl_name<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if node.is(Kind::FieldDeclaration) { node.find(Kind::VariableDeclaration)?.find(Kind::VariableDeclarator)?.name() } else { node.name() }
}

fn annotation_on_value_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(ty) = node_value_type(ctx, node) else { return };
    if !ty.is_known() || !ty.is_value_type() || ty.nullable_underlying().is_some() || ty.is_type_param() {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        let redundant: Vec<Node<'a>> =
            list.find_all(Kind::Attribute).filter(|a| a.name().is_some_and(|n| matches!(attribute_simple(n), "NotNull" | "CanBeNull"))).collect();
        if !redundant.is_empty() {
            let edits = redundant.into_iter().map(without_attribute).collect();
            ctx.report_fix(
                "AnnotationRedundancyAtValueType",
                list.range(),
                "Nullness annotations do not apply to non-nullable value types",
                Safety::Safe,
                edits,
            );
        }
    }
}

fn multiple_nullable_attributes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut has_notnull = false;
    let mut has_canbenull = false;
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            match attribute_simple(name) {
                "NotNull" => has_notnull = true,
                "CanBeNull" => has_canbenull = true,
                _ => {}
            }
        }
    }
    if has_notnull && has_canbenull {
        if let Some(name) = node_decl_name(node) {
            ctx.report("MultipleNullableAttributesUsage", name, "Contradictory nullness attributes are applied to this member");
        }
    }
}

fn contract_annotation_parse<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    if attribute_simple(name) != "ContractAnnotation" {
        return;
    }
    let Some(lit) = node.args().next().and_then(Node::expr).filter(|e| e.is(Kind::StringLiteral)) else { return };
    let text = lit.text();
    let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else { return };
    let Some((left, right)) = inner.split_once("=>") else {
        ctx.report("ContractAnnotationNotParsed", lit.range(), "The contract annotation has no `=>`");
        return;
    };
    let bad_side = |side: &str| {
        let trimmed = side.trim();
        trimmed.is_empty()
            || trimmed.split(',').any(|part| {
                let part = part.trim();
                part.is_empty() || part.chars().any(|c| c.is_whitespace())
            })
            || trimmed.chars().any(|c| c.is_whitespace()) && !trimmed.contains(',')
    };
    if bad_side(left) || bad_side(right) {
        ctx.report("ContractAnnotationNotParsed", lit.range(), "The contract annotation syntax is not recognized");
    }
}

fn tuple_hashcode_combine<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "GetHashCode" || !m.params.is_empty() || node.args().next().is_some() {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr() else { return };
    let ty = ctx.model.ty(receiver);
    if ty.tuple_elements().is_some_and(|els| els.len() >= 2) {
        if let Some(name) = callee.name() {
            let args: Vec<Node<'a>> = receiver.named().filter(|a| a.name().is_none()).collect();
            let simple = receiver.is(Kind::TupleExpression) && (2..=8).contains(&args.len()) && args.iter().all(|a| a.expr().is_some());
            let edits = if simple {
                let helper = cslint_rules_base::edits::type_name(ctx, node, "System", "HashCode");
                let values: Vec<String> = args.iter().filter_map(|a| a.expr().map(|e| e.text().to_string())).collect();
                vec![replace(node, format!("{helper}.Combine({})", values.join(", ")))]
            } else {
                vec![]
            };
            ctx.report_fix("CanUseHashCodeCombine", name, "Use `HashCode.Combine` instead of tuple hash code", Safety::Suggestion, edits);
        }
    }
}

fn default_value_optional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut has_optional = false;
    let mut default_value = None;
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            match attribute_simple(name) {
                "Optional" => has_optional = true,
                "DefaultValue" => default_value = Some(a),
                _ => {}
            }
        }
    }
    if has_optional {
        if let Some(a) = default_value {
            ctx.report("DefaultValueAttributeForOptionalParameter", a.range(), "Use `DefaultParameterValue` for an optional parameter");
        }
    }
}

fn single_statement<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if node.is(Kind::Block) {
        let mut named = node.named();
        let first = named.next()?;
        if named.next().is_some() {
            return None;
        }
        Some(first)
    } else {
        Some(node)
    }
}

fn contains_key_parts<'a>(ctx: &Ctx<'a, '_>, condition: Node<'a>) -> Option<(&'a str, &'a str, bool)> {
    let (inv, negated) = if condition.is(Kind::PrefixUnaryExpression) && condition.op() == "!" { (condition.expr()?, true) } else { (condition, false) };
    if !inv.is(Kind::InvocationExpression) {
        return None;
    }
    let m = ctx.model.call(inv)?;
    if m.name != "ContainsKey" || m.container.namespace != "System.Collections.Generic" || m.container.name != "Dictionary" {
        return None;
    }
    let receiver = inv.expr().filter(|e| e.is(Kind::MemberAccessExpression))?.expr()?;
    let key = inv.args().next()?.expr()?;
    Some((receiver.text(), key.text(), negated))
}

fn expression_statement_expr<'a>(stmt: Node<'a>) -> Option<Node<'a>> {
    stmt.is(Kind::ExpressionStatement).then_some(stmt)?.expr()
}

fn dictionary_contains_before_add<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(condition) = node.condition() else { return };
    let Some((map, key, negated)) = contains_key_parts(ctx, condition) else { return };
    let consequence = node.child(Field::Consequence).and_then(single_statement);
    let else_clause = node.child(Field::Alternative).and_then(|e| e.child(Field::Body)).and_then(single_statement);
    let (add_stmt, set_stmt) = if negated { (consequence, else_clause) } else { (else_clause, consequence) };
    let (Some(add_stmt), Some(set_stmt)) = (add_stmt, set_stmt) else { return };
    let Some(add) = expression_statement_expr(add_stmt).filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let Some(add_m) = ctx.model.call(add) else { return };
    if add_m.name != "Add" || add_m.container.namespace != "System.Collections.Generic" || add_m.container.name != "Dictionary" {
        return;
    }
    let Some(add_map) = add.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.expr()) else { return };
    if add_map.text() != map {
        return;
    }
    let add_args: Vec<Node<'a>> = add.args().filter_map(Node::expr).collect();
    let [add_key, add_value] = add_args.as_slice() else { return };
    if add_key.text() != key {
        return;
    }
    let Some(assign) = expression_statement_expr(set_stmt).filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=") else { return };
    let Some(left) = assign.left().filter(|l| l.is(Kind::ElementAccessExpression)) else { return };
    if left.expr().is_none_or(|e| e.text() != map) {
        return;
    }
    let Some(index) = left.args().next().and_then(Node::expr) else { return };
    if index.text() != key {
        return;
    }
    let Some(right) = assign.right() else { return };
    if right.text() != add_value.text() {
        return;
    }
    ctx.report_fix(
        "RedundantDictionaryContainsKeyBeforeAdding",
        condition.range(),
        "`ContainsKey` is redundant before this add-or-update pattern",
        Safety::Safe,
        vec![replace(node, set_stmt.text())],
    );
}

fn constraint_nodes<'a>(clause: Node<'a>) -> Vec<Node<'a>> {
    clause
        .children()
        .filter(|c| {
            c.is_any(&[
                Kind::TypeConstraint,
                Kind::ClassConstraint,
                Kind::StructConstraint,
                Kind::DefaultConstraint,
                Kind::NewConstraint,
                Kind::AllowsRefStructConstraint,
            ])
        })
        .collect()
}

fn question_range<'a>(node: Node<'a>) -> Option<std::ops::Range<u32>> {
    let text = node.text();
    let idx = text.rfind('?')?;
    let start = node.start() + idx as u32;
    Some(start..start + 1)
}

fn constraints_nullability<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let constraints = constraint_nodes(node);
    let mut notnull: Option<Node<'a>> = None;
    let mut nonnull_kind = false;
    let mut nonnull_bases: Vec<Node<'a>> = Vec::new();
    let mut nullable_constraints: Vec<Node<'a>> = Vec::new();
    let mut class_nullable: Option<Node<'a>> = None;
    for c in &constraints {
        match c.kind() {
            Kind::ClassConstraint => {
                if c.text().trim_end().ends_with('?') {
                    class_nullable = Some(*c);
                } else {
                    nonnull_kind = true;
                }
            }
            Kind::StructConstraint | Kind::DefaultConstraint | Kind::AllowsRefStructConstraint => {
                nonnull_kind = true;
            }
            Kind::TypeConstraint => {
                let Some(ty_node) = c.ty() else { continue };
                let text = ty_node.text().trim();
                if text == "notnull" {
                    notnull = Some(ty_node);
                    nonnull_kind = true;
                } else if text == "unmanaged" {
                    nonnull_kind = true;
                } else if text.ends_with('?') {
                    nullable_constraints.push(ty_node);
                } else {
                    let ty = ctx.model.ty(ty_node);
                    if ty.is_known() && !ty.is_type_param() && ty.nullable_underlying().is_none() && ty.ann != Ann::Nullable {
                        nonnull_bases.push(ty_node);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(nn) = notnull {
        if !nonnull_bases.is_empty() {
            ctx.report_fix(
                "RedundantNotNullConstraint",
                nn.range(),
                "A non-nullable base type already makes this type parameter non-nullable",
                Safety::Safe,
                nn.parent().filter(|c| c.is(Kind::TypeConstraint)).map(without_element).into_iter().collect(),
            );
        }
    }
    if let Some(cn) = class_nullable {
        if !nonnull_bases.is_empty() || !notnull_is_none(&constraints) {
            if let Some(range) = question_range(cn) {
                ctx.report_fix(
                    "RedundantNullableAnnotationOnReferenceTypeConstraint",
                    range.clone(),
                    "The base type constraint already requires a non-nullable type",
                    Safety::Safe,
                    vec![delete(range)],
                );
            }
        }
    }
    if !nullable_constraints.is_empty() {
        if nonnull_kind {
            for ty_node in &nullable_constraints {
                if let Some(range) = question_range(*ty_node) {
                    ctx.report_fix(
                        "RedundantNullableAnnotationOnTypeConstraintHasNonNullableTypeKind",
                        range.clone(),
                        "A non-nullable type-kind constraint makes this annotation redundant",
                        Safety::Safe,
                        vec![delete(range)],
                    );
                }
            }
        } else if !nonnull_bases.is_empty() {
            for ty_node in &nullable_constraints {
                if let Some(range) = question_range(*ty_node) {
                    ctx.report_fix(
                        "RedundantNullableAnnotationOnTypeConstraintHasNonNullableBaseType",
                        range.clone(),
                        "Another non-nullable base type constraint makes this annotation redundant",
                        Safety::Safe,
                        vec![delete(range)],
                    );
                }
            }
        }
    }
}

fn notnull_is_none<'a>(constraints: &[Node<'a>]) -> bool {
    !constraints.iter().any(|c| c.is(Kind::TypeConstraint) && c.ty().is_some_and(|t| t.text().trim() == "notnull"))
}

fn nullable_type_mark<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let target = if node.is(Kind::IsExpression) {
        node.ty()
    } else {
        let pat = node.child(Field::Pattern);
        match pat {
            Some(p) if p.is(Kind::TypePattern) => p.ty().or_else(|| p.first_named()),
            _ => None,
        }
    };
    let Some(target) = target else { return };
    let ty = ctx.model.ty(target);
    if ty.nullable_underlying().is_none() {
        return;
    }
    if let Some(range) = question_range(target) {
        ctx.report_fix(
            "RedundantNullableTypeMark",
            range.clone(),
            "The nullable mark does not change this type test",
            Safety::Safe,
            vec![Edit { range, text: String::new() }],
        );
    }
}

fn redundant_params<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if !m.is_override() || !m.params.last().is_some_and(|p| p.is_params()) {
        return;
    }
    let Some(base) = ctx.project.overridden(m) else { return };
    if base.member.params.last().is_some_and(|p| p.is_params()) {
        return;
    }
    let Some(decl) = m.params.last().and_then(|p| p.decl) else { return };
    if let Some(params) = decl.modifiers().find(|m| m.text() == "params") {
        let mut end = params.end();
        if ctx.file.text.as_bytes().get(end as usize) == Some(&b' ') {
            end += 1;
        }
        ctx.report_fix(
            "RedundantParams",
            params,
            "`params` is ignored because the base declaration has no `params`",
            Safety::Safe,
            vec![Edit { range: params.start()..end, text: String::new() }],
        );
    }
}

fn with_cancellation_call<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<(&'a str, Node<'a>)> {
    if !node.is(Kind::InvocationExpression) {
        return None;
    }
    let m = ctx.model.call(node)?;
    if m.name != "WithCancellation" {
        return None;
    }
    let arg = node.args().next()?.expr()?;
    Some((arg.text(), node))
}

fn redundant_with_cancellation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some((arg_text, _)) = with_cancellation_call(ctx, node) else { return };
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr() else { return };
    let earlier =
        receiver.walk().filter(|n| n.is(Kind::InvocationExpression) && *n != node).any(|n| with_cancellation_call(ctx, n).is_some_and(|(t, _)| t == arg_text));
    if !earlier {
        return;
    }
    let Some(name) = callee.name() else { return };
    ctx.report_fix(
        "RedundantWithCancellation",
        name.start()..node.end(),
        "The same cancellation token is already applied",
        Safety::Safe,
        vec![delete(receiver.end()..node.end())],
    );
}

fn in_function_body<'a>(node: Node<'a>) -> bool {
    node.ancestors().any(|a| {
        matches!(
            a.kind(),
            Kind::MethodDeclaration
                | Kind::ConstructorDeclaration
                | Kind::DestructorDeclaration
                | Kind::OperatorDeclaration
                | Kind::ConversionOperatorDeclaration
                | Kind::AccessorDeclaration
                | Kind::LocalFunctionStatement
                | Kind::LambdaExpression
                | Kind::AnonymousMethodExpression
        )
    })
}

fn short_lived_http_client<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    if !ty.is_named("System.Net.Http", "HttpClient", 0) || !in_function_body(node) {
        return;
    }
    if let Some(assign) = node.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.op() == "=") {
        if assign
            .left()
            .is_some_and(|left| matches!(ctx.model.sym(left.unparen()), Sym::Member(m) if matches!(m.kind, MemberKind::Field | MemberKind::Property)))
        {
            return;
        }
    }
    // Only a client that sends something opens a connection.
    if let Some(local) = node.parent().and_then(|p| ctx.model.declared(p)) {
        let sends = ctx.model.nodes().any(|(n, i)| {
            i.sym == Sym::Local(local)
                && n.parent()
                    .and_then(Node::parent)
                    .filter(|c| c.is(Kind::InvocationExpression))
                    .and_then(|c| ctx.model.call(c))
                    .is_some_and(|m| m.name != "Dispose" && !m.name.starts_with("Cancel"))
        });
        if !sends {
            return;
        }
    }
    let Some(content_type) = node.ty() else { return };
    let edits = (|| {
        if !std::ptr::eq(node.file(), ctx.file) {
            return None;
        }
        let uses_local = node.args().filter_map(Node::expr).any(|a| {
            a.walk().any(|n| {
                n.is_any(&[Kind::This, Kind::Base])
                    || n.is(Kind::Identifier) && ctx.model.local(n).is_some()
                    || ctx.model.member(n).is_some_and(|m| !m.is_static())
            })
        });
        let using_local = node
            .ancestors()
            .take_while(|a| !a.kind().is_function_boundary())
            .any(|a| (a.is(Kind::LocalDeclarationStatement) && a.has(Kind::KwUsing)) || a.is(Kind::UsingStatement));
        if uses_local || using_local {
            return None;
        }
        let holder = node.ancestors().find(|a| a.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration]))?;
        let close = holder.last_leaf();
        if close.text() != "}" {
            return None;
        }
        let ty = cslint_rules_base::edits::spell_type(ctx, node, ty);
        let name = cslint_rules_base::edits::fresh_name(node, "_httpClient");
        let field = format!("private static readonly {ty} {name} = {};", node.text());
        let mut edits = cslint_rules_base::edits::new_members(ctx, holder, std::slice::from_ref(&field));
        if edits.is_empty() {
            edits.push(insert(close.start(), format!("{field} ")));
        }
        let text = node.text().to_string();
        for (n, _) in ctx
            .model
            .nodes()
            .filter(|(n, _)| n.is(Kind::ObjectCreationExpression) && std::ptr::eq(n.file(), ctx.file) && holder.contains(*n) && n.text() == text)
        {
            edits.push(replace(n, name.clone()));
        }
        Some(edits)
    })()
    .unwrap_or_default();
    ctx.report_fix(
        "ShortLivedHttpClient",
        node.start()..content_type.end(),
        "`HttpClient` should be reused instead of created in a short-lived scope",
        Safety::Suggestion,
        edits,
    );
}

fn all_underscore_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let text = name.text();
    if text.is_empty() || !text.chars().all(|c| c == '_') {
        return;
    }
    let Some(owner) = node.ancestors().find(|a| {
        a.is_any(&[
            Kind::LambdaExpression,
            Kind::AnonymousMethodExpression,
            Kind::LocalFunctionStatement,
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::AccessorDeclaration,
        ])
    }) else {
        return;
    };
    if !matches!(owner.kind(), Kind::LambdaExpression | Kind::AnonymousMethodExpression | Kind::LocalFunctionStatement) {
        return;
    }
    let Some(local) = ctx.model.declared(node) else { return };
    let used = owner.walk_same_function().any(|n| n.is(Kind::Identifier) && n != name && ctx.model.sym(n) == Sym::Local(local));
    if used {
        let wanted = cslint_rules_base::edits::fresh_name(owner, "value");
        let edits: Vec<Edit> = std::iter::once((name, wanted.as_str()))
            .chain(
                owner
                    .walk_same_function()
                    .filter_map(|n| (n.is(Kind::Identifier) && n != name && ctx.model.sym(n) == Sym::Local(local)).then_some((n, wanted.as_str()))),
            )
            .map(|(n, text)| replace(n, text))
            .collect();
        ctx.report_fix("AllUnderscoreLocalParameterName", name, "An all-underscore parameter is used; give it a real name", Safety::Safe, edits);
    }
}

fn meaningless_default_param<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut has_optional = false;
    let mut default_param = None;
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            match attribute_simple(name) {
                "Optional" => has_optional = true,
                "DefaultParameterValue" => default_param = Some(a),
                _ => {}
            }
        }
    }
    if !has_optional {
        if let Some(a) = default_param {
            ctx.report("MeaninglessDefaultParameterValue", a.range(), "`DefaultParameterValue` has no effect without `Optional`");
        }
    }
}

fn lambda_has_capture<'a>(ctx: &Ctx<'a, '_>, lambda: Node<'a>) -> bool {
    lambda.walk_same_function().any(|n| {
        if n.is_any(&[Kind::This, Kind::Base]) {
            return true;
        }
        if !n.is(Kind::Identifier) {
            return false;
        }
        match ctx.model.local(n) {
            Some(local) => local.kind != LocalKind::BackingField && !lambda.contains(local.decl),
            None => false,
        }
    })
}

fn lambda_capture_context<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let mut positional = 0usize;
    for arg in node.args() {
        let param = if let Some(name) = arg.name() {
            m.params.iter().find(|p| p.name == name.text())
        } else {
            let p = m.params.get(positional);
            positional += 1;
            p
        };
        let Some(param) = param else { continue };
        if !param.attributes.iter().any(|a| a.is("RequireStaticDelegateAttribute")) {
            continue;
        }
        let Some(expr) = arg.expr().filter(|e| e.is_any(&[Kind::LambdaExpression, Kind::AnonymousMethodExpression])) else { continue };
        if !lambda_has_capture(ctx, expr) {
            continue;
        }
        let Some(idx) = expr.text().find("=>") else { continue };
        let start = expr.start() + idx as u32;
        let edits = param
            .decl
            .filter(|d| std::ptr::eq(d.file(), ctx.file))
            .and_then(|d| {
                d.walk().filter(|n| n.is(Kind::Attribute)).find(|a| {
                    a.name().is_some_and(|n| {
                        let t = n.text();
                        t == "RequireStaticDelegate" || t.ends_with("RequireStaticDelegateAttribute")
                    })
                })
            })
            .map(|a| vec![without_attribute(a)])
            .unwrap_or_default();
        ctx.report_fix(
            "LambdaShouldNotCaptureContext",
            start..start + 2,
            "A lambda for a static delegate parameter must not capture context",
            Safety::Suggestion,
            edits,
        );
    }
}

/// Moves the field into the constructor that sets it.
fn field_to_local<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, refs: &[Node<'a>], ctor: Node<'a>) -> Vec<Edit> {
    let (Some(ty), Some(name), Some(body)) = (node.parent().and_then(Node::ty), node.name(), ctor.body().filter(|b| b.is(Kind::Block))) else { return vec![] };
    let Some(first) = body.named().next() else { return vec![] };
    let open = body.first_leaf();
    let line = ctx.file.line_range(first.line());
    let gap = ctx.file.slice(open.end()..if first.line() == open.line() { first.start() } else { line.start });
    // The declaration goes on a line of its own, or right behind the brace.
    if !gap.trim().is_empty() || ctx.file.comments_in(open.end()..open.end() + gap.len() as u32).next().is_some() {
        return vec![];
    }
    let mut edits = cslint_rules_base::edits::without_field(ctx, node);
    if edits.is_empty() {
        return vec![];
    }
    let mut this_refs = Vec::new();
    for r in refs {
        let whole = cslint_lint::usage::access_expression(*r);
        if whole == *r {
            continue;
        }
        let own = whole.is(Kind::MemberAccessExpression) && whole.expr().is_some_and(|e| e.is(Kind::This));
        if !own {
            return vec![];
        }
        this_refs.push(whole);
    }
    let nl = ctx.file.newline();
    let decl = format!("{} {} = default;", ty.text(), name.text());
    if first.line() == open.line() {
        edits.push(insert(open.end(), format!(" {decl}")));
    } else {
        let indent = ctx.file.indent_at(first.start());
        edits.push(insert(line.start, format!("{indent}{decl}{nl}")));
    }
    edits.extend(this_refs.into_iter().map(|w| replace(w, name.text())));
    edits
}

fn private_field_to_local<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(field) = field_of(node) else { return };
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Field
        || m.access != Access::Private
        || m.is_static()
        || m.flags.has(Flags::READONLY | Flags::VOLATILE)
        || field.find_all(Kind::AttributeList).next().is_some()
        || node.child(Field::Value).is_some()
        || m.container.flags.any(Flags::PARTIAL | Flags::EXTERN)
    {
        return;
    }
    let mut refs: Vec<Node<'a>> = Vec::new();
    for (n, info) in ctx.model.nodes() {
        if info.sym == Sym::Member(m) && n.is(Kind::Identifier) && !field.contains(n) {
            refs.push(n);
        }
    }
    if refs.is_empty() {
        return;
    }
    let mut ctor: Option<Node<'a>> = None;
    for r in &refs {
        let Some(owner) = r.ancestors().find(|a| {
            a.kind().is_member_declaration()
                || matches!(a.kind(), Kind::AccessorDeclaration | Kind::LambdaExpression | Kind::AnonymousMethodExpression | Kind::LocalFunctionStatement)
        }) else {
            return;
        };
        if owner.kind() != Kind::ConstructorDeclaration {
            return;
        }
        match ctor {
            Some(c) if c != owner => return,
            None => ctor = Some(owner),
            _ => {}
        }
    }
    if access_of(refs[0]) != Use::Write {
        return;
    }
    if let Some(name) = node.name() {
        let edits = field_to_local(ctx, node, &refs, ctor.unwrap_or(node));
        let message = format!("Private field `{}` can be a local variable", m.name);
        ctx.report_fix("PrivateFieldCanBeConvertedToLocalVariable", name, message, Safety::Safe, edits);
    }
}

fn redundant_or_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    if left.is(Kind::NegatedPattern) && left.child(Field::Pattern).is_some_and(|p| p.is(Kind::ConstantPattern)) && right.is(Kind::ConstantPattern) {
        ctx.report("PatternIsRedundant", right.range(), "The right side of this pattern is already matched by the negated pattern");
    }
}

fn enum_bitmask_constant_result<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let left = left.unparen();
    if !left.is(Kind::BinaryExpression) || !matches!(left.op(), "&" | "|") {
        return;
    }
    let Some(cslint_lint::semantic::symbol::Const::Int(target)) = ctx.model.constant(right) else { return };
    let target = *target;
    let (Some(l), Some(r)) = (left.left(), left.right()) else { return };
    let mask = match (ctx.model.constant(l), ctx.model.constant(r)) {
        (Some(cslint_lint::semantic::symbol::Const::Int(m)), None) => *m,
        (None, Some(cslint_lint::semantic::symbol::Const::Int(m))) => *m,
        _ => return,
    };
    let left_ty = ctx.model.ty(left);
    if !left_ty.is_enum() {
        return;
    }
    let impossible = match left.op() {
        "&" => (target & mask) != target,
        "|" => (target & mask) != mask,
        _ => false,
    };
    if impossible {
        let result = node.op() == "!=";
        ctx.report(
            "NonConstantEqualityExpressionHasConstantResult",
            node.range(),
            format!("According to the bitmask values, this expression is always {result}"),
        );
    }
}

fn tuple_hashcode_ignores_elements<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "GetHashCode" || !m.params.is_empty() || node.args().next().is_some() {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr().map(Node::unparen) else { return };
    let ty = ctx.model.ty(receiver);
    let Some(elements) = ty.tuple_elements() else { return };
    if elements.len() <= 8 {
        return;
    }
    if receiver.is(Kind::TupleExpression) {
        if let Some(first) = receiver.find(Kind::Argument).and_then(Node::expr) {
            let ignored = elements.len() - 8;
            ctx.report(
                "ValueTupleHashCodeIgnoresElements",
                first.range(),
                format!("This tuple has {} elements; its hash code ignores the first {ignored}", elements.len()),
            );
        }
    }
}

fn jb_nullness_of_attr<'a>(a: &cslint_lint::semantic::symbol::Attr<'a>) -> Option<bool> {
    let d = a.ty.def()?;
    if d.namespace != "JetBrains.Annotations" {
        return None;
    }
    match d.name {
        "NotNullAttribute" => Some(true),
        "CanBeNullAttribute" => Some(false),
        _ => None,
    }
}

fn member_jb_nullness<'a>(m: cslint_lint::semantic::symbol::MemberRef<'a>) -> Option<bool> {
    m.attributes().iter().find_map(jb_nullness_of_attr)
}

fn syntax_nullness_attr<'a>(name: Node<'a>) -> Option<bool> {
    match attribute_simple(name) {
        "NotNull" => Some(true),
        "CanBeNull" => Some(false),
        _ => None,
    }
}

fn hierarchy_annotations<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let mut bases: Vec<cslint_lint::semantic::symbol::MemberRef<'a>> = Vec::new();
    if let Some(found) = ctx.project.overridden(m) {
        bases.push(found.member);
    }
    for found in ctx.project.implemented(m) {
        if !bases.iter().any(|b| std::ptr::eq(*b, found.member)) {
            bases.push(found.member);
        }
    }
    if bases.is_empty() {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            if name.text().contains("Diagnostics.CodeAnalysis") {
                continue;
            }
            let Some(derived) = syntax_nullness_attr(name) else { continue };
            for base in &bases {
                let Some(theirs) = member_jb_nullness(base) else { continue };
                let edits = vec![without_attribute(a)];
                if derived != theirs {
                    ctx.report_fix(
                        "AnnotationConflictInHierarchy",
                        list.range(),
                        "Nullness annotation conflicts with annotation in super type",
                        Safety::Suggestion,
                        edits,
                    );
                    break;
                }
                ctx.report_fix("AnnotationRedundancyInHierarchy", list.range(), "Base declaration has the same annotation", Safety::Suggestion, edits);
                break;
            }
            return;
        }
    }
}

fn callee_display_name<'a>(node: Node<'a>) -> Option<Node<'a>> {
    let callee = node.expr()?;
    if callee.is(Kind::MemberAccessExpression) {
        callee.name()
    } else if callee.is_any(&[Kind::Identifier, Kind::GenericName]) {
        Some(callee)
    } else {
        None
    }
}

fn async_iterator_ignored<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !m.flags.has(Flags::ITERATOR) || !node.parent().is_some_and(|p| p.is(Kind::ExpressionStatement)) {
        return;
    }
    let async_iter = m.ty.is_named("System.Collections.Generic", "IAsyncEnumerable", 1) || m.flags.has(Flags::ASYNC);
    if !async_iter {
        return;
    }
    if let Some(name) = callee_display_name(node) {
        let edits = (|| {
            let stmt = node.parent().filter(|p| p.is(Kind::ExpressionStatement) && std::ptr::eq(p.file(), ctx.file))?;
            let method = node.ancestors().find(|a| a.is(Kind::MethodDeclaration))?;
            if method.body().is_none() && method.find(Kind::ArrowExpressionClause).is_none() {
                return None;
            }
            let mut edits = vec![replace(stmt, format!("await foreach (var _ in {}) {{ }}", node.text()))];
            if !method.has_modifier("async") {
                let ty = method.ty()?;
                let ty_name = ctx.model.ty(ty);
                if ty_name.is_void() {
                    if !ctx.project.has_type("System.Threading.Tasks.Task") {
                        return None;
                    }
                    edits.push(replace(ty, "System.Threading.Tasks.Task"));
                } else if !ty_name.is_named("System.Threading.Tasks", "Task", 0) {
                    return None;
                }
                edits.push(insert(ty.start(), "async "));
            }
            Some(edits)
        })()
        .unwrap_or_default();
        ctx.report_fix(
            "AsyncIteratorInvocationWithoutAwaitForeach",
            name,
            "An async iterator only runs when awaited with `await foreach`",
            Safety::Suggestion,
            edits,
        );
    }
}

fn infinite_inheritance<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let Some(base_list) = node.find(Kind::BaseList) else { return };
    let prefix = format!("{}<", t.name);
    let occurrences: Vec<Node<'a>> = base_list.walk().filter(|n| n.text().starts_with(&prefix) && n.text().contains('<')).collect();
    let nested = occurrences.iter().enumerate().any(|(i, a)| occurrences.iter().enumerate().any(|(j, b)| i != j && a.contains(*b) && *a != *b));
    if nested {
        if let Some(name) = node.name() {
            ctx.report("PossibleInfiniteInheritance", name, format!("`{}` recursively instantiates itself in its base type", t.name));
        }
    }
}

fn linear_search_set<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Contains" || m.container.namespace != "System.Linq" || m.container.name != "Enumerable" {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr() else { return };
    let Some(def) = ctx.model.ty(receiver).def() else { return };
    if def.namespace == "System.Collections.Generic" && matches!(def.name, "HashSet" | "ISet" | "SortedSet") {
        if let Some(name) = callee.name() {
            ctx.report("PossibleUnintendedLinearSearchInSet", name, "LINQ `Contains` with a comparer performs a linear search on a set");
        }
    }
}

fn function_owner<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.ancestors().find(|a| {
        matches!(
            a.kind(),
            Kind::MethodDeclaration
                | Kind::ConstructorDeclaration
                | Kind::OperatorDeclaration
                | Kind::ConversionOperatorDeclaration
                | Kind::AccessorDeclaration
                | Kind::LocalFunctionStatement
                | Kind::LambdaExpression
                | Kind::AnonymousMethodExpression
        )
    })
}

fn is_cancellation_token<'a>(ty: cslint_lint::semantic::ty::Ty<'a>) -> bool {
    ty.is_named("System.Threading", "CancellationToken", 0)
}

fn mistaken_cancellation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    for (i, arg) in node.args().enumerate() {
        let Some(param) = m.params.get(i) else { break };
        if !is_cancellation_token(param.ty) {
            continue;
        }
        let Some(expr) = arg.expr().map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { continue };
        let Some(local) = ctx.model.local(expr).filter(|l| l.kind == LocalKind::Parameter) else { continue };
        if !is_cancellation_token(local.ty) {
            continue;
        }
        let Some(outer) = function_owner(local.decl) else { continue };
        let Some(inner) = function_owner(expr) else { continue };
        if inner == outer || !matches!(inner.kind(), Kind::LocalFunctionStatement | Kind::LambdaExpression | Kind::AnonymousMethodExpression) {
            continue;
        }
        let inner_has_token = inner.params().any(|p| ctx.model.declared(p).is_some_and(|l| is_cancellation_token(l.ty)));
        if inner_has_token {
            let inner_token = inner.params().find_map(|p| ctx.model.declared(p).filter(|l| is_cancellation_token(l.ty)).and_then(|_| p.name()));
            let edits = inner_token.map(|p| vec![replace(expr, p.text())]).unwrap_or_default();
            ctx.report_fix(
                "PossiblyMistakenUseOfCancellationToken",
                expr.range(),
                format!("Uses `{}` from an outer method instead of the local token", local.name),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

fn optional_ref_out<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has_modifier("out") {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            if attribute_simple(name) == "Optional" {
                ctx.report("OptionalParameterRefOut", name, "A `ref` or `out` parameter cannot be optional");
            }
        }
    }
}

fn is_backing_field<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>, property: Node<'a>) -> bool {
    let expr = expr.unparen();
    if !expr.is(Kind::Identifier) || expr.text() != "field" {
        return false;
    }
    ctx.model.local(expr).is_some_and(|l| l.kind == LocalKind::BackingField && l.decl == property)
}

fn single_statement_expr<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if node.is(Kind::Block) {
        let mut named = node.named();
        let first = named.next()?;
        if named.next().is_some() {
            return None;
        }
        Some(first)
    } else {
        Some(node)
    }
}

pub fn accessor_simple_field<'a>(ctx: &Ctx<'a, '_>, accessor: Node<'a>, property: Node<'a>, setter: bool) -> bool {
    let Some(body) = accessor.body() else { return false };
    let stmt = single_statement_expr(body);
    let expr = match stmt {
        Some(s) if s.is(Kind::ReturnStatement) && !setter => s.expr(),
        Some(s) if s.is(Kind::ExpressionStatement) && setter => s.expr(),
        Some(s) if s.is(Kind::ArrowExpressionClause) => s.expr(),
        _ => None,
    };
    let Some(expr) = expr else { return false };
    if setter {
        if !expr.is(Kind::AssignmentExpression) || expr.op() != "=" {
            return false;
        }
        let (Some(left), Some(right)) = (expr.left(), expr.right()) else { return false };
        let right_ok = right.unparen().is(Kind::Identifier)
            && right.unparen().text() == "value"
            && ctx.model.local(right.unparen()).is_some_and(|l| l.kind == LocalKind::Value);
        is_backing_field(ctx, left, property) && right_ok
    } else {
        is_backing_field(ctx, expr, property)
    }
}

fn redundant_accessor_body<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let setter = name.is(Kind::KwSet);
    if !setter && !name.is(Kind::KwGet) {
        return;
    }
    let Some(property) = node.ancestors().find(|a| a.is(Kind::PropertyDeclaration)) else { return };
    if !accessor_simple_field(ctx, node, property, setter) {
        return;
    }
    // The property has to need its `field` for another reason.
    let elsewhere =
        property.find_all(Kind::AccessorDeclaration).chain(property.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)));
    let needed = elsewhere.filter(|a| *a != node).any(|a| a.walk().any(|n| ctx.model.local(n).is_some_and(|l| l.kind == LocalKind::BackingField)));
    if !needed {
        return;
    }
    if let Some(body) = node.body() {
        ctx.report_fix(
            "RedundantAccessorBody",
            body.start()..node.end(),
            "This accessor can be simplified to an auto-accessor",
            Safety::Safe,
            vec![Edit { range: name.end()..node.end(), text: ";".into() }],
        );
    }
}

fn collection_element_braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(outer) = node.parent().filter(|p| p.is(Kind::InitializerExpression)) else { return };
    if !outer.parent().is_some_and(|p| p.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])) {
        return;
    }
    let elems: Vec<Node<'a>> = node.named().collect();
    if elems.len() == 1 && !elems[0].is(Kind::AssignmentExpression) {
        ctx.report_fix(
            "RedundantCollectionInitializerElementBraces",
            node.start()..node.start() + 1,
            "Braces around a single collection element are redundant",
            Safety::Safe,
            vec![replace(node, elems[0].text())],
        );
    }
}

fn immediate_delegate_invocation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(callee) = node.expr().map(Node::unparen) else { return };
    // Invoking a lambda needs the delegate type.
    let target = if callee.is(Kind::ObjectCreationExpression) { callee.args().next().and_then(Node::expr) } else { callee.expr() };
    if !target.map(Node::unparen).and_then(|t| ctx.model.member(t)).is_some_and(|m| m.kind == MemberKind::Method) {
        return;
    }
    if callee.is(Kind::ObjectCreationExpression) && ctx.model.ty(callee).is_delegate() {
        let Some(ty_node) = callee.ty() else { return };
        let edits = invoked_target(node, target);
        ctx.report_fix(
            "RedundantImmediateDelegateInvocation",
            callee.start()..ty_node.end(),
            "The delegate is created only to be invoked immediately",
            Safety::Safe,
            edits,
        );
    } else if callee.is(Kind::CastExpression) && ctx.model.ty(callee).is_delegate() {
        // Only a value that is already that delegate can be invoked without the cast.
        let Some(t) = target.map(Node::unparen).filter(|t| ctx.model.ty(*t).is_delegate() && ctx.model.ty(*t).same(ctx.model.ty(callee))) else { return };
        let _ = t;
        let Some(ty_node) = callee.ty() else { return };
        let text = ctx.file.text.as_bytes();
        let mut end = ty_node.end();
        while text.get(end as usize) == Some(&b' ') {
            end += 1;
        }
        if text.get(end as usize) == Some(&b')') {
            end += 1;
        }
        let edits = invoked_target(node, target);
        ctx.report_fix(
            "RedundantImmediateDelegateInvocation",
            callee.start()..end,
            "The cast creates a delegate only to invoke it immediately",
            Safety::Safe,
            edits,
        );
    }
}

fn redundant_spread<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr() else { return };
    if !expr.is(Kind::ArrayCreationExpression) {
        return;
    }
    let Some(ty) = expr.ty() else { return };
    let ranks: Vec<Node<'a>> = ty.find_all(Kind::ArrayRankSpecifier).collect();
    let [rank] = ranks[..] else { return };
    if rank.has(Kind::Comma) {
        return;
    }
    let empty = rank.first_named().and_then(|sz| ctx.model.constant(sz)).and_then(cslint_lint::semantic::symbol::Const::as_int) == Some(0);
    if empty {
        ctx.report_fix("RedundantSpreadElement", node.range(), "Spreading an empty array does nothing", Safety::Safe, vec![without_element(node)]);
    }
}

fn redundant_empty_with<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.args().next().is_none() && node.child(Field::Arguments).is_some() {
        ctx.report_fix("RedundantEmptyWithElement", node.range(), "An empty `with()` element has no effect", Safety::Safe, vec![without_element(node)]);
    }
}

fn extract_common_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let mut seen: Vec<String> = Vec::new();
    let mut reported: Vec<String> = Vec::new();
    for sub in node.find_all(Kind::Subpattern) {
        let Some(name) = sub.name().filter(|n| n.is(Kind::MemberAccessExpression)) else { continue };
        let Some(prefix) = name.expr() else { continue };
        let key = prefix.text().to_string();
        if seen.contains(&key) {
            if !reported.contains(&key) {
                let subs: Vec<Node<'a>> = node.find_all(Kind::Subpattern).collect();
                let edits = (|| {
                    let parts: Option<Vec<String>> = subs
                        .iter()
                        .map(|sub| {
                            let name = sub.name().filter(|n| n.is(Kind::MemberAccessExpression))?;
                            let prefix = name.expr()?;
                            if prefix.text() != key {
                                return None;
                            }
                            let text = sub.text();
                            let rest = text.strip_prefix(&key)?.strip_prefix('.')?;
                            Some(rest.to_string())
                        })
                        .collect();
                    let parts = parts?;
                    if parts.len() < 2 {
                        return None;
                    }
                    Some(vec![replace(node, format!("{{ {key}: {{ {} }} }}", parts.join(", ")))])
                })()
                .unwrap_or_default();
                ctx.report_fix("ExtractCommonPropertyPattern", prefix.range(), format!("Extract the common property pattern `{key}`"), Safety::Safe, edits);
                reported.push(key);
            }
        } else {
            seen.push(key);
        }
    }
}

fn conditional_method_skipped<'a>(ctx: &Ctx<'a, '_>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    let mut attrs = m.attributes().iter().filter(|a| a.is("ConditionalAttribute") || a.is("System.Diagnostics.ConditionalAttribute")).peekable();
    if attrs.peek().is_none() {
        return false;
    }
    let any_defined =
        attrs.any(|a| a.const_arg(0).and_then(cslint_lint::semantic::symbol::Const::as_str).is_some_and(|sym| ctx.project.info.defines.contains(sym)));
    !any_defined
}

fn partial_method_missing<'a>(ctx: &Ctx<'a, '_>, m: cslint_lint::semantic::symbol::MemberRef<'a>, node: Node<'a>) -> bool {
    if !m.flags.has(Flags::PARTIAL) || !m.ty.is_void() {
        return false;
    }
    let Some(decl) = m.decl else { return false };
    if decl.find_all(Kind::AttributeList).next().is_some() {
        return false;
    }
    if decl.modifiers().any(|modifier| matches!(modifier.text(), "public" | "private" | "protected" | "internal" | "static")) {
        return false;
    }
    let Some(sig) = method_sig(decl) else { return false };
    !type_members(ctx, node)
        .into_iter()
        .any(|n| n.is(Kind::MethodDeclaration) && n.body().is_some() && n.has_modifier("partial") && method_sig(n).as_deref() == Some(sig.as_str()))
}

fn invocation_skipped<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if conditional_method_skipped(ctx, m) {
        ctx.report("InvocationIsSkipped", node.range(), format!("`{}` is conditional and its condition is not defined", m.name));
    } else if partial_method_missing(ctx, m, node) {
        ctx.report("InvocationIsSkipped", node.range(), format!("Partial method `{}` has no implementation", m.name));
    }
}

fn tuple_component_name<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let text = name.text();
    let Some(digits) = text.strip_prefix("Item") else { return };
    let Ok(index) = digits.parse::<usize>() else { return };
    if index == 0 {
        return;
    }
    let Some(receiver) = node.expr() else { return };
    let ty = ctx.model.ty(receiver);
    if let cslint_lint::semantic::ty::TyKind::Tuple(elements, names) = ty.kind {
        if index <= elements.len() {
            if let Some(Some(actual)) = names.get(index - 1).copied() {
                if actual != text {
                    // `(t.Item1, 2)` takes its name from here.
                    let names = node.parent().is_some_and(|p| {
                        p.is(Kind::Argument) && p.name().is_none() && p.parent_kind() == Kind::TupleExpression
                            || p.is(Kind::AnonymousObjectMember) && p.name().is_none()
                    });
                    let edits = if names { vec![] } else { vec![replace(name, actual)] };
                    ctx.report_fix(
                        "PreferExplicitlyProvidedTupleComponentName",
                        name.range(),
                        format!("Use the explicit tuple name `{actual}` instead of `{text}`"),
                        Safety::Safe,
                        edits,
                    );
                }
            }
        }
    }
}

fn raw_string_simplify<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let text = node.text();
    let Some(inner) = text.strip_prefix("\"\"\"").and_then(|t| t.strip_suffix("\"\"\"")) else { return };
    if inner.contains('\n') || inner.contains('"') || inner.contains('\\') {
        return;
    }
    ctx.report_fix(
        "RawStringCanBeSimplified",
        node.range(),
        "This raw string can be written as a regular string",
        Safety::Safe,
        vec![replace(node, format!("\"{inner}\""))],
    );
}

fn using_initializer_context<'a>(node: Node<'a>) -> bool {
    let mut in_initializer = false;
    for a in node.ancestors() {
        if a.is(Kind::InitializerExpression) && a.parent().is_some_and(|p| p.is(Kind::ObjectCreationExpression)) {
            in_initializer = true;
        }
        if a.is(Kind::UsingStatement) {
            return in_initializer && !a.child(Field::Body).is_some_and(|b| b.contains(node));
        }
        if a.is(Kind::LocalDeclarationStatement) {
            return false;
        }
        if a.kind().is_member_declaration() || a.kind().is_function_boundary() {
            return false;
        }
    }
    false
}

fn using_object_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !using_initializer_context(node) {
        return;
    }
    let may_throw = match ctx.model.call(node) {
        Some(m) => match m.decl {
            Some(decl) => decl.body().is_some_and(|b| b.walk_same_function().any(|n| n.is_any(&[Kind::ThrowStatement, Kind::ThrowExpression]))),
            None => true,
        },
        None => true,
    };
    if may_throw {
        let using = node.ancestors().find(|a| a.is(Kind::UsingStatement));
        let edits = using
            .map(|u| {
                let name = cslint_rules_base::edits::fresh_name(u, "value");
                let line = ctx.file.line_range(u.line());
                let indent = ctx.file.indent_at(u.start());
                let nl = ctx.file.newline();
                vec![insert(line.start, format!("{indent}var {name} = {};{nl}", node.text())), replace(node, name.as_str())]
            })
            .unwrap_or_default();
        ctx.report_fix(
            "UsingStatementResourceInitializationExpression",
            node.range(),
            "Move this call before `using` so the resource is disposed if it throws",
            Safety::Suggestion,
            edits,
        );
    }
}

fn lock_target_text<'a>(ctx: &Ctx<'a, '_>, lock_node: Node<'a>) -> Option<(String, Node<'a>)> {
    let expr = lock_node.expr()?;
    let _ = ctx;
    Some((expr.unparen().text().to_string(), expr))
}

fn collect_lock_edges<'a>(
    ctx: &Ctx<'a, '_>,
    root: Node<'a>,
    held: &mut Vec<String>,
    stack: &mut Vec<Node<'a>>,
    edges: &mut std::collections::HashMap<String, Vec<String>>,
    locks: &mut Vec<(String, Node<'a>)>,
) {
    let Some(t) = ctx.model.enclosing_type(root) else { return };
    if let Some(body) = root.body() {
        walk_lock_edges(ctx, t, body, held, stack, edges, locks);
    } else {
        walk_lock_edges(ctx, t, root, held, stack, edges, locks);
    }
}

fn walk_lock_edges<'a>(
    ctx: &Ctx<'a, '_>,
    t: cslint_lint::semantic::symbol::TypeRef<'a>,
    node: Node<'a>,
    held: &mut Vec<String>,
    stack: &mut Vec<Node<'a>>,
    edges: &mut std::collections::HashMap<String, Vec<String>>,
    locks: &mut Vec<(String, Node<'a>)>,
) {
    if node.is(Kind::LockStatement) {
        let Some((target, expr)) = lock_target_text(ctx, node) else { return };
        locks.push((target.clone(), expr));
        for h in held.iter() {
            if *h != target {
                edges.entry(h.clone()).or_default().push(target.clone());
            }
        }
        held.push(target);
        if let Some(body) = node.body().or_else(|| node.named().filter(|n| n.kind().is_statement()).last()) {
            walk_lock_edges(ctx, t, body, held, stack, edges, locks);
        }
        held.pop();
        return;
    }
    if node.is(Kind::InvocationExpression) {
        if let Some(m) = ctx.model.call(node).filter(|m| m.container == t) {
            if let Some(decl) = m.decl.filter(|d| d.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement])) {
                if !stack.contains(&decl) && decl.body().is_some() {
                    stack.push(decl);
                    if let Some(body) = decl.body() {
                        walk_lock_edges(ctx, t, body, held, stack, edges, locks);
                    }
                    stack.pop();
                }
            }
        }
        return;
    }
    for child in node.children() {
        walk_lock_edges(ctx, t, child, held, stack, edges, locks);
    }
}

fn inconsistent_lock_order<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let Some(decls) = t.decls.get() else { return };
    if decls.first() != Some(&node) {
        return;
    }
    let mut edges: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    let mut locks: Vec<(String, Node<'a>)> = Vec::new();
    for decl in decls {
        for member in direct_members(*decl).filter(|n| n.is(Kind::MethodDeclaration) && ctx.model.member_at(*n).is_some()) {
            let mut held = Vec::new();
            let mut stack = Vec::new();
            collect_lock_edges(ctx, member, &mut held, &mut stack, &mut edges, &mut locks);
        }
    }
    if locks.is_empty() {
        return;
    }
    let mut in_cycle: Vec<String> = Vec::new();
    for start in edges.keys() {
        let mut seen: std::collections::HashSet<&str> = std::collections::HashSet::new();
        let mut work: Vec<&str> = edges.get(start).into_iter().flatten().map(String::as_str).collect();
        let mut cyclic = false;
        while let Some(cur) = work.pop() {
            if cur == start {
                cyclic = true;
                break;
            }
            if seen.insert(cur) {
                if let Some(next) = edges.get(cur) {
                    work.extend(next.iter().map(String::as_str));
                }
            }
        }
        if cyclic {
            in_cycle.push(start.clone());
        }
    }
    if in_cycle.is_empty() {
        return;
    }
    let mut reported: Vec<u32> = Vec::new();
    for (target, expr) in locks {
        if in_cycle.contains(&target) && !reported.contains(&expr.start()) {
            reported.push(expr.start());
            ctx.report("InconsistentOrderOfLocks", expr.range(), format!("Lock `{target}` participates in an inconsistent lock order cycle"));
        }
    }
}

fn lock_body_mentions_field<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    node.walk().any(|n| n.is(Kind::Identifier) && ctx.model.sym(n) == Sym::Member(m))
}

fn read_access_double_check<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body() else { return };
    let Some(owner) = function_owner(node) else { return };
    let mut non_volatile_reported: Vec<MemberRef<'a>> = Vec::new();
    for (n, _info) in ctx.model.nodes() {
        if !n.is(Kind::AssignmentExpression) || n.op() != "=" || !body.contains(n) {
            continue;
        }
        let Some(left) = n.left().map(Node::unparen) else { continue };
        let Sym::Member(m) = ctx.model.sym(left) else { continue };
        if m.kind != MemberKind::Field {
            continue;
        }
        let inner_check = body.walk().any(|x| x.is(Kind::IfStatement) && x.condition().is_some_and(|c| lock_body_mentions_field(ctx, c, m)));
        let outer_check = owner
            .walk_same_function()
            .any(|x| x.is(Kind::IfStatement) && x.start() < node.start() && x.condition().is_some_and(|c| lock_body_mentions_field(ctx, c, m)));
        if !inner_check || !outer_check {
            continue;
        }
        if !m.flags.has(Flags::VOLATILE) && !non_volatile_reported.contains(&m) {
            non_volatile_reported.push(m);
            ctx.report("NonVolatileFieldInDoubleCheckLocking", left.range(), format!("Field `{}` is checked without `volatile`", m.name));
        }
        let first_write = ctx
            .model
            .nodes()
            .filter(|(x, _)| {
                x.is(Kind::AssignmentExpression) && x.op() == "=" && x.left().map(Node::unparen).is_some_and(|l| ctx.model.sym(l) == Sym::Member(m))
            })
            .map(|(x, _)| x.start())
            .min();
        if first_write.is_some_and(|first| n.start() > first) {
            ctx.report("PossibleMultipleWriteAccessInDoubleCheckLocking", left.range(), "The checked field is written in more than one place");
        }
        for (r, ri) in ctx.model.nodes() {
            if ri.sym == Sym::Member(m) && r.is(Kind::Identifier) && r.start() > n.end() && body.contains(r) && access_of(r) == Use::Read {
                ctx.report("ReadAccessInDoubleCheckLocking", r.range(), "The checked field is read before it is fully initialized");
                return;
            }
        }
    }
}

fn one_statement<'a>(body: Node<'a>) -> Option<Node<'a>> {
    let stmts: Vec<Node<'a>> = body.named().filter(|n| n.kind().is_statement()).collect();
    let [only] = stmts.as_slice() else { return None };
    Some(*only)
}

fn redundant_overload<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.kind != MemberKind::Method {
        return;
    }
    let Some(body) = node.body() else { return };
    let call = if body.is(Kind::ArrowExpressionClause) {
        body.expr()
    } else if body.is(Kind::Block) {
        one_statement(body).and_then(|s| if s.is(Kind::ExpressionStatement) || s.is(Kind::ReturnStatement) { s.expr() } else { None })
    } else {
        None
    };
    let Some(call) = call.filter(|c| c.is(Kind::InvocationExpression)) else { return };
    let Some(target) = ctx.model.call(call) else { return };
    if target == m || target.kind != MemberKind::Method || target.name != m.name || target.container != m.container {
        return;
    }
    if target.params.len() <= m.params.len() {
        return;
    }
    let args: Vec<Node<'a>> = call.args().filter_map(Node::expr).collect();
    if args.len() != target.params.len() {
        return;
    }
    for (i, own) in m.params.iter().enumerate() {
        let arg = args[i].unparen();
        if !arg.is(Kind::Identifier) || arg.text() != own.name {
            return;
        }
    }
    for (i, arg) in args.iter().enumerate().skip(m.params.len()) {
        let tp = &target.params[i];
        if !tp.is_optional() {
            return;
        }
        let Some(value) = ctx.model.constant(*arg) else { return };
        if tp.default.as_ref() != Some(value) {
            return;
        }
    }
    if !ctx.model.enclosing_type(node).is_some_and(|t| t.members().named(m.name).iter().any(|x| std::ptr::eq(*x, target))) {
        return;
    }
    if let Some(name) = node.name() {
        let id = format!("RedundantOverload.{}", suffix(m.access));
        ctx.report(&id, name, format!("`{}` only forwards to another overload", m.name));
    }
}

fn has_plain_format_item(format: &str, arg_index: usize) -> bool {
    let bytes = format.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'{' {
            i += 1;
            continue;
        }
        if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
            i += 2;
            continue;
        }
        let start = i + 1;
        let mut j = start;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > start {
            if let Ok(idx) = format[start..j].parse::<usize>() {
                if j < bytes.len() && bytes[j] == b'}' && idx == arg_index {
                    return true;
                }
                if j < bytes.len() && bytes[j] == b',' {
                    let mut k = j + 1;
                    while k < bytes.len() && bytes[k] != b'}' {
                        if bytes[k] == b':' {
                            return false;
                        }
                        k += 1;
                    }
                    if k < bytes.len() && idx == arg_index {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

fn format_specifier_in_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Format" || m.container.namespace != "System" || m.container.name != "String" {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let [format, rest @ ..] = args.as_slice() else { return };
    let Some(cslint_lint::semantic::symbol::Const::Str(format_text)) = ctx.model.constant(*format) else { return };
    for (index, arg) in rest.iter().enumerate() {
        if !has_plain_format_item(format_text, index) {
            continue;
        }
        let arg = arg.unparen();
        if !arg.is(Kind::InvocationExpression) {
            continue;
        }
        let Some(call) = ctx.model.call(arg) else { continue };
        if call.name != "ToString" || call.params.len() != 1 {
            continue;
        }
        let to_string_args: Vec<Node<'a>> = arg.args().filter_map(Node::expr).collect();
        if to_string_args.len() != 1 || !to_string_args[0].is(Kind::StringLiteral) {
            continue;
        }
        let Some(callee) = arg.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { continue };
        let Some(name) = callee.name() else { continue };
        let mut start = name.start().saturating_sub(1);
        while start > 0 && ctx.file.text.as_bytes().get(start as usize) == Some(&b' ') {
            start -= 1;
        }
        if ctx.file.text.as_bytes().get(start as usize) != Some(&b'.') {
            start = name.start();
        }
        let item = format!("{{{index}}}");
        let specifier = to_string_args[0].text().trim_matches('"');
        let simple =
            format.is(Kind::StringLiteral) && format.text().starts_with('"') && format.text().matches(&item).count() == 1 && !format_text.contains("{{");
        let formats = callee.expr().is_some_and(|r| ctx.model.ty(r).is_numeric()) && specifier.chars().all(|c| c.is_ascii_alphanumeric() || ".,#".contains(c));
        let edits = if simple && formats {
            let at = format.start() + format.text().find(&item).unwrap_or(0) as u32 + item.len() as u32 - 1;
            vec![insert(at, format!(":{specifier}")), delete(start..arg.end())]
        } else {
            vec![]
        };
        ctx.report_fix("UseFormatSpecifierInFormatString", start..arg.end(), "Put the format specifier in the format string placeholder", Safety::Safe, edits);
    }
}

fn closure_body_expr<'a>(body: Node<'a>) -> Option<Node<'a>> {
    if body.is(Kind::Block) {
        let stmt = single_statement(body)?;
        if stmt.is(Kind::ExpressionStatement) || stmt.is(Kind::ReturnStatement) { stmt.expr() } else { None }
    } else if body.is(Kind::ArrowExpressionClause) {
        body.expr()
    } else {
        Some(body)
    }
}

fn convert_closure_method_group<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(body) = node.body() else { return };
    let Some(expr) = closure_body_expr(body) else { return };
    if !expr.is(Kind::InvocationExpression) {
        return;
    }
    let Some(m) = ctx.model.call(expr) else { return };
    // A method group must match the delegate: no omitted arguments, no discarded result.
    let Some(invoke) = ctx.model.converted(node).def().and_then(|d| d.invoke()) else { return };
    if invoke.ty.is_void() != m.ty.is_void() || !m.ty.same(invoke.ty) && !ctx.project.implicit_reference(m.ty, invoke.ty) {
        return;
    }
    let extension = m.is_extension() && expr.expr().and_then(Node::expr).is_some_and(|r| !matches!(ctx.model.sym(r), Sym::Type(_)));
    if m.params.len() != expr.args().count() + usize::from(extension) {
        return;
    }
    let Some(callee) = expr.expr() else { return };
    // A delegate value only converts to its own delegate type, not to another delegate with the same shape.
    if ctx.model.local(callee).is_some() || ctx.model.ty(callee).is_delegate() {
        return;
    }
    let static_callee = if callee.is(Kind::Identifier) {
        true
    } else if callee.is(Kind::MemberAccessExpression) {
        callee
            .expr()
            .is_some_and(|r| r.is(Kind::This) || matches!(ctx.model.sym(r), Sym::Type(_)) || ctx.model.local(r).is_some_and(|l| !node.contains(l.decl)))
    } else {
        false
    };
    if !static_callee {
        return;
    }
    let params: Vec<&str> = node.params().filter_map(|p| p.name()).map(|n| n.text()).collect();
    let args: Vec<Node<'a>> = expr.args().filter_map(Node::expr).collect();
    if args.len() != params.len() {
        return;
    }
    let offset = usize::from(extension);
    for (i, (arg, pname)) in args.iter().zip(params.iter()).enumerate() {
        let arg = arg.unparen();
        if !arg.is(Kind::Identifier) || arg.text() != *pname {
            return;
        }
        let Some(param) = m.params.get(i + offset) else { return };
        if !ctx.model.ty(arg).same(param.ty) {
            return;
        }
    }
    if let Some(name) = callee_display_name(expr) {
        let mut edits = vec![Edit { range: node.range(), text: callee.text().to_string() }];
        // Restating the declared type keeps this apart from a fix that writes `var`: an overloaded method has no type of its own.
        let declaration = node.outer_paren().parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent);
        if let Some(t) = declaration.and_then(Node::ty) {
            let overloaded = ctx.model.call(expr).is_none_or(|m| ctx.project.lookup(m.container.self_ty(), m.name).len() > 1);
            if t.is(Kind::ImplicitType) && overloaded {
                edits.clear();
            } else {
                edits.push(cslint_lint::replace(t, t.text()));
            }
        }
        ctx.report_fix("ConvertClosureToMethodGroup", name, "Use a method group instead of this lambda", Safety::Suggestion, edits);
    }
}

fn join_null_check<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(cond) = node.condition() else { return };
    if !cond.is(Kind::BinaryExpression) || cond.op() != "==" {
        return;
    }
    let (Some(left), Some(right), Some(op)) = (cond.left(), cond.right(), cond.operator()) else { return };
    let checked = if right.is(Kind::NullLiteral) {
        left.unparen()
    } else if left.is(Kind::NullLiteral) {
        right.unparen()
    } else {
        return;
    };
    let Some(cons) = node.child(Field::Consequence).and_then(single_statement) else { return };
    if !cons.is(Kind::ThrowStatement) {
        return;
    }
    let Some(next) = node.next_named() else { return };
    if !next.is(Kind::ExpressionStatement) {
        return;
    }
    let Some(assign) = next.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=") else { return };
    let Some(rhs) = assign.right() else { return };
    if rhs.unparen().text() != checked.text() || ctx.model.ty(checked).is_any_pointer() {
        return;
    }
    let end = right.end().max(op.end());
    let ty = ctx.model.ty(checked);
    let plain =
        node.child(Field::Alternative).is_none() && (ty.is_string() || ctx.project.lookup(ty, "op_Equality").is_empty()) && ty.is_known() && !ty.has_error();
    let thrown = cons.expr().filter(|_| plain && node.parent_kind() == Kind::Block && rhs.is(Kind::Identifier));
    let edits = thrown.map_or(vec![], |e| vec![delete(whole_lines(node)), insert(rhs.end(), format!(" ?? throw {}", e.text()))]);
    ctx.report_fix("JoinNullCheckWithUsage", op.start()..end, "A null check can be merged into the following assignment", Safety::Safe, edits);
}

fn conditional_null_coalescing<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(cond) = node.condition().filter(|c| c.is(Kind::IsPatternExpression)) else { return };
    let Some(source) = cond.expr() else { return };
    let Some(pattern) = cond.child(Field::Pattern).filter(|p| p.is(Kind::DeclarationPattern)) else { return };
    let Some(var) = pattern.name() else { return };
    let Some(ty) = pattern.ty() else { return };
    let source_ty = ctx.model.ty(source);
    let Some(under) = source_ty.nullable_underlying() else { return };
    if !under.same(ctx.model.ty(ty)) {
        return;
    }
    let Some(consequence) = node.child(Field::Consequence) else { return };
    let cons = consequence.unparen();
    if !cons.is(Kind::Identifier) || cons.text() != var.text() {
        return;
    }
    let other = node.child(Field::Alternative).map(|a| {
        if a.is_any(&[Kind::ConditionalExpression, Kind::AssignmentExpression, Kind::LambdaExpression]) {
            format!("({})", a.text())
        } else {
            a.text().to_string()
        }
    });
    let edits = other.map(|o| replace_operation(node, &format!("{} ?? {o}", source.text()))).into_iter().collect();
    ctx.report_fix("ReplaceConditionalExpressionWithNullCoalescing", var, "Rewrite this null check with `??`", Safety::Safe, edits);
}

fn replace_with_of_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Cast" || m.container.namespace != "System.Linq" || m.container.name != "Enumerable" || node.args().next().is_some() {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr().filter(|e| e.is(Kind::InvocationExpression)) else { return };
    let Some(w) = ctx.model.call(receiver) else { return };
    if w.name != "Where" || w.container.namespace != "System.Linq" || w.container.name != "Enumerable" {
        return;
    }
    let Some(lambda) = receiver.args().next().and_then(Node::expr).filter(|e| e.is(Kind::LambdaExpression)) else { return };
    let Some(param) = lambda.params().next().and_then(|p| p.name()) else { return };
    let Some(body) = lambda.body() else { return };
    let Some(expr) = closure_body_expr(body) else { return };
    let (tested, source_text) = if expr.is(Kind::IsPatternExpression) {
        let Some(pat) = expr.child(Field::Pattern).filter(|p| p.is(Kind::TypePattern)) else { return };
        let Some(source) = expr.expr().map(Node::unparen) else { return };
        let Some(ty_node) = pat.ty().or_else(|| pat.first_named()) else { return };
        (ty_node, source.text())
    } else if expr.is(Kind::IsExpression) {
        let Some(source) = expr.expr().map(Node::unparen) else { return };
        let Some(ty_node) = expr.ty() else { return };
        (ty_node, source.text())
    } else {
        return;
    };
    if source_text.is_empty() || source_text != param.text() {
        return;
    }
    let tested_ty = ctx.model.ty(tested);
    let cast_result = ctx.model.ty(node);
    let element =
        ctx.model.info(node).and_then(|i| i.type_args.first().copied()).or_else(|| cast_result.element()).or_else(|| cast_result.args().first().copied());
    let Some(element) = element else { return };
    if !tested_ty.same(element) {
        return;
    }
    if let Some(name) = callee.name() {
        let edits = receiver
            .expr()
            .and_then(Node::expr)
            .zip(name.find(Kind::TypeArgumentList))
            .map(|(source, types)| replace(node, format!("{}.OfType{}()", source.text(), types.text())))
            .into_iter()
            .collect();
        ctx.report_fix("ReplaceWithOfType", name, "Replace `Where(... is ...).Cast<T>()` with `OfType<T>()`", Safety::Safe, edits);
    }
}

fn switch_case_pattern_variable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(pattern) = node.child(Field::Pattern).filter(|p| p.is(Kind::DeclarationPattern)) else { return };
    let Some(name) = pattern.name() else { return };
    let Some(ty_node) = pattern.ty() else { return };
    let ty = ctx.model.ty(ty_node);
    let Some(switch) = node.ancestor(Kind::SwitchStatement) else { return };
    let Some(subject) = switch.expr() else { return };
    let Some(section) = node.parent() else { return };
    let repeated = section.walk().any(|n| {
        n.is(Kind::CastExpression)
            && n.ty().is_some_and(|t| ctx.model.ty(t).same(ty))
            && n.expr().is_some_and(|e| e.unparen().text() == subject.unparen().text())
    });
    if repeated {
        let end = ty_node.end();
        let mut edits: Vec<Edit> = vec![replace(name, name.text())];
        edits.extend(
            section
                .walk()
                .filter(|n| {
                    n.is(Kind::CastExpression)
                        && n.ty().is_some_and(|t| ctx.model.ty(t).same(ty))
                        && n.expr().is_some_and(|e| e.unparen().text() == subject.unparen().text())
                })
                .map(|n| replace(n, name.text())),
        );
        ctx.report_fix(
            "UseSwitchCasePatternVariable",
            node.start()..end,
            format!("Use the pattern variable `{}` instead of casting", name.text()),
            Safety::Safe,
            edits,
        );
    }
}

fn unsigned_right_shift<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let target = ctx.model.ty(node);
    if !matches!(target.special(), Special::Int32 | Special::Int64) {
        return;
    }
    let Some(inner) = node.expr().map(Node::unparen) else { return };
    if !inner.is(Kind::BinaryExpression) || inner.op() != ">>" {
        return;
    }
    let Some(left) = inner.left().map(Node::unparen) else { return };
    if !left.is(Kind::CastExpression) {
        return;
    }
    let cast_ty = ctx.model.ty(left);
    let width_ok = matches!((target.special(), cast_ty.special()), (Special::Int32, Special::UInt32) | (Special::Int64, Special::UInt64));
    if width_ok {
        let shifted = left.expr().map(Node::unparen).filter(|v| ctx.model.ty(*v).same(target) && ctx.project.info.lang_version.at_least(11));
        let edits = shifted.zip(inner.right()).map(|(v, by)| replace_operation(node, &format!("{} >>> {}", receiver(v), by.text()))).into_iter().collect();
        ctx.report_fix("UseUnsignedRightShiftOperator", node.range(), "Use the `>>>` operator for an unsigned right shift", Safety::Safe, edits);
    }
}

fn copy_tuple_with<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let args: Vec<Node<'a>> = node.children().filter(|c| c.is(Kind::Argument)).collect();
    if args.len() < 2 {
        return;
    }
    struct ArgInfo<'a> {
        arg: Node<'a>,
        receiver: Option<String>,
        direct_name: Option<String>,
    }
    let infos: Vec<ArgInfo> = args
        .iter()
        .map(|arg| {
            let name = arg.name().map(|n| n.text());
            let recv = arg.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| {
                let member = e.name()?.text();
                if Some(member) != name {
                    return None;
                }
                let r = e.expr()?;
                if !r.is(Kind::Identifier) || ctx.model.ty(r).tuple_elements().is_none() {
                    return None;
                }
                Some(r.text().to_string())
            });
            ArgInfo { arg: *arg, receiver: recv.clone(), direct_name: name.map(str::to_string) }
        })
        .collect();
    for info in &infos {
        let Some(recv) = &info.receiver else { continue };
        let changed = infos.iter().any(|o| o.receiver.as_deref() != Some(recv.as_str()));
        if changed {
            let _ = &info.direct_name;
            let edits = (|| {
                if infos.iter().any(|o| o.receiver.as_deref().is_some_and(|r| r != recv.as_str())) {
                    return None;
                }
                let changed: Vec<String> = infos
                    .iter()
                    .filter(|o| o.receiver.as_deref() != Some(recv.as_str()))
                    .map(|o| Some(format!("{} = {}", o.arg.name()?.text(), o.arg.expr()?.text())))
                    .collect::<Option<Vec<_>>>()?;
                Some(vec![replace(node, format!("{recv} with {{ {} }}", changed.join(", ")))])
            })()
            .unwrap_or_default();
            ctx.report_fix("UseWithExpressionToCopyTuple", info.arg.range(), "Copy the tuple with a `with` expression instead", Safety::Safe, edits);
            return;
        }
    }
}

fn with_instead_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(init) = node.child(Field::Initializer).filter(|i| i.named().next().is_some()) else { return };
    let Some(expr) = node.expr() else { return };
    let creation = expr.unparen();
    if !creation.is(Kind::ObjectCreationExpression) || creation.args().next().is_some() {
        return;
    }
    if creation.child(Field::Initializer).is_some_and(|i| i.named().next().is_some()) {
        return;
    }
    let between = &ctx.file.text[expr.end() as usize..init.start() as usize];
    if let Some(offset) = find_word(between, "with") {
        let start = expr.end() + offset as u32;
        ctx.report_fix(
            "WithExpressionInsteadOfInitializer",
            start..start + 4,
            "Use an object initializer on the new expression",
            Safety::Safe,
            if creation == expr && creation.child(Field::Initializer).is_none() {
                vec![Edit { range: expr.end()..init.start(), text: " ".to_string() }]
            } else {
                Vec::new()
            },
        );
    }
}

/// `var (a, (b, _))` for a tuple made only of `var` declarations and discards.
fn joined_designation<'a>(ctx: &Ctx<'a, '_>, tuple: Node<'a>) -> Option<String> {
    let mut parts = Vec::new();
    for arg in tuple.children().filter(|c| c.is(Kind::Argument)) {
        if arg.name().is_some() {
            return None;
        }
        let element = arg.expr()?;
        parts.push(match element.kind() {
            Kind::TupleExpression => joined_designation(ctx, element)?,
            Kind::DeclarationExpression if element.ty().is_some_and(|t| t.is(Kind::ImplicitType)) => {
                ctx.file.text[element.ty()?.end() as usize..element.end() as usize].trim().to_string()
            }
            Kind::Identifier if element.text() == "_" && ctx.model.local(element).is_none() && ctx.model.sym(element).member().is_none() => "_".to_string(),
            _ => return None,
        });
    }
    Some(format!("({})", parts.join(", ")))
}

fn arrange_var_deconstruction<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let Some(left) = node.left().filter(|l| l.is(Kind::TupleExpression)) else { return };
    let mut vars = left.walk().filter(|n| n.is(Kind::ImplicitType));
    let (Some(first), Some(_)) = (vars.next(), vars.next()) else { return };
    let Some(joined) = joined_designation(ctx, left) else { return };
    let edits = vec![Edit { range: left.range(), text: format!("var {joined}") }];
    ctx.report_fix("ArrangeVarKeywordsInDeconstructingDeclaration", first, "Use a single `var` for this deconstruction declaration", Safety::Safe, edits);
}

fn arrange_default_not_evident<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let def = right.unparen();
    if !def.is(Kind::DefaultExpression) {
        return;
    }
    let Some(ty_node) = def.ty() else { return };
    let target_ty = ctx.model.ty(left.unparen());
    if !target_ty.same(ctx.model.ty(ty_node)) {
        return;
    }
    let text = ctx.file.text.as_bytes();
    let mut start = ty_node.start();
    while start > def.start() && text.get(start as usize - 1) != Some(&b'(') {
        start -= 1;
    }
    if start == 0 || text.get(start as usize - 1) != Some(&b'(') {
        return;
    }
    start -= 1;
    let mut end = ty_node.end();
    while end < def.end() && text.get(end as usize) != Some(&b')') {
        end += 1;
    }
    if end >= def.end() {
        return;
    }
    let range = start..end + 1;
    ctx.report_fix(
        "ArrangeDefaultValueWhenTypeNotEvident",
        range.clone(),
        "Remove the redundant type argument from `default`",
        Safety::Safe,
        vec![Edit { range, text: String::new() }],
    );
}

fn computed_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(list) = node.child(Field::Accessors) else { return };
    let accessors: Vec<Node<'a>> = list.find_all(Kind::AccessorDeclaration).collect();
    let [getter] = accessors.as_slice() else { return };
    if !getter.name().is_some_and(|n| n.is(Kind::KwGet)) || getter.body().is_some() {
        return;
    }
    let Some(init) = node.child(Field::Value) else { return };
    if ctx.model.constant(init).is_none() {
        return;
    }
    // A struct's default value has a default backing field but would compute the initializer.
    let class = ctx.model.enclosing_type(node).is_some_and(|t| t.is_class());
    let written = ctx.model.member_at(node).is_some_and(|m| ctx.usage.member(m).writes > 0 || ctx.usage.member(m).by_ref);
    let edits = if class && !written { vec![cslint_lint::Edit { range: list.start()..node.end(), text: format!("=> {};", init.text()) }] } else { vec![] };
    let message = "Replace this stored auto-property with a computed property";
    ctx.report_fix("ReplaceAutoPropertyWithComputedProperty", list, message, Safety::Safe, edits);
}

fn constructor_to_initializers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.params().next().is_some() || node.child(Field::Initializer).is_some() || node.find(Kind::AttributeList).is_some() {
        return;
    }
    let Some(m) = ctx.model.member_at(node) else { return };
    if m.container.kind == TypeKind::Struct {
        return;
    }
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return };
    let stmts: Vec<Node<'a>> = body.named().filter(|n| n.kind().is_statement()).collect();
    if stmts.is_empty() {
        return;
    }
    for stmt in &stmts {
        if !stmt.is(Kind::ExpressionStatement) {
            return;
        }
        let Some(assign) = stmt.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=") else { return };
        let Some(left) = assign.left().map(Node::unparen) else { return };
        let Some(rhs) = assign.right() else { return };
        let Sym::Member(field) = ctx.model.sym(left) else { return };
        if field.container != m.container || !matches!(field.kind, MemberKind::Field | MemberKind::Property) {
            return;
        }
        if field.decl.and_then(|d| d.child(Field::Value)).is_some() {
            return;
        }
        if ctx.model.constant(rhs).is_none() && !rhs.is(Kind::CollectionExpression) {
            return;
        }
    }
    if let Some(name) = node.name() {
        let mut edits = without_declaration(ctx, node);
        let only = m.container.members().named(".ctor").iter().filter(|c| c.decl.is_some()).count() == 1;
        let open = m.access == Access::Public || m.container.is_abstract();
        let mut set = Vec::new();
        for assign in stmts.iter().filter_map(|s| s.expr()) {
            let target = assign.left().and_then(|l| ctx.model.member(l.unparen()));
            let place = target.filter(|f| !f.is_static() && !set.contains(f) && (f.is_field() || f.flags.has(Flags::AUTO))).and_then(|f| f.decl);
            let (Some(field), Some(d), Some(value)) = (target, place.filter(|d| std::ptr::eq(d.file(), node.file())), assign.right()) else {
                edits.clear();
                break;
            };
            set.push(field);
            edits.push(insert(d.end(), if field.is_field() { format!(" = {}", value.text()) } else { format!(" = {};", value.text()) }));
        }
        // Initializers run before the constructor of the base type.
        let safety = if m.container.base().is_none_or(|b| b.is_object()) { Safety::Safe } else { Safety::Suggestion };
        let whole = only && open && edits.len() == stmts.len() + 1;
        ctx.report_fix(
            "ConvertConstructorToMemberInitializers",
            name,
            "Convert this constructor into member initializers",
            safety,
            if whole { edits } else { vec![] },
        );
    }
}

fn cast_to_variable_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(var_decl) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)) else { return };
    if !var_decl.ty().is_some_and(|t| t.is(Kind::ImplicitType)) {
        return;
    }
    let Some(init) = node.child(Field::Value).filter(|e| e.is(Kind::AsExpression)) else { return };
    let (Some(ty_node), Some(expr)) = (init.ty(), init.expr()) else { return };
    let target = ctx.model.ty(ty_node);
    let source = ctx.model.ty(expr);
    if !target.is_reference_type() || !source.is_reference_type() || target.same(source) {
        return;
    }
    if ctx.project.derives_from(source, target) {
        let declarators: Vec<Node<'a>> = var_decl.find_all(Kind::VariableDeclarator).collect();
        let name = declarators.first().and_then(|d| d.name());
        let source_expr = init.expr();
        let edits = match (declarators.as_slice(), name, source_expr) {
            ([_], Some(name), Some(source_expr)) => {
                vec![Edit { range: var_decl.range(), text: format!("{} {} = {}", ty_node.text(), name.text(), source_expr.text()) }]
            }
            _ => Vec::new(),
        };
        ctx.report_fix("CanReplaceCastWithVariableType", ty_node, "Use an explicit variable type instead of the cast", Safety::Safe, edits);
    }
}

fn more_specific_foreach<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty_node), Some(name)) = (node.ty(), node.name()) else { return };
    if ty_node.is(Kind::ImplicitType) {
        return;
    }
    let Some(source) = node.expr() else { return };
    let source_ty = ctx.model.ty(source);
    let element = source_ty
        .element()
        .or_else(|| ctx.project.implements(source_ty, "System.Collections.Generic", "IEnumerable", 1).and_then(|t| t.args().first().copied()))
        .or_else(|| ctx.project.implements(source_ty, "System.Collections.Generic", "IAsyncEnumerable", 1).and_then(|t| t.args().first().copied()));
    let Some(element) = element else { return };
    let declared = ctx.model.ty(ty_node);
    if element.same(declared) || !ctx.project.derives_from(element, declared) {
        return;
    }
    let mut spelled = cslint_rules_base::edits::spell_type(ctx, ty_node, element);
    if declared.ann == Ann::Nullable && element.is_reference_type() && !spelled.ends_with('?') {
        spelled.push('?');
    }
    ctx.report_fix(
        "MoreSpecificForeachVariableTypeAvailable",
        ty_node.start()..name.end(),
        format!("The iteration variable can be declared as the more specific type `{}`", element.display()),
        Safety::Suggestion,
        vec![replace(ty_node, spelled)],
    );
}

fn primary_parameter_field<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(decl) = node.find(Kind::VariableDeclaration) else { return };
    let declarators: Vec<Node<'a>> = decl.find_all(Kind::VariableDeclarator).collect();
    let [v] = declarators.as_slice() else { return };
    let Some(m) = ctx.model.member_at(*v) else { return };
    if m.kind != MemberKind::Field || m.access != Access::Private || m.flags.any(Flags::STATIC | Flags::CONST) {
        return;
    }
    if ctx.model.enclosing_type(node).is_none_or(|t| t.kind != TypeKind::Class) {
        return;
    }
    let Some(init) = v.child(Field::Value).map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(init).filter(|l| l.kind == LocalKind::Parameter) else { return };
    let Some(ty) = node.ancestors().find(|a| a.kind().is_type_declaration()) else { return };
    let Some(params) = ty.child(Field::Parameters).filter(|p| p.is(Kind::ParameterList)) else { return };
    if !params.contains(local.decl) {
        return;
    }
    if ctx.model.nodes().any(|(n, i)| {
        i.sym == Sym::Local(local) && n.is(Kind::Identifier) && n != local.decl.find(Kind::Identifier).unwrap_or(local.decl) && access_of(n) != Use::Read
    }) {
        return;
    }
    let mut refs = 0usize;
    for (n, info) in ctx.model.nodes() {
        if info.sym != Sym::Member(m) || !n.is(Kind::Identifier) || node.contains(n) {
            continue;
        }
        if access_of(n) != Use::Read {
            return;
        }
        refs += 1;
    }
    if refs == 0 {
        return;
    }
    // Members and other variables come before the parameter where they share its name.
    let clear = ctx.project.lookup(m.container.self_ty(), local.name).is_empty()
        && ctx.model.locals().filter(|l| l.name == local.name && ty.contains(l.decl)).count() == 1;
    let whole = m.container.decls.get().is_some_and(|d| d.len() == 1) && m.ty.same(local.ty) && local.flags.0 == 0;
    let mut edits = without_declaration(ctx, node);
    for (n, _) in ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Member(m) && n.is(Kind::Identifier) && !node.contains(*n)) {
        let at = cslint_lint::usage::access_expression(n);
        let own = at == n || at.expr().is_some_and(|e| e.is(Kind::This));
        let named = n.ancestors().any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"));
        if !own || named {
            edits.clear();
            break;
        }
        edits.push(replace(at, local.name));
    }
    ctx.report_fix(
        "ReplaceWithPrimaryConstructorParameter",
        node,
        "Replace this field with the primary constructor parameter directly",
        Safety::Safe,
        if clear && whole && edits.len() == refs + 1 { edits } else { vec![] },
    );
}

fn ty_param_usage<'a>(ty: cslint_lint::semantic::ty::Ty<'a>, p: cslint_lint::semantic::symbol::TypeParamRef<'a>, polarity: i8, mask: &mut u8) {
    use cslint_lint::semantic::ty::TyKind;
    match ty.kind {
        TyKind::Param(pr) => {
            if pr == p {
                *mask |= if polarity > 0 { 1 } else { 2 };
            }
        }
        TyKind::Named(def, args) => {
            let tps = def.type_params.get().copied().unwrap_or(&[]);
            for (i, arg) in args.iter().enumerate() {
                let variance = tps.get(i).map(|tp| tp.variance).unwrap_or(Flags(0));
                if variance.has(Flags::OUT) {
                    ty_param_usage(*arg, p, polarity, mask);
                } else if variance.has(Flags::IN) {
                    ty_param_usage(*arg, p, -polarity, mask);
                } else {
                    ty_param_usage(*arg, p, polarity, mask);
                    ty_param_usage(*arg, p, -polarity, mask);
                }
            }
        }
        TyKind::Array(e, _) | TyKind::Pointer(e) => {
            ty_param_usage(e, p, polarity, mask);
            ty_param_usage(e, p, -polarity, mask);
        }
        TyKind::Tuple(es, _) | TyKind::FnPointer(es) => {
            for e in es {
                ty_param_usage(*e, p, polarity, mask);
                ty_param_usage(*e, p, -polarity, mask);
            }
        }
        _ => {}
    }
}

fn type_parameter_variance<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if !t.decls.get().is_some_and(|d| d.first() == Some(&node)) {
        return;
    }
    let params = t.type_params.get().copied().unwrap_or(&[]);
    if params.is_empty() {
        return;
    }
    let members: Vec<_> =
        if t.is_delegate() { t.invoke().into_iter().collect() } else { t.members().all.iter().copied().filter(|m| m.container == t).collect() };
    let base_types: Vec<cslint_lint::semantic::ty::Ty<'a>> = node
        .find(Kind::BaseList)
        .into_iter()
        .flat_map(|b| b.named().collect::<Vec<_>>())
        .filter_map(|n| {
            let ty_node = if n.is(Kind::PrimaryConstructorBaseType) { n.ty()? } else { n };
            let ty = ctx.model.ty(ty_node);
            (!matches!(ty.kind, cslint_lint::semantic::ty::TyKind::Error)).then_some(ty)
        })
        .collect();
    for p in params {
        if p.variance.any(Flags::OUT | Flags::IN) {
            continue;
        }
        let Some(decl) = p.decl.filter(|d| node.contains(*d)) else { continue };
        let mut mask = 0u8;
        for base in &base_types {
            ty_param_usage(*base, p, 1, &mut mask);
        }
        for m in &members {
            match m.kind {
                MemberKind::Method => {
                    ty_param_usage(m.ty, p, 1, &mut mask);
                    for param in m.params {
                        if param.flags.has(Flags::REF) {
                            ty_param_usage(param.ty, p, 1, &mut mask);
                            ty_param_usage(param.ty, p, -1, &mut mask);
                        } else if param.flags.has(Flags::OUT) {
                            ty_param_usage(param.ty, p, 1, &mut mask);
                        } else {
                            ty_param_usage(param.ty, p, -1, &mut mask);
                        }
                    }
                }
                MemberKind::Property => {
                    ty_param_usage(m.ty, p, 1, &mut mask);
                    if m.setter.is_some() {
                        ty_param_usage(m.ty, p, -1, &mut mask);
                    }
                    for param in m.params {
                        ty_param_usage(param.ty, p, -1, &mut mask);
                    }
                }
                MemberKind::Indexer => {
                    ty_param_usage(m.ty, p, 1, &mut mask);
                    if m.setter.is_some() {
                        ty_param_usage(m.ty, p, -1, &mut mask);
                    }
                    for param in m.params {
                        ty_param_usage(param.ty, p, -1, &mut mask);
                    }
                }
                MemberKind::Event => ty_param_usage(m.ty, p, -1, &mut mask),
                _ => {
                    ty_param_usage(m.ty, p, 1, &mut mask);
                    ty_param_usage(m.ty, p, -1, &mut mask);
                }
            }
        }
        let modifier = match mask {
            1 => "out",
            2 => "in",
            _ => continue,
        };
        if let Some(name) = decl.name() {
            let simple = t.nested().is_empty() && members.iter().all(|m| m.type_params.is_empty());
            let edits = if simple { vec![insert(name.start(), format!("{modifier} "))] } else { vec![] };
            ctx.report_fix("TypeParameterCanBeVariant", name, format!("Type parameter `{}` can be declared `{modifier}`", p.name), Safety::Suggestion, edits);
        }
    }
}

fn async_enumerable_cancellation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.has(Kind::KwAwait) {
        return;
    }
    let Some(source) = node.expr() else { return };
    if source.is(Kind::InvocationExpression) && ctx.model.call(source).is_some_and(|m| m.name == "WithCancellation") {
        return;
    }
    let ty = ctx.model.ty(source);
    if ctx.project.implements(ty, "System.Collections.Generic", "IAsyncEnumerable", 1).is_none() {
        return;
    }
    let Some(owner) = function_owner(node) else { return };
    let Some(m) = ctx.model.member_at(owner) else { return };
    let token = m.params.iter().find(|p| is_cancellation_token(p.ty));
    let Some(token) = token else { return };
    if source.walk().any(|n| n.is(Kind::Identifier) && ctx.model.local(n).is_some_and(|l| l.name == token.name)) {
        return;
    }
    let edits = if source.is(Kind::Identifier) {
        vec![Edit { range: source.end()..source.end(), text: format!(".WithCancellation({})", token.name) }]
    } else {
        Vec::new()
    };
    ctx.report_fix(
        "UseCancellationTokenForIAsyncEnumerable",
        source,
        "Pass the available cancellation token with `WithCancellation`",
        Safety::Suggestion,
        edits,
    );
}

fn forward_cancellation_token<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(owner) = function_owner(node) else { return };
    let Some(owner_member) = ctx.model.member_at(owner) else { return };
    if node.args().any(|arg| arg.expr().is_some_and(|e| is_cancellation_token(ctx.model.ty(e)))) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    if m.kind != MemberKind::Method {
        return;
    }
    let tokens: Vec<_> = owner_member.params.iter().filter(|p| is_cancellation_token(p.ty)).collect();
    let param_token_ok = tokens.len() == 1 && owner_member.params.last().is_some_and(|p| is_cancellation_token(p.ty));
    let mut any_token = !tokens.is_empty();
    let _ = &tokens;
    if !any_token {
        any_token = ctx.model.locals().any(|l| {
            if l.kind != LocalKind::Local || !is_cancellation_token(l.ty) || !owner.contains(l.decl) || l.decl.start() >= node.start() {
                return false;
            }
            let Some(stmt) = l.decl.parent().and_then(Node::parent).filter(|p| p.is(Kind::LocalDeclarationStatement)) else { return false };
            stmt.parent().is_some_and(|block| block.is(Kind::Block) && block.contains(node))
        });
    }
    let extension_receiver = m.is_extension()
        && node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(|e| e.expr()).is_some_and(|r| !matches!(ctx.model.sym(r), Sym::Type(_)));
    let supplied = node.args().count() + usize::from(extension_receiver);
    let target_accepts_omitted =
        m.params.last().is_some_and(|p| is_cancellation_token(p.ty)) && supplied < m.params.len() && m.params[supplied..].iter().all(|p| p.is_optional());
    let overload_ct = m.container.members().all.iter().any(|other| {
        if other.name != m.name || other.kind != MemberKind::Method || std::ptr::eq(*other, m) {
            return false;
        }
        if other.params.len() != m.params.len() + 1 || !other.params.last().is_some_and(|p| is_cancellation_token(p.ty)) {
            return false;
        }
        m.params.iter().zip(other.params.iter()).all(|(a, b)| a.ty.same(b.ty))
    });
    let edits = tokens.first().filter(|_| param_token_ok).map(|token| {
        let named = if target_accepts_omitted && supplied + 1 < m.params.len() {
            m.params.last().map_or(String::new(), |p| format!("{}: ", p.name))
        } else {
            String::new()
        };
        let close = node.last_leaf().start();
        let comma = if node.args().next().is_some() { ", " } else { "" };
        insert(close, format!("{comma}{named}{}", token.name))
    });
    let edits: Vec<Edit> = edits.into_iter().collect();
    if param_token_ok && (target_accepts_omitted || overload_ct) {
        if let Some(token) = tokens.first() {
            ctx.report_fix(
                "CA2016",
                node,
                format!("Forward the `{}` parameter to this call or pass `CancellationToken.None`", token.name),
                Safety::Suggestion,
                edits.clone(),
            );
        }
    }
    if any_token && (target_accepts_omitted || overload_ct) {
        if let Some(name) = callee_display_name(node) {
            ctx.report_fix("MethodSupportsCancellation", name, "This method has an overload with cancellation support", Safety::Suggestion, edits);
        }
    }
}

fn async_void_rethrow<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.expr().is_some() || !node.ancestors().any(|a| a.is(Kind::CatchClause)) {
        return;
    }
    let Some(owner) = function_owner(node) else { return };
    if !owner.has_modifier("async") {
        return;
    }
    let void = ctx.model.member_at(owner).is_some_and(|m| m.ty.is_void()) || owner.ty().is_some_and(|t| t.text() == "void");
    if !void {
        return;
    }
    ctx.report("AsyncVoidThrowException", node.start()..node.start() + 5, "A rethrow from `async void` can crash the process");
}

fn if_do_to_while<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.child(Field::Alternative).is_some() {
        return;
    }
    let Some(cons) = node.child(Field::Consequence).and_then(single_statement) else { return };
    if !cons.is(Kind::DoStatement) {
        return;
    }
    let (Some(if_cond), Some(do_cond)) = (node.condition(), cons.condition()) else { return };
    if if_cond.text().replace(' ', "") != do_cond.text().replace(' ', "") {
        return;
    }
    let edits = cons.body().zip(node.children().find(|c| c.is(Kind::RParen))).map_or(vec![], |(body, close)| {
        let own_line = body.is(Kind::Block) && ctx.file.line_col(body.start()).1 as usize == ctx.file.indent_at(body.start()).len();
        let gap = if own_line { format!("{}{}", ctx.file.newline(), ctx.file.indent_at(node.start())) } else { " ".to_string() };
        vec![replace(node.first_leaf(), "while"), Edit { range: close.end()..body.start(), text: gap }, delete(body.end()..node.end())]
    });
    let message = "An `if` guarding a matching `do` loop can be a `while` loop";
    ctx.report_fix("ConvertIfDoToWhile", node.start()..node.start() + 2, message, Safety::Safe, edits);
}

fn dispose_on_using<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Dispose" || (!m.params.is_empty() && node.args().next().is_some()) {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr().map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(receiver) else { return };
    if !using_captures(local, node) {
        return;
    }
    if let Some(name) = callee.name() {
        ctx.report("DisposeOnUsingVariable", name, format!("`{}` is disposed automatically by the `using` statement", local.name));
    }
}

fn return_task_of_using<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr() else { return };
    if !expr.is(Kind::InvocationExpression) {
        return;
    }
    let Some(callee) = expr.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr().map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(receiver) else { return };
    if !using_captures(local, node) {
        return;
    }
    let Some(m) = ctx.model.call(expr) else { return };
    let task = m.ty.is_named("System.Threading.Tasks", "Task", 0)
        || m.ty.is_named("System.Threading.Tasks", "Task", 1)
        || m.ty.is_named("System.Threading.Tasks", "ValueTask", 0)
        || m.ty.is_named("System.Threading.Tasks", "ValueTask", 1);
    if task {
        let message = format!("The returned task may need `{}` after it is disposed", local.name);
        let async_fn = expr
            .ancestors()
            .find(|a| a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement, Kind::LambdaExpression, Kind::AnonymousMethodExpression]))
            .is_some_and(|f| f.has_modifier("async"));
        let edits = if async_fn { vec![replace(expr, format!("await {}", expr.text()))] } else { vec![] };
        ctx.report_fix("ReturnOfTaskProducedByUsingVariable", callee, message, Safety::Safe, edits);
    }
}

fn redundant_caller_expression_arg<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let offset = ctx.model.receiver_parameters(node, m);
    let args: Vec<Node<'a>> = node.args().collect();
    for (index, arg) in args.iter().enumerate() {
        let Some(param) = m.params.get(index + offset) else { continue };
        let Some(attr) = param.attributes.iter().find(|a| a.ty.def().is_some_and(|d| d.name.ends_with("CallerArgumentExpressionAttribute"))) else { continue };
        let Some(cslint_lint::semantic::symbol::Const::Str(target_name)) = attr.const_arg(0) else { continue };
        let Some(target_index) = m.params.iter().position(|p| p.name == target_name.as_str()) else { continue };
        let Some(target_arg) = target_index.checked_sub(offset).and_then(|i| args.get(i)) else { continue };
        let (Some(value), Some(target_expr)) = (arg.expr(), target_arg.expr()) else { continue };
        let text = value.text();
        let same = if value.is(Kind::StringLiteral) {
            ctx.model.constant(value) == Some(&cslint_lint::semantic::symbol::Const::Str(target_expr.text().to_string()))
        } else {
            text.strip_prefix("nameof(").and_then(|s| s.strip_suffix(')')).is_some_and(|s| s.trim() == target_expr.text())
        };
        if same {
            ctx.report_fix(
                "RedundantCallerArgumentExpressionDefaultValue",
                value,
                format!("`{target_name}` is already captured by `CallerArgumentExpression`"),
                Safety::Safe,
                if index + 1 == args.len() { vec![without_element(*arg)] } else { vec![] },
            );
        }
    }
}

fn always_match_subpattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.child(Field::Pattern) else { return };
    if !inner.is(Kind::RecursivePattern) || inner.ty().is_some() || inner.name().is_some() {
        return;
    }
    if inner.find(Kind::PositionalPatternClause).is_some() || inner.walk().any(|n| n.is(Kind::Subpattern)) {
        return;
    }
    let Some(outer) = node.ancestors().find(|a| a.is(Kind::RecursivePattern)) else { return };
    let Some(outer_ty_node) = outer.ty() else { return };
    let Some(def) = ctx.model.ty(outer_ty_node).def() else { return };
    let Some(prop_name) = node.name() else { return };
    let Some(prop) = def.members().named(prop_name.text()).first().copied() else { return };
    if prop.ty.is_value_type() && prop.ty.nullable_underlying().is_none() && !prop.ty.is_type_param() {
        ctx.report_fix(
            "RedundantAlwaysMatchSubpattern",
            node,
            format!("Property `{}` is non-nullable, so this subpattern always matches", prop.name),
            Safety::Safe,
            vec![without_element(node)],
        );
    }
}

fn unwrap_paren_pattern<'a>(mut p: Node<'a>) -> Node<'a> {
    while p.is(Kind::ParenthesizedPattern) {
        let Some(inner) = p.child(Field::Pattern) else { break };
        p = inner;
    }
    p
}

fn redundant_is_relational<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(inner) = node.child(Field::Pattern).map(unwrap_paren_pattern).filter(|p| p.is(Kind::RelationalPattern)) else { return };
    let (Some(is), Some(subject), Some(op), Some(operand)) = (node.operator(), node.expr(), inner.operator(), inner.expr()) else { return };
    // `object` and nullable operands need the pattern.
    if !ctx.model.ty(subject).is_numeric() {
        return;
    }
    let edits = vec![Edit { range: node.range(), text: format!("{} {} {}", subject.text(), op.text(), operand.text()) }];
    ctx.report_fix("RedundantIsBeforeRelationalPattern", is, "Use the relational operator directly instead of `is` with a pattern", Safety::Safe, edits);
}

fn redundant_fixed_pointer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(decl) = node.find(Kind::VariableDeclaration) else { return };
    let declarators: Vec<Node<'a>> = decl.find_all(Kind::VariableDeclarator).collect();
    let [v] = declarators.as_slice() else { return };
    let Some(init) = v.child(Field::Value).map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Sym::Member(field) = ctx.model.sym(init) else { return };
    if !field.flags.has(Flags::FIXED) {
        return;
    }
    let Some(local) = ctx.model.declared(*v) else { return };
    let Some(body) = node.body() else { return };
    let mut used = 0usize;
    for (n, info) in ctx.model.nodes() {
        if info.sym != Sym::Local(local) || !n.is(Kind::Identifier) || !body.contains(n) {
            continue;
        }
        used += 1;
        let receiver = n.parent().is_some_and(|p| p.is(Kind::ElementAccessExpression) && p.expr().is_some_and(|e| e.unparen() == n));
        if !receiver {
            return;
        }
    }
    if used > 0 {
        let Some(body) = node.body() else { return };
        let mut edits: Vec<Edit> = ctx
            .model
            .nodes()
            .filter(|(n, info)| info.sym == Sym::Local(local) && n.is(Kind::Identifier) && body.contains(*n))
            .map(|(n, _)| replace(n, init.text()))
            .collect();
        edits.push(delete(node.start()..body.start()));
        ctx.report_fix("RedundantFixedPointerDeclaration", *v, "A fixed buffer can be indexed directly without pinning it", Safety::Safe, edits);
    }
}

fn move_variable_into_loop_condition<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.child(Field::Value).is_some() {
        return;
    }
    let Some(decl) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)) else { return };
    let declarators: Vec<Node<'a>> = decl.find_all(Kind::VariableDeclarator).collect();
    if declarators.len() != 1 {
        return;
    }
    let Some(local_decl) = decl.parent().filter(|p| p.is(Kind::LocalDeclarationStatement)) else { return };
    if local_decl.has(Kind::KwUsing) {
        return;
    }
    let Some(next) = local_decl.next_named().filter(|n| n.is(Kind::WhileStatement)) else { return };
    let Some(cond) = next.condition() else { return };
    if !cond.is(Kind::BinaryExpression) || cond.op() != "!=" {
        return;
    }
    let (Some(left), Some(right)) = (cond.left(), cond.right()) else { return };
    let left = left.unparen();
    let right = right.unparen();
    let assign = if right.is(Kind::NullLiteral) && left.is(Kind::AssignmentExpression) {
        left
    } else if left.is(Kind::NullLiteral) && right.is(Kind::AssignmentExpression) {
        right
    } else {
        return;
    };
    if assign.op() != "=" {
        return;
    }
    let Some(target) = assign.left().map(Node::unparen).filter(|e| e.is(Kind::Identifier)) else { return };
    let Some(local) = ctx.model.local(target) else { return };
    if ctx.model.declared(node).is_none_or(|declared| declared.decl != local.decl) {
        return;
    }
    if ctx.model.nodes().any(|(n, info)| info.sym == Sym::Local(local) && n.is(Kind::Identifier) && !next.contains(n) && !local_decl.contains(n)) {
        return;
    }
    if let Some(name) = node.name() {
        let edits = if local.ty.is_reference_type() && !local.ty.is_type_param() {
            assign
                .right()
                .map(|value| vec![replace(cond, format!("{} is {{ }} {}", value.text(), name.text())), delete(whole_lines(local_decl))])
                .unwrap_or_default()
        } else {
            vec![]
        };
        ctx.report_fix("MoveVariableDeclarationInsideLoopCondition", name, "Declare this variable directly in the loop condition", Safety::Safe, edits);
    }
}

fn not_accessed_out_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(decl) = node.find(Kind::VariableDeclaration) else { return };
    let declarators: Vec<Node<'a>> = decl.find_all(Kind::VariableDeclarator).collect();
    if declarators.is_empty() || declarators.iter().any(|d| d.child(Field::Value).is_some()) {
        return;
    }
    for v in &declarators {
        let Some(local) = ctx.model.declared(*v).filter(|l| l.kind == LocalKind::Local) else { return };
        let mut out_uses = 0usize;
        for (n, info) in ctx.model.nodes() {
            if info.sym != Sym::Local(local) || !n.is(Kind::Identifier) || node.contains(n) {
                continue;
            }
            let is_out = n.parent().is_some_and(|arg| arg.is(Kind::Argument) && arg.has_modifier("out") && arg.expr().is_some_and(|e| e.unparen() == n));
            if !is_out {
                return;
            }
            out_uses += 1;
        }
        if out_uses > 0 {
            let mut edits = Vec::new();
            if declarators.len() == 1 {
                // The type keeps overload resolution and inference as they were.
                let discard = format!("{} _", decl.ty().map_or("var", |t| t.text()));
                edits.push(Edit { range: cslint_rules_base::statements::whole_lines(node), text: String::new() });
                let uses = ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && !node.contains(*n));
                edits.extend(uses.map(|(n, _)| Edit { range: n.range(), text: discard.clone() }));
            }
            ctx.report_fix(
                "NotAccessedOutParameterVariable",
                node,
                format!("`{}` is only used to discard an `out` parameter value", local.name),
                Safety::Safe,
                edits,
            );
            return;
        }
    }
}

/// `new List<T>()` and similar: creating it has no effect.
fn plain_collection<'a>(ctx: &Ctx<'a, '_>, value: Node<'a>) -> bool {
    value.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression])
        && value.args().next().is_none()
        && value.child(Field::Initializer).is_none()
        && ctx.model.ty(value).def().is_some_and(|d| d.namespace == "System.Collections.Generic" && matches!(d.origin, Origin::Metadata(_)))
}

/// The assignment starting the constructor reads the member it assigns.
fn first_value_reads<'a>(ctx: &Ctx<'a, '_>, ctor: Node<'a>, m: cslint_lint::semantic::symbol::MemberRef<'a>) -> bool {
    let value = ctor.body().and_then(|b| b.named().next()).and_then(Node::expr).and_then(Node::right);
    // Calls may read it indirectly.
    value.is_none_or(|v| v.walk().any(|n| ctx.model.sym(n) == Sym::Member(m) || n.is_any(&[Kind::InvocationExpression, Kind::This])))
}

fn member_initializer_ignored<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !((node.is(Kind::VariableDeclarator) && field_of(node).is_some()) || node.is(Kind::PropertyDeclaration)) {
        return;
    }
    let (Some(init), Some(m)) = (node.child(Field::Value), ctx.model.member_at(node)) else { return };
    if m.is_static() || m.is_const() {
        return;
    }
    let default_value = init.is(Kind::DefaultExpression)
        || init.is(Kind::NullLiteral)
        || ctx
            .model
            .constant(init)
            .is_some_and(|c| matches!(c, cslint_lint::semantic::symbol::Const::Null | cslint_lint::semantic::symbol::Const::Bool(false)) || c.is_zero());
    if default_value {
        return;
    }
    let Some(t) = ctx.model.enclosing_type(node) else { return };
    let Some(decls) = t.decls.get() else { return };
    let ctors: Vec<Node<'a>> =
        decls.iter().flat_map(|d| direct_members(*d)).filter(|n| n.is(Kind::ConstructorDeclaration) && !n.has_modifier("static")).collect();
    if ctors.is_empty() {
        return;
    }
    let overwritten = ctors.iter().all(|ctor| {
        if ctor.child(Field::Initializer).is_some() {
            return false;
        }
        let Some(body) = ctor.body().filter(|b| b.is(Kind::Block)) else { return false };
        let Some(stmt) = body.named().find(|n| n.kind().is_statement()) else { return false };
        if !stmt.is(Kind::ExpressionStatement) {
            return false;
        }
        let Some(assign) = stmt.expr().filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=") else { return false };
        let Some(left) = assign.left().map(Node::unparen) else { return false };
        ctx.model.sym(left) == Sym::Member(m)
    });
    if overwritten {
        // Creating the value must not matter, and no base constructor may read the member.
        let unread = t.base().is_none_or(|b| b.is_object());
        let unused_value = ctx.model.constant(init).is_some() || plain_collection(ctx, init);
        let mut edits = Vec::new();
        if unread && unused_value && !ctors.iter().any(|c| first_value_reads(ctx, *c, m)) {
            let head = ctx.file.text[..init.start() as usize].trim_end();
            if let Some(head) = head.strip_suffix('=') {
                let end = if node.is(Kind::PropertyDeclaration) { node.end() } else { init.end() };
                edits.push(Edit { range: head.trim_end().len() as u32..end, text: String::new() });
            }
        }
        ctx.report_fix("MemberInitializerValueIgnored", init, "This initializer is overwritten by every constructor", Safety::Safe, edits);
    }
}

fn mistaken_system_type_argument<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "IsInstanceOfType" || m.container.namespace != "System" || m.container.name != "Type" {
        return;
    }
    let Some(arg) = node.args().next().and_then(Node::expr) else { return };
    if ctx.model.ty(arg).is_named("System", "Type", 0) {
        let edits = node
            .expr()
            .filter(|e| e.is(Kind::MemberAccessExpression))
            .and_then(|e| e.name())
            .map(|name| vec![Edit { range: name.range(), text: "IsAssignableFrom".to_string() }])
            .unwrap_or_default();
        ctx.report_fix(
            "PossibleMistakenSystemTypeArgument",
            arg,
            "This argument is a `System.Type`; maybe `IsAssignableFrom` was intended",
            Safety::Suggestion,
            edits,
        );
    }
}

fn queryable_as_enumerable<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    if !m.is_extension() || matches!(m.name, "AsQueryable" | "AsEnumerable") {
        return;
    }
    let Some(first_param) = m.params.first() else { return };
    let is_enumerable =
        first_param.ty.is_named("System.Collections.Generic", "IEnumerable", 1) || first_param.ty.is_named("System.Collections", "IEnumerable", 0);
    if !is_enumerable {
        return;
    }
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let Some(receiver) = callee.expr() else { return };
    let ty = ctx.model.ty(receiver);
    let queryable =
        ctx.project.implements(ty, "System.Linq", "IQueryable", 1).is_some() || ctx.project.implements(ty, "System.Linq", "IQueryable", 0).is_some();
    if !queryable {
        return;
    }
    if let Some(name) = callee.name() {
        let edits = if ctx.project.has_type("System.Linq.Enumerable") {
            vec![replace(receiver, format!("System.Linq.Enumerable.AsEnumerable({})", receiver.text()))]
        } else {
            vec![]
        };
        let message = "This `IQueryable` is implicitly processed as an `IEnumerable`";
        ctx.report_fix("PossibleUnintendedQueryableAsEnumerable", name.start()..node.end(), message, Safety::Safe, edits);
    }
}

fn invoke_extension_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.is_extension()) else { return };
    let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
    let (Some(qualifier), Some(name)) = (callee.expr(), callee.name()) else { return };
    let args: Vec<Node<'a>> = node.args().collect();
    let Some(receiver) = args.first().and_then(|a| a.expr()) else { return };
    if !matches!(ctx.model.sym(qualifier), Sym::Type(_)) {
        return;
    }
    let mut value = receiver.unparen();
    while value.is(Kind::PostfixUnaryExpression) && value.op() == "!" {
        let Some(inner) = value.expr() else { break };
        value = inner.unparen();
    }
    if value.is_any(&[Kind::NullLiteral, Kind::DefaultExpression]) {
        return;
    }
    let ty = ctx.model.ty(receiver);
    let param = m.params[0].ty;
    // A receiver is never converted numerically or by user-defined operators.
    let converts = param.is_type_param()
        || ty.same(param)
        || match param.def() {
            Some(d) => ctx.project.as_instance_of(ty, d).is_some(),
            None => false,
        }
        || param.is_object();
    // The class must be visible without its namespace, and no instance member or other extension may win.
    let reachable = qualifier.is(Kind::Identifier) && qualifier.text() == m.container.name;
    let plain = args.iter().all(|a| a.name().is_none() && a.modifiers().next().is_none());
    let mut edits = Vec::new();
    let own = ctx.project.lookup(ty, m.name).is_empty() && !cslint_rules_base::extensions::contested(ctx, node, ty, m);
    if !(ty.is_known() && converts && reachable && plain && own) {
        return;
    }
    let simple = receiver.kind().is_literal()
        || receiver.is_any(&[Kind::Identifier, Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ElementAccessExpression, Kind::This]);
    let target = if simple { receiver.text().to_string() } else { format!("({})", receiver.unparen().text()) };
    let rest: Vec<&str> = args[1..].iter().map(|a| a.text()).collect();
    edits.push(Edit { range: node.range(), text: format!("{target}.{}({})", name.text(), rest.join(", ")) });
    // There, the shorter call would bind to `MemoryExtensions`.
    if ty.strip_nullable().element().is_some() && ctx.in_expression_tree(node) {
        edits.clear();
    }
    ctx.report_fix("InvokeAsExtensionMember", name, "Invoke this extension method in extension-member syntax", Safety::Safe, edits);
}

fn unreachable_switch_case<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(subject) = node.expr() else { return };
    let Some(local) = ctx.model.local(subject) else { return };
    if local.kind != LocalKind::Parameter {
        return;
    }
    let non_negative = local.decl.walk().any(|a| a.is(Kind::Attribute) && a.name().is_some_and(|n| attribute_simple(n) == "NonNegativeValue"));
    if !non_negative {
        return;
    }
    for label in node.walk().filter(|n| n.is(Kind::CaseLabel)) {
        let Some(pattern) = label.child(Field::Pattern).filter(|p| p.is(Kind::ConstantPattern)) else { continue };
        let Some(expr) = pattern.expr() else { continue };
        if matches!(ctx.model.constant(expr), Some(cslint_lint::semantic::symbol::Const::Int(v)) if *v < 0) {
            ctx.report("UnreachableSwitchCaseDueToIntegerAnalysis", label, "Case is unreachable for a non-negative value");
        }
    }
}

fn common_type_exists<'a>(ctx: &Ctx<'a, '_>, a: cslint_lint::semantic::ty::Ty<'a>, b: cslint_lint::semantic::ty::Ty<'a>) -> bool {
    if !a.is_known() || !b.is_known() || a.is_type_param() || b.is_type_param() {
        return true;
    }
    if ctx.project.derives_from(a, b) || ctx.project.derives_from(b, a) {
        return true;
    }
    for project in std::iter::once(ctx.project).chain(ctx.project.projects.iter().copied()) {
        if let Some(types) = project.types.get() {
            for t in types {
                let ty = t.self_ty();
                if ctx.project.derives_from(ty, a) && ctx.project.derives_from(ty, b) {
                    return true;
                }
            }
        }
    }
    ctx.project.all_interfaces(a).iter().any(|ia| ctx.project.derives_from(b, *ia))
}

fn pattern_type_node<'a>(ctx: &Ctx<'a, '_>, p: Node<'a>) -> Option<Node<'a>> {
    if p.is(Kind::TypePattern) {
        p.ty().or_else(|| p.first_named())
    } else if p.is(Kind::ConstantPattern) {
        let expr = p.expr()?.unparen();
        matches!(ctx.model.sym(expr), Sym::Type(_)).then_some(expr)
    } else {
        None
    }
}

fn collect_type_patterns<'a>(ctx: &Ctx<'a, '_>, p: Node<'a>, out: &mut Vec<Node<'a>>) {
    if p.is(Kind::AndPattern) {
        if let Some(l) = p.left() {
            collect_type_patterns(ctx, l, out);
        }
        if let Some(r) = p.right() {
            collect_type_patterns(ctx, r, out);
        }
    } else if let Some(n) = pattern_type_node(ctx, p) {
        out.push(n);
    }
}

fn type_node_ty<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> cslint_lint::semantic::ty::Ty<'a> {
    let ty = ctx.model.ty(node);
    if ty.is_known() {
        ty
    } else if let Sym::Type(t) = ctx.model.sym(node.unparen()) {
        t.self_ty()
    } else {
        ty
    }
}

fn suspicious_type_conversion<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is(Kind::InvocationExpression) {
        let Some(m) = ctx.model.call(node) else { return };
        if m.name != "Equals" || m.container.namespace != "System" || m.container.name != "Object" {
            return;
        }
        let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
        if args.len() != 2 {
            return;
        }
        let a = ctx.model.ty(args[0]);
        let b = ctx.model.ty(args[1]);
        if !a.is_known() || !b.is_known() || a.is_type_param() || b.is_type_param() {
            return;
        }
        if !common_type_exists(ctx, a, b) {
            ctx.report(
                "SuspiciousTypeConversion.Global",
                node,
                format!("Suspicious comparison: no type derives from both `{}` and `{}`", a.display(), b.display()),
            );
        }
        return;
    }
    if node.is(Kind::ForeachStatement) {
        let (Some(ty_node), Some(source)) = (node.ty(), node.expr()) else { return };
        if ty_node.is(Kind::ImplicitType) {
            return;
        }
        let source_ty = ctx.model.ty(source);
        let element = source_ty
            .element()
            .or_else(|| ctx.project.implements(source_ty, "System.Collections.Generic", "IEnumerable", 1).and_then(|t| t.args().first().copied()))
            .or_else(|| ctx.project.implements(source_ty, "System.Collections.Generic", "IAsyncEnumerable", 1).and_then(|t| t.args().first().copied()));
        let Some(element) = element else { return };
        let target = ctx.model.ty(ty_node);
        if !common_type_exists(ctx, element, target) {
            ctx.report(
                "SuspiciousTypeConversion.Global",
                ty_node,
                format!("Suspicious cast: no type derives from both `{}` and `{}`", element.display(), target.display()),
            );
        }
        return;
    }
    if node.is(Kind::CastExpression) {
        let (Some(ty_node), Some(expr)) = (node.ty(), node.expr()) else { return };
        let target = ctx.model.ty(node);
        let source = ctx.model.ty(expr);
        if !source.is_reference_type() || !target.is_reference_type() {
            return;
        }
        if !common_type_exists(ctx, source, target) {
            ctx.report(
                "SuspiciousTypeConversion.Global",
                ty_node,
                format!("Suspicious cast: no type derives from both `{}` and `{}`", source.display(), target.display()),
            );
        }
        return;
    }
    if node.is(Kind::IsPatternExpression) {
        let Some(pattern) = node.child(Field::Pattern).filter(|p| p.is(Kind::AndPattern)) else { return };
        let mut types = Vec::new();
        collect_type_patterns(ctx, pattern, &mut types);
        if types.len() < 2 {
            return;
        }
        let mut previous: Vec<cslint_lint::semantic::ty::Ty<'a>> = Vec::new();
        for ty_node in types {
            let ty = type_node_ty(ctx, ty_node);
            if previous.iter().any(|p| !common_type_exists(ctx, *p, ty)) {
                let edits = node.expr().filter(|e| cslint_rules_base::edits::steady(*e)).map(|_| vec![replace(node, "false")]).unwrap_or_default();
                ctx.report_fix(
                    "SuspiciousTypeConversion.Global",
                    ty_node,
                    "Suspicious type check: no type in the solution derives from both types",
                    Safety::Suggestion,
                    edits,
                );
                return;
            }
            previous.push(ty);
        }
    }
}

fn is_must_dispose_attr<'a>(a: &cslint_lint::semantic::symbol::Attr<'a>) -> bool {
    a.ty.def().is_some_and(|d| d.name == "MustDisposeResourceAttribute")
}

fn must_dispose_type<'a>(_ctx: &Ctx<'a, '_>, ty: cslint_lint::semantic::ty::Ty<'a>) -> bool {
    ty.def().is_some_and(|d| d.attributes().iter().any(is_must_dispose_attr))
}

fn resource_source<'a>(ctx: &Ctx<'a, '_>, expr: Node<'a>) -> bool {
    let expr = expr.unparen();
    match expr.kind() {
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => must_dispose_type(ctx, ctx.model.ty(expr)),
        Kind::InvocationExpression => ctx.model.call(expr).is_some_and(|m| m.attributes().iter().any(is_must_dispose_attr) || must_dispose_type(ctx, m.ty)),
        _ => false,
    }
}

fn local_resource_source<'a>(ctx: &Ctx<'a, '_>, local: LocalRef<'a>) -> bool {
    local.decl.is(Kind::VariableDeclarator).then(|| local.decl.child(Field::Value)).flatten().is_some_and(|expr| resource_source(ctx, expr))
}

fn not_disposed_resource<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(local) = ctx.model.declared(node).filter(|l| l.kind == LocalKind::Local) else { return };
    if !local_resource_source(ctx, local) {
        return;
    }
    let using = node.ancestors().any(|a| (a.is(Kind::LocalDeclarationStatement) && a.has(Kind::KwUsing)) || a.is(Kind::UsingStatement));
    if using {
        return;
    }
    let mut disposed = false;
    for (n, info) in ctx.model.nodes() {
        if info.sym != Sym::Local(local) || !n.is(Kind::Identifier) {
            continue;
        }
        if let Some(ma) = n.parent().filter(|p| p.is(Kind::MemberAccessExpression)) {
            if ma.expr().is_some_and(|e| e.unparen() == n)
                && ma.name().is_some_and(|name| name.text() == "Dispose")
                && ma.parent().is_some_and(|p| p.is(Kind::InvocationExpression))
            {
                disposed = true;
            }
        }
        if n.ancestors().any(|a| a.is(Kind::ReturnStatement)) {
            return;
        }
    }
    if !disposed {
        if let Some(name) = node.name() {
            let statement = node.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement));
            let async_using = ctx.project.implements(local.ty, "System", "IDisposable", 0).is_none()
                && ctx.project.implements(local.ty, "System", "IAsyncDisposable", 0).is_some()
                && statement.is_some_and(|s| s.ancestors().find(|a| a.kind().is_function_boundary()).is_some_and(|f| f.has_modifier("async")));
            let edits = statement.map(|s| vec![insert(s.start(), if async_using { "await using " } else { "using " })]).unwrap_or_default();
            ctx.report_fix("NotDisposedResource", name, format!("Resource `{}` is never disposed", local.name), Safety::Suggestion, edits);
        }
    }
}

fn resource_returned<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = node.expr().map(Node::unparen) else { return };
    let resource = if expr.is(Kind::Identifier) { ctx.model.local(expr).is_some_and(|l| local_resource_source(ctx, l)) } else { resource_source(ctx, expr) };
    if !resource {
        return;
    }
    let Some(owner) = function_owner(node) else { return };
    let Some(m) = ctx.model.member_at(owner) else { return };
    if m.kind != MemberKind::Method || m.attributes().iter().any(is_must_dispose_attr) {
        return;
    }
    let message = "Returned resource should be annotated with `[MustDisposeResource]` or disposed here";
    let edits = if ctx.project.find_type("JetBrains.Annotations", "MustDisposeResourceAttribute", 0).is_some() {
        cslint_rules_base::edits::with_attribute(ctx, owner, "JetBrains.Annotations", "MustDisposeResource")
    } else {
        vec![]
    };
    ctx.report_fix("NotDisposedResourceIsReturned", expr, message, Safety::Suggestion, edits);
}

fn property_value_expr<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if let Some(body) = node.body() {
        if body.is(Kind::ArrowExpressionClause) {
            return body.expr();
        }
    }
    let accessors = node.child(Field::Accessors)?;
    for accessor in accessors.find_all(Kind::AccessorDeclaration) {
        if accessor.name().is_some_and(|n| n.is(Kind::KwGet)) {
            if let Some(body) = accessor.body() {
                if body.is(Kind::ArrowExpressionClause) {
                    return body.expr();
                }
                if body.is(Kind::Block) {
                    if let Some(stmt) = single_statement(body).filter(|s| s.is(Kind::ReturnStatement)) {
                        return stmt.expr();
                    }
                }
            }
        }
    }
    None
}

fn resource_returned_by_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(expr) = property_value_expr(node).map(Node::unparen) else { return };
    if !resource_source(ctx, expr) {
        return;
    }
    let range = if ctx.file.text[expr.start() as usize..].starts_with("new") { expr.start()..expr.start() + 3 } else { expr.range() };
    ctx.report("NotDisposedResourceIsReturnedByProperty", range, "Property returns a resource that the caller must dispose");
}

fn struct_member_modification<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(left) = node.left().map(Node::unparen) else { return };
    if !left.is(Kind::MemberAccessExpression) {
        return;
    }
    let Some(receiver) = left.expr().map(Node::unparen) else { return };
    if !receiver.is(Kind::Identifier) {
        return;
    }
    let Sym::Member(m) = ctx.model.sym(receiver) else { return };
    if m.is_field() && m.flags.has(Flags::READONLY) && (m.ty.is_type_param() || m.ty.is_value_type()) {
        let edits = m
            .decl
            .and_then(|d| d.ancestors().find(|a| a.is(Kind::FieldDeclaration)))
            .filter(|d| std::ptr::eq(d.file(), ctx.file))
            .and_then(|d| d.modifiers().find(|x| x.text() == "readonly"))
            .map(|m| vec![without_word(m)])
            .unwrap_or_default();
        ctx.report_fix(
            "PossibleStructMemberModificationOfNonVariableStruct",
            receiver,
            "The written value may be lost if the qualifier is a struct copy",
            Safety::Suggestion,
            edits,
        );
    }
}

fn missing_indexer_comma<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(left) = node.left().map(Node::unparen).filter(|l| l.is(Kind::ElementAccessExpression)) else { return };
    let Some(receiver) = left.expr().map(Node::unparen) else { return };
    if !receiver.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]) {
        return;
    }
    let Some(init) = receiver.child(Field::Initializer).filter(|i| i.named().next().is_some()) else { return };
    if !node.ancestors().any(|a| a.is(Kind::InitializerExpression)) {
        return;
    }
    let end = init.end();
    ctx.report("PossiblyMissingIndexerInitializerComma", end - 1..end, "Assignment inside a member initializer looks suspicious; a comma is probably missing");
}

fn duplicated_statements<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.child(Field::Alternative).is_some() {
        return;
    }
    let Some(cons) = node.child(Field::Consequence) else { return };
    let stmts: Vec<Node<'a>> = if cons.is(Kind::Block) { cons.named().filter(|n| n.kind().is_statement()).collect() } else { vec![cons] };
    if stmts.len() < 2 {
        return;
    }
    let Some(parent) = node.parent().filter(|p| p.is(Kind::Block)) else { return };
    let siblings: Vec<Node<'a>> = parent.named().filter(|n| n.kind().is_statement()).collect();
    let Some(index) = siblings.iter().position(|s| *s == node) else { return };
    let after = &siblings[index + 1..];
    if after.len() < stmts.len() {
        return;
    }
    if stmts.iter().zip(after.iter()).all(|(a, b)| a.text() == b.text()) {
        let plain = stmts.iter().all(|s| s.is(Kind::ExpressionStatement));
        let edits: Vec<Edit> = if plain { after[..stmts.len()].iter().map(|s| delete(whole_lines(*s))).collect() } else { vec![] };
        ctx.report_fix(
            "DuplicatedStatements",
            stmts.first().unwrap().start()..stmts.last().unwrap().end(),
            "These statements are duplicated after the `if`",
            Safety::Suggestion,
            edits,
        );
    }
}

fn cast_style_hint<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(ty_node), Some(expr)) = (node.ty(), node.expr()) else { return };
    let target = ctx.model.ty(node);
    let source = ctx.model.ty(expr);
    if !source.is_reference_type() || !target.is_reference_type() || source.same(target) {
        return;
    }
    if !ctx.project.derives_from(source, target) {
        return;
    }
    if let Some(lambda) = node.ancestors().find(|a| a.kind().is_lambda()) {
        if lambda.body().is_some_and(|b| b.unparen().range() == node.range()) {
            let mut edits = vec![replace(node, expr.text())];
            if lambda.child(Field::Type).is_none() {
                if let Some(params) = lambda.child(Field::Parameters) {
                    if params.is(Kind::Parameter) {
                        edits.push(replace(params, format!("{} ({})", ty_node.text(), params.text())));
                    } else {
                        edits.push(insert(params.start(), format!("{} ", ty_node.text())));
                    }
                }
            }
            ctx.report_fix(
                "CanReplaceCastWithLambdaReturnType",
                ty_node,
                "Use the lambda return type instead of casting the result",
                Safety::Suggestion,
                edits,
            );
            return;
        }
    }
    let Some(arg) = node.ancestors().find(|a| a.is(Kind::Argument)) else { return };
    let Some(call) = arg.ancestors().find(|a| a.is(Kind::InvocationExpression)) else { return };
    let Some(m) = ctx.model.call(call) else { return };
    if m.type_params.is_empty() {
        return;
    }
    if let Some(callee) = call.expr() {
        let explicit =
            if callee.is(Kind::MemberAccessExpression) { callee.name().is_some_and(|n| n.is(Kind::GenericName)) } else { callee.is(Kind::GenericName) };
        if explicit {
            return;
        }
    }
    let args: Vec<Node<'a>> = call.args().collect();
    let Some(index) = args.iter().position(|a| *a == arg) else { return };
    let offset = ctx.model.receiver_parameters(call, m);
    let Some(param) = m.params.get(index + offset) else { return };
    if let cslint_lint::semantic::ty::TyKind::Param(p) = param.ty.kind {
        if m.type_params.contains(&p) {
            let edits = (|| {
                if m.type_params.len() != 1 {
                    return None;
                }
                let callee = call.expr()?;
                let name = if callee.is(Kind::MemberAccessExpression) { callee.name()? } else { callee };
                Some(vec![replace(node, expr.text()), replace(name, format!("{}<{}>", name.text(), ty_node.text()))])
            })()
            .unwrap_or_default();
            ctx.report_fix(
                "CanReplaceCastWithTypeArgument",
                ty_node,
                "Use an explicit generic type argument instead of casting the argument",
                Safety::Suggestion,
                edits,
            );
        }
    }
}

fn leading_doc_comments<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<cslint_lint::syntax::lexer::Comment> {
    let mut comments = Vec::new();
    let mut cursor = node.start();
    for c in ctx.file.comments.iter().rev() {
        if c.end > cursor {
            continue;
        }
        let gap = &ctx.file.text[c.end as usize..cursor as usize];
        if !gap.trim().is_empty() {
            break;
        }
        if !c.doc {
            break;
        }
        comments.push(*c);
        cursor = c.start;
    }
    comments.reverse();
    comments
}

fn invalid_inheritdoc<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let candidates = usize::from(ctx.project.overridden(m).is_some()) + ctx.project.implemented(m).len();
    if candidates == 1 {
        return;
    }
    for c in leading_doc_comments(ctx, node) {
        let text = &ctx.file.text[c.start as usize..c.end as usize];
        let mut search = 0usize;
        while let Some(rel) = text[search..].find("<inheritdoc") {
            let start = search + rel;
            let Some(close) = text[start..].find('>') else { break };
            let end = start + close + 1;
            let tag = &text[start..end];
            if !tag.contains("cref=") {
                let range = c.start + start as u32..c.start + end as u32;
                let line = ctx.file.line_col(range.start).0;
                let whole = ctx.file.line_range(line);
                let text = ctx.file.slice(whole.clone());
                let edit = if text.trim_start().starts_with("///") && text.trim().trim_start_matches("///").trim() == tag.trim() {
                    delete(whole)
                } else {
                    delete(range.clone())
                };
                ctx.report_directive_fix(
                    "InheritdocInvalidUsage",
                    range,
                    "`<inheritdoc />` cannot determine a unique base documentation candidate",
                    vec![edit],
                );
            }
            search = end;
        }
    }
}

fn unused_positional_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(params) = node.child(Field::Parameters).filter(|p| p.is(Kind::ParameterList)) else { return };
    let members: Vec<Node<'a>> = direct_members(node).collect();
    for p in params.find_all(Kind::Parameter) {
        let Some(pname) = p.name() else { continue };
        let Some(prop) = members.iter().find(|m| m.is(Kind::PropertyDeclaration) && m.name().is_some_and(|n| n.text() == pname.text())) else { continue };
        let initialized_from_param = prop.child(Field::Value).is_some_and(|value| value.walk().any(|n| n.is(Kind::Identifier) && n.text() == pname.text()));
        if !initialized_from_param {
            let edits = prop.child(Field::Value).filter(|v| std::ptr::eq(v.file(), ctx.file)).map(|v| vec![replace(v, pname.text())]).unwrap_or_default();
            ctx.report_fix(
                "UnusedPositionalParameterCompiler",
                pname,
                format!("Positional parameter `{}` is not used to initialize property `{}`", pname.text(), pname.text()),
                Safety::Suggestion,
                edits,
            );
        }
    }
}

/// Whether the project targets .NET Framework or .NET before 5.0.
fn old_formatting_framework<'a>(ctx: &Ctx<'a, '_>) -> bool {
    let tfm = &ctx.project.info.target_framework;
    if tfm.is_empty() {
        return false;
    }
    let base = tfm.split('-').next().unwrap_or(tfm);
    if base.starts_with("netstandard") {
        return true;
    }
    if !base.contains('.') && !base.starts_with("netcoreapp") {
        return true;
    }
    framework_version(tfm).is_some_and(|major| major < 5)
}

fn framework_version(tfm: &str) -> Option<u32> {
    let version = cslint_lint::project::framework_version(tfm);
    version.first().copied()
}

fn format_braces<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !old_formatting_framework(ctx) {
        return;
    }
    if node.is(Kind::Interpolation) {
        let Some(format) = node.find(Kind::InterpolationFormat) else { return };
        if !format.text().starts_with(':') {
            return;
        }
        let Some(parent) = node.parent().filter(|p| p.is(Kind::InterpolatedStringExpression)) else { return };
        if parent.text().contains("\"\"\"") {
            return;
        }
        let next = ctx.file.text.as_bytes().get(node.end() as usize).copied();
        if next == Some(b'}') {
            ctx.report("FormatSpecifierCapturesRightBraces", node.range(), "A format specifier on this framework captures the following right braces");
        }
        return;
    }
    if !is_format_call(ctx, node) {
        return;
    }
    let Some(lit) = node.args().filter_map(Node::expr).next().filter(|e| e.kind().is_string_literal()) else { return };
    let text = lit.text();
    let (skip, quote_len) = if text.starts_with('@') {
        (2, 1)
    } else if text.starts_with('"') {
        (1, 1)
    } else {
        return;
    };
    if text.len() < skip + quote_len {
        return;
    }
    let content = &text[skip..text.len() - quote_len];
    let base = lit.start() + skip as u32;
    let bytes = content.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                i += 2;
                continue;
            }
            let mut j = i + 1;
            let mut colon = None;
            while j < bytes.len() && bytes[j] != b'}' {
                if bytes[j] == b':' {
                    colon = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(colon) = colon {
                let mut k = colon + 1;
                while k < bytes.len() && bytes[k] != b'}' {
                    k += 1;
                }
                if k + 1 < bytes.len() && bytes[k + 1] == b'}' {
                    let range = base + i as u32..base + (k + 2) as u32;
                    ctx.report("FormatSpecifierCapturesRightBraces", range, "A format specifier on this framework captures the following right braces");
                    i = k + 2;
                    continue;
                }
                i = k.saturating_add(1);
                continue;
            }
        } else if bytes[i] == b'}' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
            i += 2;
            continue;
        }
        i += 1;
    }
}

fn pattern_subject_and_pattern<'a>(node: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    match node.kind() {
        Kind::IsPatternExpression => Some((node.expr()?, node.child(Field::Pattern)?)),
        Kind::SwitchExpressionArm => Some((node.ancestor(Kind::SwitchExpression)?.expr()?, node.child(Field::Pattern)?)),
        Kind::CaseLabel => {
            let subject = node.ancestor(Kind::SwitchStatement).and_then(|s| s.condition().or_else(|| s.expr()))?;
            Some((subject, node.child(Field::Pattern)?))
        }
        _ => None,
    }
}

fn pattern_type<'a>(pattern: Node<'a>) -> Option<Node<'a>> {
    match pattern.kind() {
        Kind::TypePattern | Kind::DeclarationPattern => pattern.ty().or_else(|| pattern.first_named()),
        Kind::RecursivePattern => pattern.ty(),
        _ => None,
    }
}

fn pattern_never_matches<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some((subject, pattern)) = pattern_subject_and_pattern(node) else { return };
    let Some(type_node) = pattern_type(pattern) else { return };
    let from = ctx.model.ty(subject);
    let to = ctx.model.ty(type_node);
    if !from.is_known() || from.has_error() || from.is_type_param() || from.is_dynamic() {
        return;
    }
    if !to.is_known() || to.has_error() || to.is_type_param() {
        return;
    }
    if ctx.project.explicit(from, None, to) {
        return;
    }
    let edits = if node.is(Kind::IsPatternExpression) && pattern.is(Kind::TypePattern) { vec![replace(node, "false")] } else { vec![] };
    ctx.report_fix("PatternNeverMatches", pattern, "This pattern can never match the tested value", Safety::Safe, edits);
}

fn pattern_always_matches<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some((subject, pattern)) = pattern_subject_and_pattern(node) else { return };
    let Some(type_node) = pattern_type(pattern) else { return };
    let from = ctx.model.ty(subject);
    let to = ctx.model.ty(type_node);
    if !from.is_known() || from.has_error() || from.is_type_param() || !from.is_reference_type() {
        return;
    }
    if !to.is_known() || to.has_error() || to.is_type_param() || !to.is_reference_type() {
        return;
    }
    if from.same(to) || !ctx.project.implicit_reference(from, to) {
        return;
    }
    let edits = if ctx.project.info.lang_version.at_least(8) && !ctx.in_expression_tree(node) {
        if pattern.is(Kind::RecursivePattern) {
            let next = pattern.named().find(|n| *n != type_node);
            next.map(|n| vec![delete(type_node.start()..n.start())]).unwrap_or_default()
        } else {
            vec![replace(type_node, "{ }")]
        }
    } else {
        vec![]
    };
    ctx.report_fix("PatternAlwaysMatches", type_node, "The type check always succeeds; the pattern only tests for `null`", Safety::Safe, edits);
}

fn pattern_bool<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(subject), Some(pattern)) = (node.expr(), node.child(Field::Pattern)) else { return };
    let pattern = if pattern.is(Kind::ParenthesizedPattern) { pattern.first_named().unwrap_or(pattern) } else { pattern };
    if !pattern.is(Kind::ConstantPattern) {
        return;
    }
    let Some(value) = pattern.expr().or_else(|| pattern.first_named()).filter(|e| e.is(Kind::BooleanLiteral)) else { return };
    let ty = ctx.model.ty(subject);
    if !ty.is_known() || ty.has_error() || !ty.is_bool() || ty.nullable_underlying().is_some() {
        return;
    }
    let text = match value.text() {
        "true" => receiver(subject),
        "false" => format!("!{}", receiver(subject)),
        _ => return,
    };
    ctx.report_fix("PatternIsAlwaysTrueOrFalse", pattern, "The pattern is the boolean expression itself", Safety::Safe, vec![replace(node, text)]);
}

fn is_expression_constant<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(expr), Some(type_node)) = (node.expr(), node.ty().or_else(|| node.first_named())) else { return };
    let from = ctx.model.ty(expr);
    let to = ctx.model.ty(type_node);
    if !from.is_known() || from.has_error() || from.is_type_param() || !from.is_reference_type() {
        return;
    }
    if !to.is_known() || to.has_error() || to.is_type_param() || !to.is_reference_type() {
        return;
    }
    if !from.same(to) && ctx.project.implicit_reference(from, to) {
        let text = format!("{} != null", receiver(expr));
        ctx.report_fix("IsExpressionAlwaysTrue", node, "This type check only fails for `null`", Safety::Safe, vec![replace_operation(node, &text)]);
    } else if !ctx.project.explicit(from, None, to) {
        ctx.report_fix("IsExpressionAlwaysFalse", node, "This type check can never succeed", Safety::Safe, vec![replace(node, "false")]);
    }
}

fn suppress_as_inverted_is<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(left) = node.expr().filter(|e| e.is(Kind::PostfixUnaryExpression) && e.op() == "!") else { return };
    let Some(operand) = left.expr() else { return };
    if !ctx.model.nullable_at(node).annotations {
        return;
    }
    let ty = ctx.model.ty(operand);
    if !ty.is_known() || ty.has_error() || !ty.can_be_null() || is_non_null(ctx, operand) {
        return;
    }
    let Some(target) = node.ty().or_else(|| node.first_named()).filter(|t| !t.has_error()) else { return };
    let replacement = format!("{} is not {}", operand.text(), target.text());
    ctx.report_fix(
        "SuppressNullableWarningExpressionAsInvertedIsExpression",
        left,
        "`!` suppresses nullability here, not the type check; write `is not` for negation",
        Safety::Suggestion,
        vec![replace(node, replacement)],
    );
}

fn nullability_attribute_name<'a>(name: Node<'a>) -> bool {
    matches!(
        attribute_simple(name),
        "NotNull"
            | "CanBeNull"
            | "ItemNotNull"
            | "ItemCanBeNull"
            | "MaybeNull"
            | "AllowNull"
            | "DisallowNull"
            | "NotNullWhen"
            | "MaybeNullWhen"
            | "NotNullIfNotNull"
            | "MemberNotNull"
            | "MemberNotNullWhen"
    )
}

fn not_observable_annotation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.member_at(node).is_some_and(|m| m.flags.has(Flags::AUTO)) {
        return;
    }
    for list in node.find_all(Kind::AttributeList) {
        let field_target = list.find(Kind::AttributeTarget).is_some_and(|t| t.text().trim_end_matches(':').trim() == "field");
        if !field_target {
            continue;
        }
        for a in list.find_all(Kind::Attribute) {
            let Some(name) = a.name() else { continue };
            if !nullability_attribute_name(name) {
                continue;
            }
            let Some(def) = ctx.model.ty(name).def() else { continue };
            if !matches!(def.namespace, "JetBrains.Annotations" | "System.Diagnostics.CodeAnalysis") {
                continue;
            }
            ctx.report_fix(
                "NotObservableAnnotationRedundancy",
                a,
                "The compiler-generated backing field cannot be referenced from other code",
                Safety::Safe,
                vec![without_attribute(a)],
            );
        }
    }
}

fn simple_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic()) && chars.all(|c| c == '_' || c.is_alphanumeric())
}

fn use_nameof_part<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(Const::Str(value)) = ctx.model.constant(node) else { return };
    if !simple_identifier(value) {
        return;
    }
    let Some(parent) = node.parent().filter(|p| p.is_any(&[Kind::Argument, Kind::AttributeArgument])) else { return };
    let Some(list) = parent.parent() else { return };
    let mut type_node = None;
    for arg in list.named().filter(|a| a.is_any(&[Kind::Argument, Kind::AttributeArgument])) {
        if arg == parent {
            continue;
        }
        let expr = arg.expr().map(Node::unparen);
        if let Some(t) = expr.filter(|e| e.is(Kind::TypeofExpression)).and_then(|e| e.ty().or_else(|| e.first_named())) {
            type_node = Some(t);
            break;
        }
    }
    let Some(type_node) = type_node else { return };
    let ty = ctx.model.ty(type_node);
    if !ty.is_known() || ty.has_error() {
        return;
    }
    let Some(def) = ty.def() else { return };
    if def.members().named(value).is_empty() {
        return;
    }
    let type_text = type_node.text();
    if type_text.contains(['?', '[', '*']) {
        return;
    }
    let replacement = format!("nameof({type_text}.{value})");
    ctx.report_fix(
        "UseNameofExpressionForPartOfTheString",
        node,
        format!("Use `{replacement}` so renames stay in sync"),
        Safety::Safe,
        vec![replace(node, replacement)],
    );
}

fn marshal_by_ref_argument<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !(node.has_modifier("ref") || node.has_modifier("out") || node.has_modifier("in")) {
        return;
    }
    let Some(expr) = node.expr().map(Node::unparen) else { return };
    let Some(member) = ctx.model.member(expr).filter(|m| m.kind == MemberKind::Field && !m.is_static()) else { return };
    if ctx.project.implements(member.container.self_ty(), "System", "MarshalByRefObject", 0).is_none() {
        return;
    }
    ctx.report("AddressOfMarshalByRefObject", expr.range(), "A field of a marshal-by-reference type passed by reference may fail at runtime");
}

fn constructor_initializer_loop<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(own) = ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Constructor) else { return };
    let mut seen = vec![own];
    let mut current = node;
    loop {
        let Some(initializer) = current.find(Kind::ConstructorInitializer).filter(|i| i.has(Kind::This)) else { return };
        let Some(next) = ctx.model.call(initializer).filter(|m| m.kind == MemberKind::Constructor) else { return };
        if seen.contains(&next) {
            let at = node.name().map_or_else(|| initializer.range(), Node::range);
            ctx.report("ConstructorInitializerLoop", at, "This constructor call chain cycles back to itself");
            return;
        }
        seen.push(next);
        let Some(decl) = next.decl else { return };
        current = decl;
    }
}

fn useless_integral_comparison<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let op = node.op();
    if !matches!(op, "==" | "!=" | "<" | "<=" | ">" | ">=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let (left, right) = (left.unparen(), right.unparen());
    let (value, constant) = match (ctx.model.constant(left), ctx.model.constant(right)) {
        (None, Some(Const::Int(v))) => (left, *v),
        (Some(Const::Int(v)), None) => (right, *v),
        _ => return,
    };
    let ty = ctx.model.ty(value);
    if !ty.is_known() || ty.has_error() || ty.is_type_param() || ty.nullable_underlying().is_some() {
        return;
    }
    let special = ty.special();
    let valid = matches!(
        special,
        Special::SByte | Special::Byte | Special::Int16 | Special::UInt16 | Special::Int32 | Special::UInt32 | Special::Int64 | Special::UInt64 | Special::Char
    );
    if !valid {
        return;
    }
    let Some((lo, hi)) = special.range() else { return };
    let promotes = match special {
        Special::UInt64 => constant >= 0,
        Special::Int64 => (i64::MIN as i128..=i64::MAX as i128).contains(&constant),
        Special::Int32 | Special::Int16 | Special::SByte => constant <= i64::MAX as i128,
        _ => true,
    };
    if !promotes {
        return;
    }
    let (constant_result, result) = match op {
        "==" => (constant < lo || constant > hi, false),
        "!=" => (constant < lo || constant > hi, true),
        "<" => (constant <= lo || constant > hi, hi < constant),
        "<=" => (constant < lo || constant >= hi, hi <= constant),
        ">" => (constant < lo || constant >= hi, lo > constant),
        ">=" => (constant <= lo || constant > hi, lo >= constant),
        _ => return,
    };
    if constant_result {
        ctx.report("UselessComparisonToIntegralConstant", node.range(), format!("This comparison is always {result}"));
    }
}

fn positional_parts<'a>(ty: cslint_lint::semantic::ty::Ty<'a>) -> Option<Vec<Option<&'a str>>> {
    if !ty.is_known() || ty.has_error() || ty.is_type_param() {
        return None;
    }
    match ty.kind {
        TyKind::Tuple(elements, names) if elements.len() >= 2 => Some(names.to_vec()),
        TyKind::Named(def, _) => {
            let mut found = def.members().named("Deconstruct").iter().filter(|m| !m.is_static() && m.params.iter().all(|p| p.flags.has(Flags::OUT)));
            let deconstruct = match (found.next(), found.next()) {
                (Some(m), None) if m.params.len() >= 2 => m,
                _ => return None,
            };
            Some(deconstruct.params.iter().map(|p| Some(p.name)).collect())
        }
        _ => None,
    }
}

fn move_to_positional_deconstruction<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let direct = node.parent().is_some_and(|p| p.is_any(&[Kind::IsPatternExpression, Kind::SwitchExpressionArm, Kind::CaseLabel]));
    if !direct {
        return;
    }
    let matched = match node.ty() {
        Some(ty) => ctx.model.ty(ty),
        None => {
            let governing = node.ancestor_any(&[Kind::SwitchExpression, Kind::IsPatternExpression, Kind::SwitchStatement]).and_then(Node::expr);
            governing.map_or_else(|| cslint_lint::semantic::ty::Ty::error(ctx.project.world), |g| ctx.model.ty(g))
        }
    };
    let Some(parts) = positional_parts(matched) else { return };
    let Some(property) = node.find(Kind::PropertyPatternClause) else { return };
    let written_nodes: Vec<Node<'a>> = property.named().filter(|n| n.is(Kind::Subpattern)).collect();
    let written: Vec<(Node<'a>, Node<'a>)> = written_nodes.iter().filter_map(|s| Some((s.name()?, s.child(Field::Pattern)?))).collect();
    if written.is_empty() || written.len() != written_nodes.len() {
        return;
    }
    let mut mapped: Vec<Option<Node<'a>>> = vec![None; parts.len()];
    for (name, pattern) in &written {
        let text = name.text();
        let Some(index) = parts.iter().position(|p| p.is_some_and(|n| n.eq_ignore_ascii_case(text))) else { return };
        if mapped[index].is_some() {
            return;
        }
        mapped[index] = Some(*pattern);
    }
    let Some(positional) = node.find(Kind::PositionalPatternClause) else {
        if written.iter().any(|(_, p)| p.is_any(&[Kind::VarPattern, Kind::DeclarationPattern])) {
            return;
        }
        let text: Vec<&str> = mapped.iter().map(|p| p.map_or("_", Node::text)).collect();
        let replacement = format!("({})", text.join(", "));
        let edits = if property.has_comments() { vec![] } else { vec![replace(property, replacement)] };
        ctx.report_fix("MoveToExistingPositionalDeconstructionPattern", written[0].0.range(), "Match these members by position", Safety::Suggestion, edits);
        return;
    };
    let slots: Vec<Node<'a>> = positional.named().filter(|n| n.is(Kind::Subpattern)).collect();
    if slots.len() != parts.len() {
        return;
    }
    let mut texts: Vec<String> = Vec::with_capacity(slots.len());
    let mut changed = false;
    for (i, slot) in slots.iter().enumerate() {
        let existing = slot.child(Field::Pattern);
        let replaceable = existing.is_some_and(|p| p.is(Kind::DiscardPattern) || p.is(Kind::VarPattern) && p.text().trim() == "var _");
        if let Some(pattern) = mapped[i].filter(|_| replaceable) {
            texts.push(pattern.text().to_string());
            changed = true;
        } else if mapped[i].is_some() {
            return;
        } else {
            let Some(existing) = existing else { return };
            texts.push(existing.text().to_string());
        }
    }
    if !changed {
        return;
    }
    let range = positional.start()..property.end();
    let comments = positional.has_comments() || property.has_comments() || ctx.file.comments_in(range.clone()).next().is_some();
    let edits = if comments { vec![] } else { vec![Edit { range, text: format!("({})", texts.join(", ")) }] };
    ctx.report_fix(
        "MoveToExistingPositionalDeconstructionPattern",
        written[0].0.range(),
        "Move these members into the existing positional pattern",
        Safety::Suggestion,
        edits,
    );
}

fn enum_switch_missing_default<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(subject) = node.expr() else { return };
    let ty = ctx.model.ty(subject);
    if !ty.is_enum() || ty.is_type_param() || ty.has_error() {
        return;
    }
    let has_default = node.find_all(Kind::SwitchSection).filter(|s| s.ancestor(Kind::SwitchStatement) == Some(node)).any(|s| s.has(Kind::DefaultLabel));
    if has_default {
        return;
    }
    let at = node.find(Kind::KwSwitch).map_or_else(|| node.range(), Node::range);
    ctx.report("SwitchStatementForEnumMissesDefaultSection", at, "This switch over an enum has no default section");
}
