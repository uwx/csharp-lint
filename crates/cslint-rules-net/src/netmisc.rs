//! .NET analyzer rules about disabled marshalling, hardware intrinsics, single tasks and API surface.
use cslint_lint::semantic::symbol::{Access, AttrValue, Const};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, replace};

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1046"], kinds: &[Kind::OperatorDeclaration], run: reference_equality },
    Check { ids: &["CA1200"], kinds: &[Kind::CompilationUnit], run: prefixed_references },
    Check { ids: &["CA1420"], kinds: &[Kind::MethodDeclaration], run: marshalled_import },
    Check { ids: &["CA1421", "CA1516", "CA1842", "CA1843"], kinds: &[Kind::InvocationExpression], run: calls },
    Check {
        ids: &["CA1515"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::DelegateDeclaration,
            Kind::RecordDeclaration,
        ],
        run: public_in_application,
    },
    Check { ids: &["CA2119"], kinds: &[Kind::MethodDeclaration], run: overridable_internal },
    Check { ids: &["CA2153"], kinds: &[Kind::CatchClause], run: corrupted_state },
];

fn reference_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.name == "op_Equality" && m.container.is_class() && m.container.is_externally_visible()) else {
        return;
    };
    let by_value = m.container.members().named("Equals").iter().any(|e| e.is_override());
    if !by_value && !m.container.is_record() {
        let at = node.child(Field::Operator).unwrap_or(node);
        ctx.report("CA1046", at, format!("Callers expect `==` on the class `{}` to compare references", m.container.name));
    }
}

/// `cref="T:System.String"`, which the compiler does not check.
fn prefixed_references<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.documentation {
        return;
    }
    let mut found = Vec::new();
    for c in ctx.file.comments_in(node.start()..ctx.file.text.len() as u32) {
        let range = c.start..c.end;
        let text = ctx.file.slice(range.clone());
        if !(text.starts_with("///") && !text.starts_with("////") || text.starts_with("/**")) {
            continue;
        }
        for (i, _) in text.match_indices("cref=\"") {
            let start = i + 6;
            let value = text[start..].split('"').next().unwrap_or("");
            if value.len() > 2 && value.as_bytes()[1] == b':' && value.as_bytes()[0].is_ascii_uppercase() {
                found.push(range.start + start as u32..range.start + (start + value.len()) as u32);
            }
        }
    }
    for at in found {
        ctx.report("CA1200", at, "Write the name without its prefix, so that the compiler checks it");
    }
}

fn marshalling_is_off<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    ctx.model
        .enclosing_type(node)
        .is_some_and(|t| t.assembly.attributes().iter().any(|a| a.ty.is_named("System.Runtime.CompilerServices", "DisableRuntimeMarshallingAttribute", 0)))
}

fn marshalled_import<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let Some(import) = m.attribute("DllImportAttribute").filter(|_| marshalling_is_off(ctx, node)) else { return };
    let set = |name: &str, value: bool| import.named_arg(name).is_some_and(|v| matches!(v, AttrValue::Const(Const::Bool(b)) if *b == value));
    if set("SetLastError", true) {
        ctx.report("CA1420", name, "`SetLastError` needs runtime marshalling, which is turned off");
    }
    if set("PreserveSig", false) {
        ctx.report("CA1420", name, "`PreserveSig = false` needs runtime marshalling, which is turned off");
    }
    for p in m.params {
        let Some(at) = p.decl.and_then(Node::name) else { continue };
        if p.by_ref() || p.ty.is_reference_type() {
            ctx.report("CA1420", at, format!("`{}` needs runtime marshalling, which is turned off", p.name));
        }
    }
    if let Some(t) = node.ty().filter(|_| m.ty.is_reference_type()) {
        ctx.report("CA1420", t, "This result needs runtime marshalling, which is turned off");
    }
}

fn is_vector<'a>(ty: Ty<'a>) -> bool {
    ty.def().is_some_and(|d| d.namespace == "System.Runtime.Intrinsics" && d.name.starts_with("Vector"))
}

/// The operand as text, in parentheses unless it binds tighter than any operator.
fn operand<'a>(node: Node<'a>) -> String {
    let simple = node.is_any(&[
        Kind::Identifier,
        Kind::MemberAccessExpression,
        Kind::ElementAccessExpression,
        Kind::ParenthesizedExpression,
        Kind::InvocationExpression,
    ]);
    if simple { node.text().to_string() } else { format!("({})", node.text()) }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.is_static()) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let reads = matches!(m.name, "SizeOf" | "OffsetOf" | "StructureToPtr" | "PtrToStructure");
    if reads && m.container.is_named("System.Runtime.InteropServices", "Marshal") && marshalling_is_off(ctx, node) {
        let message = format!("`{}` still marshals, although the assembly turns that off", m.name);
        let type_arg = if m.name == "SizeOf" {
            let from_typeof = args.first().and_then(|a| {
                let text = a.unparen().text();
                text.strip_prefix("typeof(")?.strip_suffix(')').map(str::to_string)
            });
            let from_generic = node
                .expr()
                .and_then(|e| e.name().or(Some(e)))
                .and_then(|c| c.find(Kind::TypeArgumentList))
                .map(|list| list.text().trim_start_matches('<').trim_end_matches('>').to_string());
            from_typeof.or(from_generic)
        } else {
            None
        };
        let edits = type_arg
            .map(|ty| {
                let helper = cslint_rules_base::edits::type_name(ctx, node, "System.Runtime.CompilerServices", "Unsafe");
                vec![replace(node, format!("{helper}.SizeOf<{ty}>()"))]
            })
            .unwrap_or_default();
        ctx.report_fix("CA1421", node, message, Safety::Suggestion, edits);
        return;
    }
    if matches!(m.name, "WhenAll" | "WaitAll") && m.container.is_named("System.Threading.Tasks", "Task") {
        let [only] = args[..] else { return };
        let is_task = ctx.model.ty(only).def().is_some_and(|d| d.is_named("System.Threading.Tasks", "Task"));
        // Later overloads take a span and are not checked.
        if !is_task || m.params.len() != 1 || m.params[0].ty.element().is_none() {
            return;
        }
        if m.name == "WaitAll" {
            let edits = vec![replace(node, format!("{}.Wait()", operand(only)))];
            ctx.report_fix("CA1843", node, "Wait for the task itself", Safety::Suggestion, edits);
            return;
        }
        // `WhenAll` returns an array of the results.
        let ignored =
            ctx.model.ty(node).args().is_empty() || node.parent().is_some_and(|p| p.is(Kind::AwaitExpression) && p.parent_kind() == Kind::ExpressionStatement);
        let edits = if ignored { vec![replace(node, only.text())] } else { vec![] };
        ctx.report_fix("CA1842", node, "Await the task itself", Safety::Suggestion, edits);
        return;
    }
    if m.container.namespace.starts_with("System.Runtime.Intrinsics.") {
        let float = m.ty.args().first().is_some_and(|t| t.is_floating());
        let op = match m.name {
            "Add" => "+",
            "Subtract" => "-",
            "Multiply" if float => "*",
            "Divide" if float => "/",
            "And" => "&",
            "Or" => "|",
            "Xor" => "^",
            _ => return,
        };
        let [a, b] = args[..] else { return };
        let same = is_vector(m.ty) && ctx.model.ty(a).same(m.ty) && ctx.model.ty(b).same(m.ty);
        if !same {
            return;
        }
        let text = format!("{} {op} {}", operand(a), operand(b));
        let alone = node.parent().is_some_and(|p| {
            p.is_any(&[Kind::Argument, Kind::ReturnStatement, Kind::ArrowExpressionClause, Kind::VariableDeclarator, Kind::ParenthesizedExpression])
        });
        let edits = vec![replace(node, if alone { text } else { format!("({text})") })];
        ctx.report_fix("CA1516", node, format!("`{op}` works on every processor"), Safety::Safe, edits);
    }
}

fn public_in_application<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if !ctx.project.info.is_executable || t.access != Access::Public || t.attribute("GeneratedCodeAttribute").is_some() {
        return;
    }
    let single = t.decls.get().is_some_and(|d| d.len() == 1);
    let edits = node.modifiers().find(|m| m.text() == "public").filter(|_| single).map(|m| Edit { range: m.start()..m.end(), text: "internal".into() });
    let message = format!("Nothing outside an application uses `{}`; make it internal", t.name);
    ctx.report_fix("CA1515", name, message, Safety::Suggestion, edits.into_iter().collect());
}

fn overridable_internal<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let open = m.is_overridable() && m.access.is_external() && m.container.is_externally_visible() && !m.container.is_sealed();
    if open && ctx.project.implemented(m).iter().any(|f| f.member.container.is_source() && !f.member.container.is_externally_visible()) {
        let message = format!("Other assemblies can override `{}` and so replace an internal contract", m.name);
        let derived = ctx.usage.ty(m.container).derived > 0
            || ctx.foreign.ty(m.container).derived > 0
            || ctx
                .project
                .types
                .get()
                .into_iter()
                .flatten()
                .flat_map(|t| t.members().named(m.name).iter().copied())
                .any(|x| x.is_override() && ctx.project.overridden(x).is_some_and(|f| f.member == m));
        let edits = if !derived && !node.has_modifier("override") && !node.has_modifier("abstract") {
            node.modifiers().filter(|m| m.text() == "virtual").map(|m| vec![cslint_rules_base::edits::without_word(m)]).next().unwrap_or_default()
        } else {
            vec![]
        };
        ctx.report_fix("CA2119", name, message, Safety::Safe, edits);
    }
}

fn corrupted_state<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.enclosing_member(node).filter(|m| m.attribute("HandleProcessCorruptedStateExceptionsAttribute").is_some()) else { return };
    let caught = node.find(Kind::CatchDeclaration).and_then(Node::ty).map(|t| ctx.model.ty(t));
    let general = caught.is_none_or(|t| t.is_named("System", "Exception", 0) || t.is_named("System", "SystemException", 0) || t.is_object());
    if general && !node.descendants().any(|n| n.is(Kind::ThrowStatement)) {
        ctx.report("CA2153", node, format!("`{}` goes on after errors that may have damaged memory", m.name));
    }
}
