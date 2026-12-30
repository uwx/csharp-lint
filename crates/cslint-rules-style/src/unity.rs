//! ReSharper's rules for Unity projects. The library is recognized by its type names.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::Access as SymAccess;
use cslint_lint::semantic::symbol::{Const, Flags, MemberKind, MemberRef, Special, TypeKind, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::unity::{self, Message, derives, function, is_managed, is_object, is_serialized};
use cslint_lint::usage::{Access, access_expression, access_of};
use cslint_lint::{Check, Ctx, Safety, delete, insert, replace};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const NAMES: &[Kind] = &[Kind::Identifier, Kind::GenericName];
const CREATIONS: &[Kind] = &[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression];

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["Unity.IncorrectMethodSignature", "Unity.RedundantEventFunction", "Unity.DuplicateEventFunction"],
        kinds: &[Kind::MethodDeclaration],
        run: event_function,
    },
    Check { ids: &["Unity.IncorrectMonoBehaviourInstantiation", "Unity.IncorrectScriptableObjectInstantiation"], kinds: CREATIONS, run: instantiation },
    Check { ids: &["Unity.InstantiateWithoutParent"], kinds: &[Kind::LocalDeclarationStatement], run: late_parent },
    Check {
        ids: &[
            "Unity.PreferGenericMethodOverload",
            "Unity.UnresolvedComponentOrScriptableObject",
            "Unity.ExpectedComponent",
            "Unity.ExpectedScriptableObject",
            "Unity.IncorrectMethodSignatureInStringLiteral",
            "Unity.PreferNonAllocApi",
            "Unity.PropertyDrawerOnGUIBase",
            "Unity.UnknownResource",
            "Unity.Entities.SingletonMustBeRequested",
        ],
        kinds: &[Kind::InvocationExpression],
        run: calls,
    },
    Check {
        ids: &[
            "Unity.RedundantSerializeFieldAttribute",
            "Unity.RedundantHideInInspectorAttribute",
            "Unity.RedundantFormerlySerializedAsAttribute",
            "Unity.PossibleMisapplicationOfAttributeToMultipleFields",
            "Unity.RedundantInitializeOnLoadAttribute",
            "Unity.RedundantAttributeOnTarget",
        ],
        kinds: &[Kind::Attribute],
        run: attributes,
    },
    Check { ids: &["Unity.ParameterNotDerivedFromComponent"], kinds: &[Kind::MethodDeclaration], run: draw_gizmo_parameter },
    Check { ids: &["Unity.SharedStaticUnmanagedType"], kinds: &[Kind::InvocationExpression], run: shared_static },
    Check { ids: &["Unity.UnknownTag"], kinds: &[Kind::InvocationExpression, Kind::BinaryExpression, Kind::AssignmentExpression], run: unknown_tag },
    Check { ids: &["Unity.UnknownLayer"], kinds: &[Kind::InvocationExpression], run: unknown_layer },
    Check { ids: &["Unity.UnknownInputAxes"], kinds: &[Kind::InvocationExpression], run: unknown_input_axis },
    Check { ids: &["MISMATCHED_ASMDEF_FILENAME"], kinds: &[Kind::CompilationUnit], run: mismatched_asmdef },
    Check { ids: &["Unity.PreferGuidReference"], kinds: &[Kind::CompilationUnit], run: prefer_guid_reference },
    Check { ids: &["Unity.DuplicateShortcut"], kinds: &[Kind::CompilationUnit], run: shortcuts },
    Check { ids: &["Unity.PerformanceCriticalCodeCameraMain", "Unity.PerformanceCriticalCodeInvocation"], kinds: NAMES, run: frequent_calls },
    Check {
        ids: &["Unity.PerformanceCriticalCodeNullComparison", "Unity.InefficientMultiplicationOrder"],
        kinds: &[Kind::BinaryExpression],
        run: frequent_operators,
    },
    Check { ids: &["Unity.ExplicitTagComparison"], kinds: &[Kind::BinaryExpression], run: explicit_tag_comparison },
    Check { ids: &["Unity.NoNullCoalescing"], kinds: &[Kind::BinaryExpression, Kind::AssignmentExpression], run: coalescing },
    Check { ids: &["Unity.NoNullPropagation"], kinds: &[Kind::ConditionalAccessExpression], run: propagation },
    Check { ids: &["Unity.NoNullPatternMatching"], kinds: &[Kind::IsPatternExpression, Kind::IsExpression], run: null_pattern },
    Check { ids: &["Unity.Entities.NotUpdatedComponentLookup"], kinds: &[Kind::VariableDeclarator], run: lookups },
    Check { ids: &["Unity.BurstCreatingManagedType"], kinds: CREATIONS, run: burst_creation },
    Check { ids: &["Unity.BurstTypeofExpression"], kinds: &[Kind::TypeofExpression], run: burst_typeof },
    Check { ids: &["Unity.BurstBoxingNotSupported"], kinds: &[Kind::CastExpression], run: burst_boxing },
    Check { ids: &["Unity.BurstForeachNotSupported"], kinds: &[Kind::ForeachStatement], run: burst_foreach },
    Check {
        ids: &["Unity.BurstStringFormatInvalidFormat", "Unity.BurstStringFormatInvalidArgument"],
        kinds: &[Kind::InvocationExpression],
        run: burst_string_format,
    },
    Check { ids: &["Unity.BurstTryNotSupported"], kinds: &[Kind::TryStatement], run: burst_try },
    Check { ids: &["Unity.BurstAccessingManagedIndexer"], kinds: &[Kind::ElementAccessExpression], run: burst_indexer },
    Check { ids: &["Unity.BurstLocalStringVariableDeclaration"], kinds: &[Kind::VariableDeclarator], run: burst_string },
    Check {
        ids: &[
            "Unity.BurstAccessingManagedMethod",
            "Unity.BurstFunctionSignatureContainsManagedTypes",
            "Unity.BurstDebugLogInvalidArgument",
            "Unity.BurstSharedStaticCreate",
        ],
        kinds: &[Kind::InvocationExpression],
        run: burst_call,
    },
    Check {
        ids: &["Unity.BurstLoadingManagedType", "Unity.BurstLoadingStaticNotReadonly", "Unity.BurstWriteStaticField"],
        kinds: &[Kind::Identifier],
        run: burst_load,
    },
    Check { ids: &["Unity.Entities.AspectWrongFieldsType"], kinds: &[Kind::FieldDeclaration], run: aspect_fields },
    Check {
        ids: &["Unity.Entities.InconsistentModifiersForDotsInheritor", "Unity.Entities.MustBeStructForDotsInheritor"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration],
        run: dots_inheritor,
    },
    Check { ids: &["Unity.InefficientMultidimensionalArrayUsage"], kinds: &[Kind::VariableDeclarator, Kind::ElementAccessExpression], run: multidimensional },
    Check { ids: &["Unity.PreferAddressByIdToGraphicsParams"], kinds: &[Kind::InvocationExpression], run: graphics_params },
    Check {
        ids: &[
            "Unity.LoadSceneUnknownSceneName",
            "Unity.LoadSceneUnexistingScene",
            "Unity.LoadSceneWrongIndex",
            "Unity.LoadSceneAmbiguousSceneName",
            "Unity.LoadSceneDisabledSceneName",
            "Unity.UnknownAnimatorStateName",
        ],
        kinds: &[Kind::InvocationExpression],
        run: scene_and_animator,
    },
    Check {
        ids: &["Unity.InefficientPropertyAccess"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::AccessorDeclaration,
            Kind::LocalFunctionStatement,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::DestructorDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
        ],
        run: inefficient_property_access,
    },
];

fn project_tags<'a>(ctx: &Ctx<'a, '_>) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(ctx.project.info.dir.join("ProjectSettings").join("TagManager.asset")).ok()?;
    let mut tags = vec![
        "Untagged".to_string(),
        "Respawn".to_string(),
        "Finish".to_string(),
        "EditorOnly".to_string(),
        "MainCamera".to_string(),
        "Player".to_string(),
        "GameController".to_string(),
    ];
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "tags:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(rest) = t.strip_prefix("- ") {
            tags.push(rest.trim().trim_matches('"').to_string());
        } else if !t.is_empty() && !t.starts_with('#') {
            break;
        }
    }
    Some(tags)
}

fn unknown_tag<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(tags) = project_tags(ctx) else { return };
    let check = |ctx: &mut Ctx<'a, '_>, at: Node<'a>, text: &str| {
        if !tags.iter().any(|t| t == text) {
            ctx.report("Unity.UnknownTag", at, format!("No tag `{text}` is defined in Tags & Layers"));
        }
    };
    match node.kind() {
        Kind::InvocationExpression => {
            let Some(m) = ctx.model.call(node) else { return };
            let api = m.container.is_named("UnityEngine", "Component") && m.name == "CompareTag"
                || m.container.is_named("UnityEngine", "GameObject") && matches!(m.name, "FindWithTag" | "FindGameObjectsWithTag");
            if api {
                if let Some((e, text)) = literal(ctx, node) {
                    check(ctx, e, text);
                }
            }
        }
        Kind::BinaryExpression if matches!(node.op(), "==" | "!=") => {
            let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
            let is_tag = |n: Node<'a>| {
                n.is(Kind::Identifier) && n.text() == "tag" || n.is(Kind::MemberAccessExpression) && n.name().is_some_and(|name| name.text() == "tag")
            };
            let literal_side = if is_tag(l) {
                r
            } else if is_tag(r) {
                l
            } else {
                return;
            };
            if literal_side.kind().is_string_literal() {
                if let Some(text) = ctx.model.constant(literal_side).and_then(Const::as_str) {
                    check(ctx, literal_side, text);
                }
            }
        }
        Kind::AssignmentExpression if node.op() == "=" => {
            let Some(l) = node.left().filter(|l| {
                l.is(Kind::Identifier) && l.text() == "tag" || l.is(Kind::MemberAccessExpression) && l.name().is_some_and(|name| name.text() == "tag")
            }) else {
                return;
            };
            let Some(r) = node.right().filter(|r| r.kind().is_string_literal()) else { return };
            let _ = l;
            if let Some(text) = ctx.model.constant(r).and_then(Const::as_str) {
                check(ctx, r, text);
            }
        }
        _ => {}
    }
}

fn project_layers<'a>(ctx: &Ctx<'a, '_>) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(ctx.project.info.dir.join("ProjectSettings").join("TagManager.asset")).ok()?;
    let mut layers = vec!["Default".to_string(), "TransparentFX".to_string(), "Ignore Raycast".to_string(), "Water".to_string(), "UI".to_string()];
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "layers:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(rest) = t.strip_prefix("- ") {
            let name = rest.trim().trim_matches('"');
            if !name.is_empty() {
                layers.push(name.to_string());
            }
        } else if !t.is_empty() && !t.starts_with('#') {
            break;
        }
    }
    Some(layers)
}

fn unknown_layer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(layers) = project_layers(ctx) else { return };
    let Some(m) = ctx.model.call(node) else { return };
    if !(m.container.is_named("UnityEngine", "LayerMask") && m.name == "NameToLayer") {
        return;
    }
    let Some((e, text)) = literal(ctx, node) else { return };
    if !layers.iter().any(|l| l == text) {
        ctx.report("Unity.UnknownLayer", e, format!("No layer `{text}` is defined in Tags & Layers"));
    }
}

fn project_axes<'a>(ctx: &Ctx<'a, '_>) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(ctx.project.info.dir.join("ProjectSettings").join("InputManager.asset")).ok()?;
    let mut axes = vec![
        "Horizontal".to_string(),
        "Vertical".to_string(),
        "Fire1".to_string(),
        "Fire2".to_string(),
        "Fire3".to_string(),
        "Jump".to_string(),
        "Mouse X".to_string(),
        "Mouse Y".to_string(),
        "Mouse ScrollWheel".to_string(),
        "Submit".to_string(),
        "Cancel".to_string(),
    ];
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("m_Name:") {
            let name = rest.trim().trim_matches('"');
            if !name.is_empty() && !axes.iter().any(|a| a == name) {
                axes.push(name.to_string());
            }
        }
    }
    Some(axes)
}

fn unknown_input_axis<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(axes) = project_axes(ctx) else { return };
    let Some(m) = ctx.model.call(node) else { return };
    let api = m.container.is_named("UnityEngine", "Input") && matches!(m.name, "GetAxis" | "GetAxisRaw" | "GetButton" | "GetButtonDown" | "GetButtonUp");
    if !api {
        return;
    }
    let Some((e, text)) = literal(ctx, node) else { return };
    if !axes.iter().any(|a| a == text) {
        ctx.report("Unity.UnknownInputAxes", e, format!("No input axis `{text}` is defined in the Input Manager"));
    }
}

fn shared_static<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.model.call(node).is_some_and(|m| m.container.is_named("Unity.Burst", "SharedStatic")) {
        return;
    }
    let Some(arg) = node.expr().and_then(Node::expr).and_then(|e| e.find(Kind::TypeArgumentList)).and_then(Node::first_named) else { return };
    let ty = ctx.model.ty(arg);
    if ty.is_known() && is_managed_type(ty, 0) {
        ctx.report("Unity.SharedStaticUnmanagedType", arg, "`SharedStatic<T>` requires `T` to be unmanaged");
    }
}

fn is_managed_type<'a>(ty: Ty<'a>, depth: u32) -> bool {
    if ty.is_pointer() || matches!(ty.kind, TyKind::FnPointer(_)) || !ty.is_known() || ty.is_void() {
        return false;
    }
    if let TyKind::Param(p) = ty.kind {
        return !p.constraints().unmanaged;
    }
    if let Some(elements) = ty.tuple_elements() {
        return elements.iter().any(|e| is_managed_type(*e, depth + 1));
    }
    let Some(d) = ty.def() else { return ty.is_reference_type() };
    if d.kind != TypeKind::Struct || d.special != Special::None || depth > 8 {
        return ty.is_reference_type();
    }
    d.is_source()
        && d.members()
            .all
            .iter()
            .filter(|m| !m.is_static() && (m.is_field() || m.is_property() && m.flags.has(Flags::AUTO)))
            .any(|m| is_managed_type(m.ty, depth + 1))
}

fn draw_gizmo_parameter<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node) else { return };
    if !m.attributes().iter().any(|a| a.ty.def().is_some_and(|d| d.namespace == "UnityEditor" && matches!(d.name, "DrawGizmo" | "DrawGizmoAttribute"))) {
        return;
    }
    let Some(param) = m.params.first() else { return };
    let Some(ty) = param.ty.def() else { return };
    if derives(ctx.project, ty, "UnityEngine", "Component") {
        return;
    }
    let range = node.params().next().and_then(|p| p.find(Kind::Identifier).map(Node::range)).unwrap_or_else(|| node.name().map_or(node.range(), Node::range));
    ctx.report("Unity.ParameterNotDerivedFromComponent", range, "`DrawGizmo` expects its first parameter to derive from `Component`");
}

fn literal<'a>(ctx: &Ctx<'a, '_>, call: Node<'a>) -> Option<(Node<'a>, &'a str)> {
    let e = call.args().next()?.expr()?.unparen();
    let text = e.kind().is_string_literal().then(|| ctx.model.constant(e).and_then(Const::as_str)).flatten()?;
    Some((e, text))
}

/// The part of a literal between the quotes.
fn content<'a>(e: Node<'a>) -> std::ops::Range<u32> {
    let start = e.start() + e.text().find('"').map_or(0, |i| i as u32 + 1);
    start..e.end() - 1
}

fn expected(message: &Message) -> String {
    let short = |p: &(&'static str, bool)| p.0.rsplit('.').next().unwrap_or(p.0).to_string();
    message.params.iter().map(short).collect::<Vec<_>>().join(", ")
}

fn event_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    marked_function(ctx, node, m, name);
    let messages = unity::messages(ctx.project, m.container, m.name);
    if messages.is_empty() || m.is_override() {
        return;
    }
    let valid = |m: MemberRef<'a>| messages.iter().any(|x| unity::fits(x, m));
    let overloads = m.container.members().named(m.name);
    if valid(m) {
        if overloads.iter().filter(|o| valid(o)).count() > 1 {
            let end = node.child(Field::Parameters).map_or(name.end(), Node::end);
            ctx.report("Unity.DuplicateEventFunction", name.start()..end, "Unity calls only one of the functions with this name");
        }
        let empty = node.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments());
        if empty && !m.is_overridable() && !node.has(Kind::AttributeList) {
            let edits = if node.has_comments() { vec![] } else { vec![delete(cslint_rules_base::statements::whole_lines(node))] };
            ctx.report_fix("Unity.RedundantEventFunction", node, "Unity still spends time on calling this", Safety::Safe, edits);
        }
        return;
    }
    if overloads.iter().any(|o| valid(o)) {
        return;
    }
    let message = messages[0];
    signature(ctx, node, m, name, message.is_static, message.coroutine, message);
}

/// Points at the part of a signature that Unity does not accept.
fn signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, name: Node<'a>, is_static: bool, coroutine: bool, message: &Message) {
    let id = "Unity.IncorrectMethodSignature";
    let result = unity::is_type(m.ty, message.result) || coroutine && m.ty.is_named("System.Collections", "IEnumerator", 0);
    let required = message.params.iter().filter(|p| !p.1).count();
    let count = m.params.len();
    let params = (count == message.params.len() || count == required) && m.params.iter().zip(&message.params).all(|(p, q)| unity::is_type(p.ty, q.0));
    let wrong = [m.is_static() != is_static, !result, !params, !m.type_params.is_empty()];
    if wrong.iter().filter(|w| **w).count() != 1 {
        if wrong.contains(&true) {
            ctx.report(id, name, "Unity does not call a function with this signature");
        }
        return;
    }
    if wrong[0] {
        match node.modifiers().find(|x| x.text() == "static") {
            Some(s) => {
                ctx.report_fix(id, s, "Unity calls this on an instance", Safety::Suggestion, vec![cslint_rules_base::edits::without_word(s)]);
            }
            None => {
                let edits = node.ty().map(|t| vec![insert(t.start(), "static ")]).unwrap_or_default();
                ctx.report_fix(id, name, "Unity only calls this if it is static", Safety::Suggestion, edits);
            }
        }
    } else if wrong[1] {
        ctx.report(id, node.ty().unwrap_or(name), format!("Unity expects `{}` here", message.result.rsplit('.').next().unwrap_or("void")));
    } else if wrong[2] {
        let Some(list) = node.child(Field::Parameters) else { return };
        let mut written = node.params();
        let range = match (written.next(), node.params().last()) {
            (Some(a), Some(b)) => a.start()..b.end(),
            _ => list.range(),
        };
        ctx.report(id, range, format!("Unity passes `({})`", expected(message)));
    } else if let Some(t) = node.child(Field::TypeParameters) {
        ctx.report(id, t, "Unity does not call generic functions");
    }
}

fn marked_function<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>, name: Node<'a>) {
    let plain = Message { owner: "", name: "", is_static: true, coroutine: false, result: "System.Void", params: vec![] };
    for a in m.attributes() {
        let Some(d) = a.ty.def() else { continue };
        match (d.namespace, d.name) {
            ("UnityEditor", "InitializeOnLoadMethodAttribute")
            | ("UnityEngine", "RuntimeInitializeOnLoadMethodAttribute")
            | ("UnityEditor.Callbacks", "DidReloadScripts") => {
                signature(ctx, node, m, name, true, false, &plain);
            }
            ("UnityEditor", "MenuItem") => {
                let validates = a.const_arg(1).and_then(Const::as_bool) == Some(true);
                let result = if validates { m.ty.is_bool() } else { m.ty.is_void() };
                let params = m.params.is_empty() || m.params.len() == 1 && m.params[0].ty.is_named("UnityEditor", "MenuCommand", 0);
                if !(result && params && m.is_static() && m.type_params.is_empty()) {
                    ctx.report("Unity.IncorrectMethodSignature", name, "Unity does not call a function with this signature");
                }
            }
            _ => {}
        }
    }
}

fn instantiation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let Some(d) = ty.def() else { return };
    let named = node.ty().map(|t| t.text()).filter(|_| node.child(Field::Initializer).is_none() && node.args().next().is_none());
    if derives(ctx.project, d, "UnityEngine", "MonoBehaviour") {
        let within = ctx.model.enclosing_type(node).is_some_and(|t| derives(ctx.project, t, "UnityEngine", "Component"));
        let attached = within && ctx.model.enclosing_member(node).is_some_and(|m| !m.is_static());
        let edits = named.filter(|_| attached).map(|n| replace(node, format!("gameObject.AddComponent<{n}>()"))).into_iter().collect();
        ctx.report_fix("Unity.IncorrectMonoBehaviourInstantiation", node, "Unity has to create this: `AddComponent`", Safety::Suggestion, edits);
    } else if derives(ctx.project, d, "UnityEngine", "ScriptableObject") {
        let edits = named.map(|n| replace(node, format!("ScriptableObject.CreateInstance<{n}>()"))).into_iter().collect();
        ctx.report_fix("Unity.IncorrectScriptableObjectInstantiation", node, "Unity has to create this: `CreateInstance`", Safety::Suggestion, edits);
    }
}

fn late_parent<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let declarators: Vec<Node<'a>> = node.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect();
    let [d] = declarators[..] else { return };
    let (Some(local), Some(call)) = (ctx.model.declared(d), d.child(Field::Value)) else { return };
    let clones = ctx.model.call(call).is_some_and(|m| m.is("UnityEngine", "Object", "Instantiate"));
    let args: Vec<Node<'a>> = call.args().collect();
    if !clones || args.len() != 1 {
        return;
    }
    let Some(e) = node.next_named().filter(|s| s.is(Kind::ExpressionStatement)).and_then(Node::expr) else { return };
    let (target, parent, stays) = match e.kind() {
        Kind::AssignmentExpression if e.op() == "=" => (e.left(), e.right(), "true"),
        Kind::InvocationExpression => {
            let given: Vec<Node<'a>> = e.args().filter_map(Node::expr).collect();
            (e.expr(), given.first().copied(), given.get(1).map_or("true", |g| g.text()))
        }
        _ => return,
    };
    let (Some(target), Some(parent)) = (target, parent) else { return };
    let sets = matches!(target.name().map(Node::text), Some("parent" | "SetParent"));
    let own = target.expr().filter(|t| t.is(Kind::MemberAccessExpression) && t.name().is_some_and(|n| n.text() == "transform")).and_then(Node::expr);
    if sets && own.and_then(|o| ctx.model.local(o)) == Some(local) && !parent.walk().any(|n| ctx.model.local(n) == Some(local)) {
        let edits = if ctx.file.has_trivia(node.end()..e.end()) {
            vec![]
        } else {
            let end = e.parent().map_or(e.end(), Node::end);
            vec![insert(args[0].end(), format!(", {}, {stays}", parent.text())), delete(node.end()..end)]
        };
        ctx.report_fix("Unity.InstantiateWithoutParent", target, "Pass the parent to `Instantiate`, or the object is moved twice", Safety::Suggestion, edits);
    }
}

/// The component or asset class a string names.
fn type_named<'a>(ctx: &Ctx<'a, '_>, name: &str) -> Option<TypeRef<'a>> {
    let (namespace, short) = name.rsplit_once('.').unwrap_or(("", name));
    ctx.project
        .types
        .get()
        .into_iter()
        .flatten()
        .copied()
        .find(|t| t.name == short && (namespace.is_empty() || t.namespace == namespace))
        .or_else(|| ctx.project.find_type(if namespace.is_empty() { "UnityEngine" } else { namespace }, short, 0))
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let Some(name) = node.expr().map(|e| e.name().unwrap_or(e)) else { return };
    match (m.container.namespace, m.container.name, m.name) {
        ("UnityEngine", "GameObject" | "Component" | "ScriptableObject", "GetComponent" | "AddComponent" | "CreateInstance") => {
            let Some((e, text)) = literal(ctx, node) else { return };
            let base = if m.name == "CreateInstance" { "ScriptableObject" } else { "Component" };
            match type_named(ctx, text) {
                Some(t) if derives(ctx.project, t, "UnityEngine", base) => {
                    let visible = ctx.model.enclosing_type(node).is_some_and(|c| c.namespace == t.namespace) || t.namespace == "UnityEngine";
                    let edits =
                        if visible && name.is(Kind::Identifier) { vec![insert(name.end(), format!("<{}>", t.name)), delete(e.range())] } else { vec![] };
                    ctx.report_fix(
                        "Unity.PreferGenericMethodOverload",
                        e,
                        format!("`{}<{}>()` needs no lookup by name", m.name, t.name),
                        Safety::Suggestion,
                        edits,
                    );
                }
                Some(t) => {
                    let (id, expected) = if m.name == "CreateInstance" {
                        ("Unity.ExpectedScriptableObject", "ScriptableObject")
                    } else if t.is_source() {
                        ("Unity.ExpectedComponent", "MonoBehaviour")
                    } else {
                        ("Unity.ExpectedComponent", "Component")
                    };
                    ctx.report(id, content(e), format!("`{}` is not a `{expected}`", t.name));
                }
                None => ctx.report("Unity.UnresolvedComponentOrScriptableObject", content(e), format!("There is no `{base}` called `{text}`")),
            }
        }
        ("UnityEngine", "MonoBehaviour", "StartCoroutine" | "StopCoroutine" | "Invoke" | "InvokeRepeating" | "CancelInvoke" | "IsInvoking") => {
            let (Some((e, text)), Some(t)) = (literal(ctx, node), ctx.model.enclosing_type(node)) else { return };
            let named: Vec<MemberRef<'a>> = t.members().named(text).iter().copied().filter(|x| x.is_method()).collect();
            if !named.is_empty() && !named.iter().any(|x| unity::can_start(m, x)) {
                let wanted = if m.name.ends_with("Coroutine") { "IEnumerator" } else { "void" };
                ctx.report("Unity.IncorrectMethodSignatureInStringLiteral", content(e), format!("Unity looks for `{wanted} {text}()`"));
            }
        }
        ("UnityEngine", "Physics" | "Physics2D", _) => {
            let other = format!("{}NonAlloc", m.name.strip_suffix("All").unwrap_or(m.name));
            if !m.name.ends_with("NonAlloc") && !m.container.members().named(&other).is_empty() {
                ctx.report("Unity.PreferNonAllocApi", name, format!("`{other}` fills an array that can be kept"));
            }
        }
        ("UnityEditor", "PropertyDrawer", "OnGUI") if node.expr().and_then(Node::expr).is_some_and(|r| r.is(Kind::Base)) => {
            ctx.report("Unity.PropertyDrawerOnGUIBase", name, "The base version only draws `No GUI Implemented`");
        }
        ("UnityEngine", "Resources", "Load") => {
            if let Some((e, text)) = literal(ctx, node).filter(|(_, t)| !has_resource(ctx, t)) {
                ctx.report("Unity.UnknownResource", e, format!("No `Resources` folder contains `{text}`"));
            }
        }
        ("Unity.Entities", "SystemAPI", "GetSingleton") => {
            let Some(t) = ctx.model.enclosing_type(node).filter(|t| is_system(ctx, t)) else { return };
            let Some(wanted) = name.find(Kind::TypeArgumentList).and_then(Node::first_named).map(|a| ctx.model.ty(a)) else { return };
            let requested = t.decls.get().into_iter().flatten().flat_map(|d| d.walk()).filter(|n| n.is(Kind::GenericName)).any(|n| {
                n.first_leaf().text() == "RequireForUpdate"
                    && n.find(Kind::TypeArgumentList).and_then(Node::first_named).is_some_and(|a| ctx.model.ty(a).same(wanted) || a.text() == wanted.display())
            });
            if !requested {
                ctx.report(
                    "Unity.Entities.SingletonMustBeRequested",
                    node,
                    format!("This throws until a `{}` exists; call `RequireForUpdate` first", wanted.display()),
                );
            }
        }
        _ => {}
    }
}

fn is_system<'a>(ctx: &Ctx<'a, '_>, t: &TypeRef<'a>) -> bool {
    t.is_struct() && ctx.project.all_interfaces(t.self_ty()).into_iter().any(|i| i.is_named("Unity.Entities", "ISystem", 0))
}

fn has_resource<'a>(ctx: &Ctx<'a, '_>, name: &str) -> bool {
    fn search(dir: &std::path::Path, name: &str, depth: usize) -> bool {
        let Ok(entries) = std::fs::read_dir(dir) else { return false };
        entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).any(|p| {
            let within = p.file_name().is_some_and(|n| n == "Resources") && holds(&p.join(name));
            within || depth < 12 && search(&p, name, depth + 1)
        })
    }
    fn holds(path: &std::path::Path) -> bool {
        let (Some(dir), Some(stem)) = (path.parent(), path.file_name()) else { return false };
        std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| e.path().file_stem().is_some_and(|s| s.eq_ignore_ascii_case(stem)))
    }
    let assets = ctx.project.info.dir.join("Assets");
    // Packages bring resources of their own, but they are not part of the analyzed project.
    !assets.is_dir() || search(&assets, name, 0)
}

fn attributes<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(d) = node.name().and_then(|n| ctx.model.ty(n).def()) else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    let list = node.parent().filter(|l| l.find_all(Kind::Attribute).count() == 1);
    let whole = list.unwrap_or(node);
    let edits = if list.is_some() { vec![delete(whole.start()..whole.next_leaf().map_or(whole.end(), Node::start))] } else { vec![] };
    let attr = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    let expected = match (d.namespace, attr) {
        (
            "UnityEngine",
            "SerializeField" | "HideInInspector" | "Range" | "Min" | "Header" | "Space" | "Tooltip" | "Multiline" | "TextArea" | "ColorUsage" | "GradientUsage"
            | "SerializeReference",
        )
        | ("UnityEngine.Serialization", "FormerlySerializedAs") => "field",
        ("UnityEngine", "ContextMenu" | "RuntimeInitializeOnLoadMethod")
        | ("UnityEditor", "InitializeOnLoadMethod" | "MenuItem")
        | ("UnityEditor.Callbacks", "DidReloadScripts")
        | ("UnityEditor", "DrawGizmo") => "method",
        (
            "UnityEngine",
            "ExecuteInEditMode"
            | "ExecuteAlways"
            | "RequireComponent"
            | "AddComponentMenu"
            | "DisallowMultipleComponent"
            | "SelectionBase"
            | "HelpURL"
            | "CreateAssetMenu",
        )
        | ("UnityEditor", "CustomEditor" | "CanEditMultipleObjects") => "class",
        _ => "",
    };
    if !expected.is_empty() {
        let actual = if owner.is(Kind::FieldDeclaration) {
            "field"
        } else if owner.is_any(&[Kind::MethodDeclaration, Kind::ConstructorDeclaration]) {
            "method"
        } else if owner.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration]) {
            "class"
        } else {
            "other"
        };
        if actual != expected {
            ctx.report_fix("Unity.RedundantAttributeOnTarget", node, format!("Unity ignores `{}` on this declaration", d.name), Safety::Safe, edits.clone());
            return;
        }
    }
    if (d.namespace, d.name) == ("UnityEditor", "InitializeOnLoadAttribute") {
        let runs = ctx.model.type_at(owner).is_some_and(|t| t.members().all.iter().any(|m| m.kind == MemberKind::Constructor && m.is_static()));
        let starts = owner.walk().any(|n| n.is(Kind::ConstructorDeclaration) && n.has_modifier("static"));
        if !runs && !starts {
            ctx.report_fix("Unity.RedundantInitializeOnLoadAttribute", node, "Without a static constructor there is nothing to run", Safety::Safe, edits);
        }
        return;
    }
    if !owner.is(Kind::FieldDeclaration) {
        return;
    }
    let declarators: Vec<Node<'a>> = owner.walk().filter(|n| n.is(Kind::VariableDeclarator)).collect();
    let Some(m) = declarators.first().and_then(|v| ctx.model.member_at(*v)) else { return };
    match (d.namespace, d.name) {
        ("UnityEngine", "SerializeField") if !is_serialized(m) => {
            ctx.report_fix("Unity.RedundantSerializeFieldAttribute", node, "Unity never serializes such a field", Safety::Safe, edits);
        }
        ("UnityEngine", "HideInInspector") if !is_serialized(m) => {
            ctx.report_fix("Unity.RedundantHideInInspectorAttribute", node, "The inspector does not show this field anyway", Safety::Safe, edits);
        }
        ("UnityEngine.Serialization", "FormerlySerializedAsAttribute") => {
            if declarators.len() > 1 {
                let prefix = ctx.file.slice(owner.start()..declarators[0].start());
                let indent = ctx.file.indent_at(owner.start());
                let nl = ctx.file.newline();
                let text = declarators.iter().map(|d| format!("{prefix}{};", d.text())).collect::<Vec<_>>().join(&format!("{nl}{indent}"));
                ctx.report_fix(
                    "Unity.PossibleMisapplicationOfAttributeToMultipleFields",
                    node,
                    "All of these fields would take the same old value",
                    Safety::Safe,
                    vec![replace(owner, text)],
                );
                return;
            }
            let old = node.args().next().and_then(Node::expr).and_then(|e| ctx.model.constant(e)).and_then(Const::as_str);
            if !is_serialized(m) || old == Some(m.name) {
                ctx.report_fix("Unity.RedundantFormerlySerializedAsAttribute", node, "There is no older value to take over", Safety::Safe, edits);
            }
        }
        _ => {}
    }
}

fn mismatched_asmdef<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let root = &ctx.project.info.dir;
    if !root.join("ProjectSettings").join("ProjectVersion.txt").is_file() {
        return;
    }
    let mut pending = vec![root.clone()];
    let mut mismatches = Vec::new();
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "obj" || n == "Library" || n == "Temp") {
                    continue;
                }
                pending.push(path);
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("asmdef")) {
                let Some(name) = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                    .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_string))
                else {
                    continue;
                };
                let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if stem != name {
                    mismatches.push(name);
                }
            }
        }
    }
    for name in mismatches {
        ctx.report("MISMATCHED_ASMDEF_FILENAME", ctx.file.root().first_leaf().range(), format!("The file name does not match the assembly name `{name}`"));
    }
}

fn asmdef_files(root: &Path) -> Vec<PathBuf> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "obj" || n == "Library" || n == "Temp") {
                    continue;
                }
                pending.push(path);
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("asmdef")) {
                files.push(path);
            }
        }
    }
    files
}

fn prefer_guid_reference<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let root = &ctx.project.info.dir;
    if !root.join("ProjectSettings").join("ProjectVersion.txt").is_file() {
        return;
    }
    let mut named: Vec<(String, Option<String>)> = Vec::new();
    let mut sources: Vec<Vec<String>> = Vec::new();
    for path in asmdef_files(root) {
        let Some(value) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { continue };
        let Some(name) = value.get("name").and_then(|n| n.as_str()) else { continue };
        let meta = path.as_os_str().to_owned();
        let mut meta_path = PathBuf::from(meta);
        let mut name_os = meta_path.into_os_string();
        name_os.push(".meta");
        meta_path = PathBuf::from(name_os);
        let guid = std::fs::read_to_string(&meta_path)
            .ok()
            .and_then(|t| t.lines().find_map(|l| l.trim().strip_prefix("guid:").map(|g| g.trim().to_string())).filter(|g| !g.is_empty()));
        let refs =
            value.get("references").and_then(|r| r.as_array()).map(|a| a.iter().filter_map(|r| r.as_str().map(str::to_string)).collect()).unwrap_or_default();
        named.push((name.to_string(), guid));
        sources.push(refs);
    }
    for refs in sources {
        for r in refs {
            if r.starts_with("GUID:") {
                continue;
            }
            if named.iter().any(|(name, guid)| name == &r && guid.is_some()) {
                ctx.report(
                    "Unity.PreferGuidReference",
                    ctx.file.root().first_leaf().range(),
                    format!("Reference `{r}` can use the assembly GUID instead of its name"),
                );
            }
        }
    }
}

fn shortcuts<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let mut found: Vec<(&'a str, Node<'a>)> = Vec::new();
    for a in root.walk().filter(|n| n.is(Kind::Attribute)) {
        let item = a.name().is_some_and(|n| ctx.model.ty(n).is_named("UnityEditor", "MenuItem", 0));
        let Some(path) = a.args().next().and_then(Node::expr).filter(|_| item) else { continue };
        let keys = ctx.model.constant(path).and_then(Const::as_str).and_then(|t| t.rsplit_once(' ')).map(|(_, k)| k);
        if let Some(k) = keys.filter(|k| k.starts_with(['%', '#', '&', '_'])) {
            found.push((k, path));
        }
    }
    for (k, path) in &found {
        if found.iter().filter(|(o, _)| o == k).count() > 1 {
            ctx.report("Unity.DuplicateShortcut", *path, format!("Another menu item uses `{k}` as well"));
        }
    }
}

fn is_frequent<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    !ctx.unity.frequent.is_empty() && function(node).is_some_and(|f| ctx.unity.frequent.contains(&f))
}

fn frequent_calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !is_frequent(ctx, node) {
        return;
    }
    let expression = access_expression(node);
    let called = expression.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(expression));
    let slow = if let Some(m) = ctx.model.member(node) {
        if unity::is_main_camera(m) {
            let edits = (|| {
                let holder = expression.ancestors().find(|a| a.kind().is_type_declaration())?;
                let close = holder.last_leaf();
                if close.text() != "}" {
                    return None;
                }
                let ty = cslint_rules_base::edits::spell_type(ctx, expression, ctx.model.ty(expression));
                let field_name = cslint_rules_base::edits::fresh_name(expression, "_mainCamera");
                let field = format!("private static {ty} {field_name} = {};", expression.text());
                let mut edits = cslint_rules_base::edits::new_members(ctx, holder, std::slice::from_ref(&field));
                if edits.is_empty() {
                    edits.push(insert(close.start(), format!("{field} ")));
                }
                for n in holder
                    .descendants()
                    .filter(|n| n.is(Kind::MemberAccessExpression) && *n != expression && ctx.model.member(*n).is_some_and(unity::is_main_camera))
                {
                    edits.push(replace(n, field_name.clone()));
                }
                edits.push(replace(expression, field_name));
                Some(edits)
            })()
            .unwrap_or_default();
            ctx.report_fix(
                "Unity.PerformanceCriticalCodeCameraMain",
                expression,
                "This searches the scene; keep the camera in a field",
                Safety::Suggestion,
                edits,
            );
        }
        called && (unity::is_slow(m) || m.is_method() && m.decl.is_some_and(|d| ctx.unity.slow.contains(&d)))
    } else {
        // A lambda in a variable.
        let lambda = ctx.model.local(node).and_then(|l| l.decl.child(Field::Value)).filter(|v| called && v.kind().is_lambda());
        lambda.is_some_and(|v| v.walk().filter(|n| n.is_any(NAMES)).filter_map(|n| ctx.model.member(n)).any(|m| unity::is_slow(m) || unity::is_main_camera(m)))
    };
    if slow {
        let name = if node.is(Kind::GenericName) { node.first_leaf() } else { node };
        ctx.report("Unity.PerformanceCriticalCodeInvocation", name, "This is slow for code that runs all the time");
    }
}

fn is_vector<'a>(ty: Ty<'a>) -> bool {
    ty.def().is_some_and(|d| d.namespace == "UnityEngine" && matches!(d.name, "Vector2" | "Vector3" | "Vector4" | "Matrix4x4"))
}

fn explicit_tag_comparison<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let op = node.op();
    if !matches!(op, "==" | "!=") {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let tag_side = |e: Node<'a>| {
        let e = e.unparen();
        if !e.is(Kind::MemberAccessExpression) {
            return None;
        }
        let m = ctx.model.member(e)?;
        if m.name != "tag" || m.container.namespace != "UnityEngine" || !matches!(m.container.name, "Component" | "GameObject") {
            return None;
        }
        e.expr()
    };
    let (receiver, literal) = if let Some(recv) = tag_side(l) {
        (recv, r)
    } else if let Some(recv) = tag_side(r) {
        (recv, l)
    } else {
        return;
    };
    if ctx.model.constant(literal).and_then(Const::as_str).is_none() {
        return;
    }
    let call =
        if receiver.text() == "this" { format!("CompareTag({})", literal.text()) } else { format!("{}.CompareTag({})", receiver.text(), literal.text()) };
    let text = if op == "!=" { format!("!{call}") } else { call };
    ctx.report_fix("Unity.ExplicitTagComparison", node, "Use `CompareTag` instead of comparing the tag string", Safety::Suggestion, vec![replace(node, text)]);
}

fn factors<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if node.is(Kind::BinaryExpression) && node.op() == "*" {
        node.left().into_iter().for_each(|l| factors(l, out));
        out.extend(node.right());
    } else {
        out.push(node);
    }
}

fn frequent_operators<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let op = node.op();
    if !matches!(op, "==" | "!=" | "*") || !is_frequent(ctx, node) {
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    if op != "*" {
        let null = |e: Node<'a>| ctx.model.constant(e) == Some(&Const::Null);
        let compared = if null(r) { l } else { r };
        if (null(l) || null(r)) && is_object(ctx.project, ctx.model.ty(compared)) {
            if let Some(o) = node.operator() {
                let text = if op == "==" { format!("!({})", compared.text()) } else { format!("({})", compared.text()) };
                ctx.report_fix(
                    "Unity.PerformanceCriticalCodeNullComparison",
                    o,
                    "Unity's `==` is slow; test once and keep the answer",
                    Safety::Suggestion,
                    vec![replace(node, text)],
                );
            }
        }
        return;
    }
    if node.parent().is_some_and(|p| p.is(Kind::BinaryExpression) && p.op() == "*" && p.left() == Some(node)) {
        return;
    }
    let mut parts = Vec::new();
    factors(node, &mut parts);
    let scalar = |e: &Node<'a>| ctx.model.ty(*e).is_numeric();
    let first = parts.iter().position(|p| is_vector(ctx.model.ty(*p)));
    let Some(first) = first.filter(|_| is_vector(ctx.model.ty(node))) else { return };
    // Every number after the vector costs a multiplication for each of its parts.
    let after = parts[first + 1..].iter().filter(|p| scalar(p)).count();
    if after > 0 && after + usize::from(first > 0 && parts[..first].iter().all(&scalar)) > 1 {
        let simple = parts.iter().filter(|p| !scalar(p)).count() == 1 && !node.has_comments();
        let edits = if simple {
            let mut order: Vec<&str> = parts.iter().filter(|p| scalar(p)).map(|p| p.text()).collect();
            order.push(parts[first].text());
            vec![replace(node, order.join(" * "))]
        } else {
            vec![]
        };
        ctx.report_fix("Unity.InefficientMultiplicationOrder", node, "Multiply the numbers first", Safety::Suggestion, edits);
    }
}

fn coalescing<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if matches!(node.op(), "??" | "??=") && node.left().is_some_and(|l| is_object(ctx.project, ctx.model.ty(l))) {
        if let Some(o) = node.operator() {
            let message = "This does not notice destroyed objects; compare with `== null`";
            let edits = (|| {
                if node.op() != "??" {
                    return None;
                }
                let left = node.left()?.unparen();
                if !left.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
                    return None;
                }
                let right = node.right()?;
                Some(vec![replace(node, format!("({} == null ? {} : {})", left.text(), right.text(), left.text()))])
            })()
            .unwrap_or_default();
            ctx.report_fix("Unity.NoNullCoalescing", o, message, Safety::Suggestion, edits);
        }
    }
}

fn propagation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(e) = node.expr().filter(|e| is_object(ctx.project, ctx.model.ty(*e))) {
        if let Some(q) = e.next_sibling().or_else(|| e.last_leaf().next_leaf()) {
            ctx.report("Unity.NoNullPropagation", q.start()..q.start() + 1, "This does not notice destroyed objects; compare with `== null`");
        }
    }
}

fn null_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().or_else(|| node.left()).filter(|e| is_object(ctx.project, ctx.model.ty(*e))) else { return };
    let mut pattern = node.child(Field::Pattern).or_else(|| node.ty());
    while let Some(inner) = pattern.filter(|p| p.is_any(&[Kind::NegatedPattern, Kind::ParenthesizedPattern])) {
        pattern = inner.first_named();
    }
    let Some(p) = pattern else { return };
    let own = ctx.model.ty(e);
    let tests_null = p.text() == "null"
        || p.is(Kind::RecursivePattern) && p.ty().is_none() && p.walk().all(|n| !n.is(Kind::Subpattern))
        || p.kind().is_type() && ctx.model.ty(p).same(own)
        || p.is(Kind::TypePattern) && p.ty().or_else(|| p.first_named()).is_some_and(|t| ctx.model.ty(t).same(own))
        || p.is(Kind::ConstantPattern) && p.first_named().is_some_and(|t| ctx.model.is_type_name(t) && ctx.model.ty(t).same(own));
    if tests_null {
        ctx.report("Unity.NoNullPatternMatching", p, "This does not notice destroyed objects; compare with `== null`");
    }
}

fn lookups<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.is_field() && !m.is_static()), node.name()) else { return };
    let lookup = m.ty.def().is_some_and(|d| d.namespace == "Unity.Entities" && matches!(d.name, "ComponentLookup" | "BufferLookup"));
    if !lookup || !is_system(ctx, &m.container) {
        return;
    }
    let updated = m.container.decls.get().into_iter().flatten().flat_map(|d| d.walk()).filter(|n| n.is(Kind::InvocationExpression)).any(|c| {
        let access = c.expr().filter(|a| a.name().is_some_and(|n| n.text() == "Update")).and_then(Node::expr);
        access.is_some_and(|a| a.name().unwrap_or(a).text() == m.name)
    });
    if !updated {
        let message = format!("Call `{}.Update` before it is used", m.name);
        let edits = (|| {
            let method = m
                .container
                .decls
                .get()?
                .iter()
                .flat_map(|d| d.walk())
                .find(|n| n.is(Kind::MethodDeclaration) && n.name().is_some_and(|n| n.text() == "OnUpdate") && std::ptr::eq(n.file(), ctx.file))?;
            let param = method.params().next()?;
            let param_name = param.name()?.text();
            let body = method.body().filter(|b| b.is(Kind::Block))?;
            Some(vec![insert(body.start() + 1, format!(" {}.Update(ref {param_name});", m.name))])
        })()
        .unwrap_or_default();
        ctx.report_fix("Unity.Entities.NotUpdatedComponentLookup", name, message, Safety::Suggestion, edits);
    }
}

/// Code that Burst compiles. What an exception needs is left out of release builds.
fn in_burst<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    !ctx.unity.burst.is_empty()
        && function(node).is_some_and(|f| ctx.unity.burst.contains(&f))
        && !node.ancestors().any(|a| a.is_any(&[Kind::ThrowStatement, Kind::ThrowExpression]) || a.kind().is_lambda())
}

fn burst_creation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if in_burst(ctx, node) && is_managed(ctx.model.ty(node)) {
        ctx.report("Unity.BurstCreatingManagedType", node, "Burst cannot create objects of a class");
    }
}

fn burst_string_format<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !in_burst(ctx, node) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    if m.name != "Format" || !m.container.is_named("System", "String") {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let Some(format) = args.first().copied() else { return };
    let constant = ctx.model.constant(format).and_then(Const::as_str).is_some();
    let interpolated = format.unparen().is(Kind::InterpolatedStringExpression);
    if !constant && !interpolated {
        ctx.report("Unity.BurstStringFormatInvalidFormat", format, "Burst only accepts literal or constant format strings");
    }
    for arg in args.iter().skip(1) {
        let ty = ctx.model.ty(*arg);
        if !ty.is_known() || ty.has_error() {
            continue;
        }
        if !ty.is_value_type() || ty.is_string() {
            ctx.report("Unity.BurstStringFormatInvalidArgument", *arg, "Burst only accepts value-type arguments to `string.Format`");
        }
    }
}

fn burst_foreach<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if in_burst(ctx, node) {
        ctx.report("Unity.BurstForeachNotSupported", node.find(Kind::KwForeach).unwrap_or(node), "Burst does not support `foreach`");
    }
}

fn burst_try<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if in_burst(ctx, node) {
        ctx.report("Unity.BurstTryNotSupported", node, "Burst does not support `try`");
    }
}

fn burst_boxing<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !in_burst(ctx, node) {
        return;
    }
    let (Some(expr), Some(ty)) = (node.expr(), node.ty()) else { return };
    let source = ctx.model.ty(expr);
    let target = ctx.model.ty(ty);
    if source.is_known() && source.is_value_type() && source.nullable_underlying().is_none() && target.is_reference_type() {
        ctx.report("Unity.BurstBoxingNotSupported", node, "Burst does not support boxing");
    }
}

fn burst_typeof<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if in_burst(ctx, node) {
        ctx.report("Unity.BurstTypeofExpression", node, "Burst does not support `typeof`");
    }
}

fn burst_indexer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if in_burst(ctx, node) && node.expr().is_some_and(|e| is_managed(ctx.model.ty(e))) {
        ctx.report("Unity.BurstAccessingManagedIndexer", node, "Burst cannot use the indexer of a class");
    }
}

fn burst_string<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let inferred = node.parent().and_then(Node::ty).is_some_and(|t| t.is(Kind::ImplicitType));
    let Some(value) = node.child(Field::Value).filter(|_| inferred && in_burst(ctx, node)) else { return };
    if ctx.model.ty(value).is_string() {
        let ty = node.parent().and_then(Node::ty).filter(|t| t.is(Kind::ImplicitType));
        let edits = ty.map(|t| vec![replace(t, "string")]).unwrap_or_default();
        ctx.report_fix(
            "Unity.BurstLocalStringVariableDeclaration",
            value,
            "Name the type: a `FixedString` works in Burst, `string` does not",
            Safety::Safe,
            edits,
        );
    }
}

fn burst_call<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|_| in_burst(ctx, node)) else { return };
    let owner = (m.container.namespace, m.container.name);
    match (owner, m.name) {
        (("UnityEngine", "Debug"), "Log" | "LogWarning" | "LogError") => {
            let text = |ty: Ty<'a>| ty.is_string() || ty.def().is_some_and(|d| d.namespace == "Unity.Collections" && d.name.starts_with("FixedString"));
            if let Some(e) = node.args().next().and_then(Node::expr).filter(|e| !text(ctx.model.ty(*e))) {
                ctx.report("Unity.BurstDebugLogInvalidArgument", e, "In Burst only strings can be logged");
            }
        }
        (("Unity.Burst", "SharedStatic"), "GetOrCreate") if m.params.first().is_some_and(|p| p.ty.is_named("System", "Type", 0)) => {
            ctx.report("Unity.BurstSharedStaticCreate", node, "Burst needs the overload with type arguments");
        }
        (("System", "Enum"), "ToString") => {
            ctx.report("Unity.BurstFunctionSignatureContainsManagedTypes", node, "Burst cannot return a `string`");
        }
        (_, "ToString" | "GetHashCode" | "Equals" | "GetType") => {
            let receiver = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)).and_then(Node::expr);
            let ty = receiver.map(|r| ctx.model.ty(r));
            if ty.is_some_and(|t| t.is_string()) || m.is_static() {
                return;
            }
            if ty.is_some_and(Ty::is_enum) && m.name == "ToString" {
                ctx.report("Unity.BurstFunctionSignatureContainsManagedTypes", node, "Burst cannot return a `string`");
                return;
            }
            let boxed = matches!(owner, ("System", "Object" | "ValueType"));
            if boxed || m.name == "ToString" && m.params.is_empty() {
                ctx.report("Unity.BurstAccessingManagedMethod", node, format!("Burst cannot call `{}` here", m.name));
            }
        }
        _ if unity::has_managed_signature(m) && !unity::is_discarded(m) => {
            ctx.report("Unity.BurstFunctionSignatureContainsManagedTypes", node, format!("Burst cannot pass objects to or from `{}`", m.name));
        }
        _ => {}
    }
}

fn burst_load<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !in_burst(ctx, node) {
        return;
    }
    let expression = access_expression(node);
    let ty = if let Some(l) = ctx.model.local(node) {
        if l.decl.name() == Some(node) || l.decl == node {
            return;
        }
        l.ty
    } else if let Some(m) = ctx.model.member(node).filter(|m| m.is_field() || m.is_property()) {
        if m.is_field() && m.is_static() && !m.is_const() {
            match access_of(expression) {
                Access::Read if !m.flags.has(Flags::READONLY) => {
                    ctx.report("Unity.BurstLoadingStaticNotReadonly", expression, "Burst only reads static fields that are `readonly`");
                    return;
                }
                Access::Read => {}
                _ => {
                    ctx.report("Unity.BurstWriteStaticField", expression, "Burst cannot write static fields");
                    return;
                }
            }
        }
        m.ty
    } else {
        return;
    };
    if is_managed(ty) && access_of(expression) == Access::Read {
        ctx.report("Unity.BurstLoadingManagedType", expression, format!("Burst cannot use a `{}`", ty.display()));
    }
}

fn is_builtin_component_property<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    if !m.is_property() || m.is_static() || m.container.namespace != "UnityEngine" {
        return false;
    }
    if m.container.is_named("UnityEngine", "Component") || m.container.is_named("UnityEngine", "GameObject") {
        return m.name == "transform";
    }
    derives(ctx.project, m.container, "UnityEngine", "Transform")
        && matches!(
            m.name,
            "position"
                | "localPosition"
                | "rotation"
                | "localRotation"
                | "eulerAngles"
                | "localEulerAngles"
                | "localScale"
                | "lossyScale"
                | "forward"
                | "up"
                | "right"
                | "parent"
                | "root"
        )
}

fn property_access<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Option<(MemberRef<'a>, Access)> {
    if !node.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
        return None;
    }
    if node.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(node)) {
        return None;
    }
    let m = ctx.model.member(node)?;
    if !is_builtin_component_property(ctx, m) {
        return None;
    }
    Some((m, access_of(node)))
}

fn chain_leaf<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> (Node<'a>, MemberRef<'a>) {
    let mut current = node;
    while let Some(parent) = current.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(current)) {
        if ctx.model.member(parent).is_some_and(|m| is_builtin_component_property(ctx, m)) {
            current = parent;
        } else {
            break;
        }
    }
    (current, ctx.model.member(current).unwrap_or(ctx.model.member(node).unwrap()))
}

fn simple_write<'a>(node: Node<'a>) -> bool {
    access_of(node) == Access::Write && node.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.op() == "=" && p.left() == Some(node))
}

fn canonical_receiver<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> String {
    if node.is(Kind::Identifier) {
        if ctx.model.local(node).is_some() {
            return node.text().to_string();
        }
        if ctx.model.member(node).is_some() {
            return format!("this.{}", node.text());
        }
        return node.text().to_string();
    }
    if node.is(Kind::MemberAccessExpression) && node.expr().is_some_and(|r| r.is(Kind::This)) {
        if let Some(name) = node.name() {
            return format!("this.{}", name.text());
        }
    }
    node.text().to_string()
}

fn access_receiver<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> String {
    if node.is(Kind::MemberAccessExpression) { node.expr().map_or_else(|| "this".to_string(), |e| canonical_receiver(ctx, e)) } else { "this".to_string() }
}

fn inefficient_property_access<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]) && node.find(Kind::AccessorList).is_some() {
        return;
    }
    if !unity::is_unity(ctx.project) {
        return;
    }
    let mut state: HashMap<(String, MemberRef<'a>), (bool, bool)> = HashMap::new();
    for access in node.walk_same_function() {
        if access.is_any(&[
            Kind::IfStatement,
            Kind::ForStatement,
            Kind::ForeachStatement,
            Kind::WhileStatement,
            Kind::DoStatement,
            Kind::SwitchStatement,
            Kind::TryStatement,
            Kind::UsingStatement,
            Kind::LockStatement,
            Kind::FixedStatement,
            Kind::CheckedStatement,
            Kind::UnsafeStatement,
        ]) {
            state.clear();
            continue;
        }
        let Some((m, kind)) = property_access(ctx, access) else { continue };
        let key = (access_receiver(ctx, access), m);
        let (seen, read) = state.get(&key).copied().unwrap_or((false, false));
        let leaf = chain_leaf(ctx, access);
        let leaf_simple_write = simple_write(leaf.0);
        let leaf_receiver = if leaf.0.is(Kind::MemberAccessExpression) { access_receiver(ctx, leaf.0) } else { access_receiver(ctx, access) };
        let leaf_key = (leaf_receiver, leaf.1);
        let leaf_read = state.get(&leaf_key).is_some_and(|(_, r)| *r);
        let skip = match kind {
            Access::Write if simple_write(access) => read,
            Access::Read if leaf_simple_write && leaf_read => true,
            _ => false,
        };
        if seen && !skip {
            ctx.report("Unity.InefficientPropertyAccess", access, "Repeated property access of built in component is inefficient");
        }
        let entry = state.entry(key).or_insert((false, false));
        entry.0 = true;
        if kind != Access::Write {
            entry.1 = true;
        }
    }
}

/// For [`super::solution`]: functions Unity calls without any code that says so.
pub fn is_called_by_unity<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    m.is_method()
        && unity::is_unity(ctx.project)
        && (ctx.unity.started.contains(&m) || unity::messages(ctx.project, m.container, m.name).iter().any(|x| unity::fits(x, m)))
}

/// For [`super::solution`]: fields that get their value in the editor.
pub fn is_filled_by_unity<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>) -> bool {
    is_serialized(m) && is_object(ctx.project, m.container.self_ty())
}

/// For [`super::solution`]: scenes, assets and systems name these types, not code.
pub fn is_known_to_unity<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    is_object(ctx.project, t.self_ty()) || is_generated_from(ctx, t)
}

/// The source generators of Unity's entities add another part to such a type.
pub fn is_generated_from<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    let entities = |x: Ty<'a>| x.def().is_some_and(|d| d.namespace == "Unity.Entities");
    ctx.project.base_chain(t.self_ty()).skip(1).any(entities) || ctx.project.all_interfaces(t.self_ty()).into_iter().any(entities)
}

/// Attributes that describe a field or class to the editor or the compiler, and do not call anything.
pub fn is_descriptive(namespace: &str, name: &str) -> bool {
    match namespace {
        "UnityEngine" => !matches!(name, "ContextMenu" | "AddComponentMenu" | "RuntimeInitializeOnLoadMethodAttribute" | "CreateAssetMenuAttribute"),
        "UnityEngine.Serialization" | "Sirenix.OdinInspector" | "Unity.Burst" | "Unity.Collections" => true,
        _ => false,
    }
}

fn dots_inheritor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !unity::is_unity(ctx.project) || !node.is_any(&[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration]) {
        return;
    }
    let Some(t) = ctx.model.type_at(node) else { return };
    if t.is_named("Unity.Entities", "IAspect") || t.is_named("Unity.Entities", "IJobEntity") || t.is_named("Unity.Entities", "ISystem") {
        return;
    }
    let interfaces = ctx.project.all_interfaces(t.self_ty());
    let has = |name: &str| interfaces.iter().any(|i| i.is_named("Unity.Entities", name, 0));
    let aspect = has("IAspect");
    let job = !aspect && has("IJobEntity");
    let system = !aspect && !job && has("ISystem");
    if !(aspect || job || system) {
        return;
    }
    let Some(name) = node.name() else { return };
    let must_readonly = aspect;
    let must_partial = aspect || job || system;
    let must_struct = !node.has(Kind::KwStruct);
    let parent = if aspect {
        "IAspect"
    } else if job {
        "IJobEntity"
    } else {
        "ISystem"
    };
    let missing_partial = must_partial && !node.has_modifier("partial");
    let missing_readonly = must_readonly && !node.has_modifier("readonly");
    if missing_partial || missing_readonly {
        let keyword = node.find(Kind::KwClass).or_else(|| node.find(Kind::KwStruct)).or_else(|| node.find(Kind::KwRecord));
        let mut add = String::new();
        if missing_readonly && !must_struct {
            add.push_str("readonly ");
        }
        if missing_partial {
            add.push_str("partial ");
        }
        let at = if missing_readonly && !missing_partial {
            node.modifiers().find(|m| m.text() == "partial").map_or_else(|| keyword.map(Node::start), |m| Some(m.start()))
        } else {
            keyword.map(Node::start)
        };
        let edits = if add.is_empty() { vec![] } else { at.map(|at| vec![insert(at, add)]).unwrap_or_default() };
        let mut missing = Vec::new();
        if missing_partial {
            missing.push("partial");
        }
        if missing_readonly {
            missing.push("readonly");
        }
        ctx.report_fix(
            "Unity.Entities.InconsistentModifiersForDotsInheritor",
            name,
            format!("`{}` implements `{parent}` and must be `{}`", name.text(), missing.join("` and `")),
            Safety::Suggestion,
            edits,
        );
    }
    if must_struct {
        let edits = node.find(Kind::KwClass).map(|k| vec![replace(k, "struct")]).unwrap_or_default();
        ctx.report_fix(
            "Unity.Entities.MustBeStructForDotsInheritor",
            name,
            format!("`{}` implements `{parent}` and must be a struct", name.text()),
            Safety::Suggestion,
            edits,
        );
    }
}

fn aspect_fields<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !unity::is_unity(ctx.project) {
        return;
    }
    let Some(owner) = node.ancestors().find(|a| a.kind().is_type_declaration()) else { return };
    let Some(t) = ctx.model.type_at(owner) else { return };
    if t.is_named("Unity.Entities", "IAspect") {
        return;
    }
    if !ctx.project.all_interfaces(t.self_ty()).iter().any(|i| i.is_named("Unity.Entities", "IAspect", 0)) {
        return;
    }
    let Some(type_node) = node.find(Kind::VariableDeclaration).and_then(Node::ty) else { return };
    let ty = ctx.model.ty(type_node);
    let Some(d) = ty.def() else { return };
    if d.kind != TypeKind::Struct || !ctx.project.all_interfaces(ty).iter().any(|i| i.is_named("Unity.Entities", "IComponentData", 0)) {
        return;
    }
    let names: Vec<&str> = node.walk().filter(|n| n.is(Kind::VariableDeclarator)).filter_map(|d| d.name().map(Node::text)).collect();
    for name in names {
        ctx.report(
            "Unity.Entities.AspectWrongFieldsType",
            type_node,
            format!("`{}`'s field `{name}` must be of type RefRW, RefRO, EnabledRefRW, EnabledRefRO, DynamicBuffer, or Entity", t.name),
        );
    }
}

fn is_multidimensional<'a>(ty: Ty<'a>) -> bool {
    matches!(ty.kind, TyKind::Array(_, rank) if rank > 1)
}

fn multidimensional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !unity::is_unity(ctx.project) {
        return;
    }
    if node.is(Kind::VariableDeclarator) {
        multidimensional_declaration(ctx, node);
    } else if node.is(Kind::ElementAccessExpression) {
        multidimensional_access(ctx, node);
    }
}

fn multidimensional_declaration<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(decl) = node.parent().filter(|p| p.is(Kind::VariableDeclaration)) else { return };
    let Some(owner) = decl.parent() else { return };
    let is_field = owner.is(Kind::FieldDeclaration);
    if !is_field && !owner.is(Kind::LocalDeclarationStatement) {
        return;
    }
    let Some(ty_node) = decl.ty() else { return };
    if !is_multidimensional(ctx.model.ty(ty_node)) {
        return;
    }
    let value = node.child(Field::Value);
    if value.is_some_and(|v| !v.is(Kind::ArrayCreationExpression)) {
        return;
    }
    let target = if is_field {
        let Some(m) = ctx.model.member_at(node) else { return };
        if m.access != SymAccess::Private {
            return;
        }
        Sym::Member(m)
    } else {
        let Some(l) = ctx.model.declared(node) else { return };
        Sym::Local(l)
    };
    let Some(name) = node.name() else { return };
    for (n, info) in ctx.model.nodes() {
        if !n.is(Kind::Identifier) || n == name || info.sym != target {
            continue;
        }
        let usage = access_expression(n);
        if !usage.parent().is_some_and(|p| p.is(Kind::ElementAccessExpression) && p.expr() == Some(usage)) {
            return;
        }
    }
    ctx.report(
        "Unity.InefficientMultidimensionalArrayUsage",
        name,
        "Accessing multidimensional arrays is inefficient. Use a jagged or one-dimensional array instead",
    );
}

fn multidimensional_access<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(qualifier) = node.expr().filter(|q| q.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])) else { return };
    let (ty, decl) = if let Some(l) = ctx.model.local(qualifier) {
        if l.kind != LocalKind::Local {
            return;
        }
        (l.ty, l.decl)
    } else if let Some(m) = ctx.model.member(qualifier) {
        if !m.is_field() || m.access != SymAccess::Private {
            return;
        }
        let Some(decl) = m.decl else { return };
        (m.ty, decl)
    } else {
        return;
    };
    if !is_multidimensional(ty) || !std::ptr::eq(decl.file(), ctx.file) || !decl.is(Kind::VariableDeclarator) {
        return;
    }
    ctx.report(
        "Unity.InefficientMultidimensionalArrayUsage",
        node,
        "Accessing multidimensional arrays is inefficient. Use a jagged or one-dimensional array instead",
    );
}

fn graphics_params<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !unity::is_unity(ctx.project) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    let container = m.container;
    if container.namespace != "UnityEngine"
        || !matches!(container.name, "Animator" | "Shader" | "ComputeShader" | "Material" | "MaterialPropertyBlock" | "CommandBuffer")
        || !m.is_method()
        || !m.type_params.is_empty()
        || !(m.name.starts_with("Get") || m.name.starts_with("Set") || m.name.starts_with("Has"))
    {
        return;
    }
    let mut found: Option<usize> = None;
    for cand in container.members().named(m.name).iter().copied() {
        if cand == m || !cand.is_method() || cand.type_params.len() != m.type_params.len() || !cand.ty.same(m.ty) || cand.params.len() != m.params.len() {
            continue;
        }
        let mut pair = None;
        let mut matches = true;
        for (i, (sp, ip)) in m.params.iter().zip(cand.params).enumerate() {
            if sp.ty.is_string() && ip.ty.special() == Special::Int32 {
                if pair.is_some() {
                    matches = false;
                    break;
                }
                pair = Some(i);
            } else if !sp.ty.same(ip.ty) || sp.by_ref() != ip.by_ref() {
                matches = false;
                break;
            }
        }
        if !matches {
            continue;
        }
        if let Some(i) = pair {
            if found.is_some() {
                return;
            }
            found = Some(i);
        }
    }
    let Some(index) = found else { return };
    let args: Vec<Node<'a>> = node.args().collect();
    let arg = if args.iter().any(|a| a.name().is_some()) {
        let Some(param) = m.params.get(index) else { return };
        args.iter().find(|a| a.name().is_some_and(|n| n.text() == param.name)).copied()
    } else {
        args.get(index).copied()
    };
    let Some(expr) = arg.and_then(Node::expr) else { return };
    let expr = expr.unparen();
    if expr.is(Kind::InvocationExpression) && expr.expr().is_some_and(|e| e.text() == "nameof") {
        return;
    }
    if expr.is_any(&[Kind::Identifier, Kind::MemberAccessExpression]) {
        if ctx.model.local(expr).is_some() {
            return;
        }
        if ctx.model.member(expr).is_some_and(|m| m.is_property() || m.is_event()) {
            return;
        }
    }
    let Some(name) = ctx.model.constant(expr).and_then(Const::as_str) else { return };
    ctx.report("Unity.PreferAddressByIdToGraphicsParams", expr, format!("String based lookup of `{name}` is inefficient; cache the property ID"));
}

#[derive(Default)]
struct UnityAssets {
    scenes: Vec<String>,
    scene_shorts: Vec<String>,
    states: Vec<String>,
    build_paths: Vec<String>,
    build_disabled: Vec<String>,
}

thread_local! {
    static ASSET_CACHE: RefCell<HashMap<PathBuf, Rc<UnityAssets>>> = RefCell::new(HashMap::new());
}

fn unity_assets<'a>(ctx: &Ctx<'a, '_>) -> Rc<UnityAssets> {
    let dir = &ctx.project.info.dir;
    if let Some(found) = ASSET_CACHE.with(|cache| cache.borrow().get(dir).cloned()) {
        return found;
    }
    let mut assets = UnityAssets::default();
    let settings = dir.join("ProjectSettings").join("EditorBuildSettings.asset");
    if let Ok(text) = std::fs::read_to_string(settings) {
        parse_build_settings(&text, &mut assets);
    }
    let root = dir.join("Assets");
    if root.is_dir() {
        collect_assets(&root, &root, &mut assets, 0);
    }
    let assets = Rc::new(assets);
    ASSET_CACHE.with(|cache| cache.borrow_mut().insert(dir.clone(), assets.clone()));
    assets
}

fn parse_build_settings(text: &str, assets: &mut UnityAssets) {
    let mut inside = false;
    let mut enabled: Option<bool> = None;
    let mut path: Option<String> = None;
    let flush = |enabled: &mut Option<bool>, path: &mut Option<String>, assets: &mut UnityAssets| {
        if let (Some(en), Some(p)) = (enabled.take(), path.take()) {
            let p = asset_scene_path(p.trim().trim_matches('"'));
            assets.build_paths.push(p.clone());
            if !en {
                assets.build_disabled.push(p);
            }
        } else {
            *enabled = None;
            *path = None;
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "m_Scenes:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if let Some(rest) = trimmed.strip_prefix("- ") {
            flush(&mut enabled, &mut path, assets);
            if let Some((key, value)) = rest.split_once(':') {
                match key.trim() {
                    "enabled" => enabled = Some(value.trim() == "1"),
                    "path" => path = Some(value.trim().to_string()),
                    _ => {}
                }
            }
            continue;
        }
        if indent <= 2 {
            flush(&mut enabled, &mut path, assets);
            break;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            match key.trim() {
                "enabled" => enabled = Some(value.trim() == "1"),
                "path" => path = Some(value.trim().to_string()),
                _ => {}
            }
        }
    }
    flush(&mut enabled, &mut path, assets);
}

fn asset_scene_path(path: &str) -> String {
    let mut path = path.strip_prefix("Assets/").unwrap_or(path);
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".unity") || lower.ends_with(".scene") {
        path = &path[..path.len() - 6];
    }
    path.to_string()
}

fn normalize_scene_path(path: &str) -> String {
    if path.starts_with("Assets/") { asset_scene_path(path) } else { path.to_string() }
}

fn scene_short_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn collect_assets(dir: &Path, root: &Path, assets: &mut UnityAssets, depth: usize) {
    if depth > 64 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        if name.starts_with('.') || name.ends_with('~') {
            continue;
        }
        if path.is_dir() {
            collect_assets(&path, root, assets, depth + 1);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else { continue };
        if ext.eq_ignore_ascii_case("unity") || ext.eq_ignore_ascii_case("scene") {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let without = relative.with_extension("");
            let parts: Vec<String> = without.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
            let unity_path = parts.join("/");
            if let Some(short) = without.file_name().and_then(|n| n.to_str()) {
                assets.scene_shorts.push(short.to_string());
            }
            assets.scenes.push(unity_path);
        } else if ext.eq_ignore_ascii_case("controller") {
            if let Ok(text) = std::fs::read_to_string(&path) {
                extract_animator_states(&text, &mut assets.states);
            }
        }
    }
}

fn extract_animator_states(text: &str, states: &mut Vec<String>) {
    let mut animator_doc = false;
    for line in text.lines() {
        if line.starts_with("--- !u!") {
            animator_doc = line.contains("!u!1102") || line.contains("!u!1107");
            continue;
        }
        if !animator_doc {
            continue;
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("m_Name:") {
            let name = rest.trim().trim_matches(|c| c == '"' || c == '\'');
            if !name.is_empty() {
                states.push(name.to_string());
            }
            animator_doc = false;
        }
    }
}

fn scene_presented(assets: &UnityAssets, name: &str) -> (bool, bool) {
    let short_count = assets.build_paths.iter().filter(|p| scene_short_name(p) == name).count();
    if short_count > 1 {
        (true, true)
    } else if short_count == 1 {
        (true, false)
    } else {
        (assets.build_paths.iter().any(|p| p == name), false)
    }
}

fn scene_disabled(assets: &UnityAssets, name: &str) -> bool {
    assets.build_disabled.iter().any(|p| p == name || scene_short_name(p) == name)
}

fn scene_exists(assets: &UnityAssets, name: &str) -> bool {
    assets.scene_shorts.iter().any(|s| s == name) || assets.scenes.iter().any(|p| p == name)
}

fn named_or_first_arg<'a>(node: Node<'a>, name: &str) -> Option<Node<'a>> {
    let args: Vec<Node<'a>> = node.args().collect();
    let named = args.iter().find(|a| a.name().is_some_and(|n| n.text() == name));
    named.or_else(|| args.iter().find(|a| a.name().is_none())).and_then(|a| a.expr())
}

fn scene_and_animator<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !unity::is_unity(ctx.project) {
        return;
    }
    let Some(m) = ctx.model.call(node) else { return };
    let scene_manager = m.container.is_named("UnityEngine.SceneManagement", "SceneManager") && m.name.starts_with("LoadScene");
    let editor_scene_manager = m.container.is_named("UnityEditor.SceneManagement", "EditorSceneManager") && m.name == "OpenScene";
    let animator = m.container.is_named("UnityEngine", "Animator") && m.name.starts_with("Play");
    if !scene_manager && !editor_scene_manager && !animator {
        return;
    }
    if animator {
        let Some(arg) = named_or_first_arg(node, "stateName") else { return };
        let expr = arg.unparen();
        if !expr.kind().is_string_literal() {
            return;
        }
        let Some(name) = ctx.model.constant(expr).and_then(Const::as_str) else { return };
        let assets = unity_assets(ctx);
        if !assets.states.iter().any(|s| s == name) {
            ctx.report("Unity.UnknownAnimatorStateName", expr, format!("There is no animator state called `{name}` in the project"));
        }
        return;
    }
    let Some(arg) = named_or_first_arg(node, "sceneName") else { return };
    let expr = arg.unparen();
    if expr.kind().is_string_literal() {
        let Some(text) = ctx.model.constant(expr).and_then(Const::as_str) else { return };
        let scene = normalize_scene_path(text);
        let assets = unity_assets(ctx);
        if editor_scene_manager {
            if !scene_exists(&assets, &scene) {
                ctx.report("Unity.LoadSceneUnexistingScene", expr, format!("There is no scene `{scene}` in the project"));
            }
            return;
        }
        let (presented, ambiguous) = scene_presented(&assets, &scene);
        if presented {
            if scene_disabled(&assets, &scene) {
                ctx.report("Unity.LoadSceneDisabledSceneName", expr, format!("The scene `{scene}` is disabled in the build settings"));
            } else if ambiguous {
                ctx.report("Unity.LoadSceneAmbiguousSceneName", expr, format!("More than one scene in the build settings is called `{scene}`"));
            }
        } else if scene_exists(&assets, &scene) {
            ctx.report("Unity.LoadSceneUnknownSceneName", expr, format!("The scene `{scene}` exists but is not in the build settings"));
        } else {
            ctx.report("Unity.LoadSceneUnexistingScene", expr, format!("There is no scene `{scene}` in the project"));
        }
    } else if scene_manager && expr.is(Kind::IntegerLiteral) {
        let Some(value) = ctx.model.constant(expr).and_then(Const::as_int) else { return };
        let assets = unity_assets(ctx);
        if value >= assets.build_paths.len() as i128 {
            ctx.report("Unity.LoadSceneWrongIndex", expr, format!("The build settings have no scene at index {value}"));
        }
    }
}

/// The base class Unity expects below an attribute.
pub fn required_base(namespace: &str, name: &str) -> Option<&'static str> {
    match (namespace, name) {
        ("UnityEngine", "RequireComponent" | "ExecuteInEditMode" | "ExecuteAlways" | "AddComponentMenu" | "DisallowMultipleComponent") => Some("MonoBehaviour"),
        ("UnityEngine", "CreateAssetMenuAttribute") => Some("ScriptableObject"),
        _ => None,
    }
}
