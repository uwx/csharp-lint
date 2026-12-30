//! The SDK's `CA` rules about the shape of types and members, logging and ranges.
use cslint_lint::semantic::symbol::{Const, Constraints, MemberKind, MemberRef, Special, TypeRef};
use cslint_lint::semantic::ty::{Ty, TyKind};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, delete, insert, replace};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration, Kind::EnumDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CA1063"], kinds: &[Kind::DestructorDeclaration], run: finalizer },
    Check { ids: &["CA1001", "CA1019", "CA1036", "CA1063", "CA1712", "CA1716", "CA1720", "CA1724", "CA2217", "CA2231"], kinds: TYPES, run: types },
    Check { ids: &["CA1024", "CA1030", "CA1033", "CA1063", "CA1720", "CA1721", "CA2225", "CS8425"], kinds: &[Kind::MethodDeclaration], run: methods },
    Check { ids: &["CA1716", "CA1720"], kinds: &[Kind::Parameter], run: parameter_names },
    Check { ids: &["CA1716"], kinds: &[Kind::MethodDeclaration], run: keyword_member },
    Check { ids: &["CA2225"], kinds: &[Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration], run: operators },
    Check { ids: &["CA1065"], kinds: &[Kind::ThrowStatement, Kind::ThrowExpression], run: unexpected_throw },
    Check { ids: &["CA1727", "CA1848", "CA1873", "CA2017", "CA2023", "CA2253", "CA2254"], kinds: &[Kind::InvocationExpression], run: logging },
    Check { ids: &["CA1826", "CA1830", "CA2021", "CA2263"], kinds: &[Kind::InvocationExpression], run: calls },
    Check { ids: &["CA1831", "CA1832", "CA1833"], kinds: &[Kind::ElementAccessExpression], run: range_copy },
    Check { ids: &["CA2247"], kinds: &[Kind::ObjectCreationExpression], run: continuation_state },
    Check { ids: &["CA2251"], kinds: &[Kind::BinaryExpression], run: compare_to_zero },
];

/// Words that are keywords in other .NET languages.
const KEYWORDS: &[&str] = &[
    "alias",
    "as",
    "assembly",
    "base",
    "boolean",
    "byte",
    "call",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "date",
    "decimal",
    "declare",
    "default",
    "delegate",
    "dim",
    "do",
    "double",
    "each",
    "else",
    "end",
    "enum",
    "error",
    "event",
    "exit",
    "extern",
    "false",
    "finally",
    "for",
    "friend",
    "function",
    "get",
    "global",
    "goto",
    "handles",
    "if",
    "implements",
    "imports",
    "in",
    "inherits",
    "integer",
    "interface",
    "is",
    "let",
    "lib",
    "like",
    "lock",
    "long",
    "loop",
    "me",
    "mod",
    "module",
    "namespace",
    "narrowing",
    "new",
    "next",
    "not",
    "nothing",
    "object",
    "of",
    "on",
    "operator",
    "option",
    "optional",
    "or",
    "overloads",
    "overridable",
    "overrides",
    "partial",
    "preserve",
    "private",
    "property",
    "protected",
    "public",
    "readonly",
    "redim",
    "rem",
    "resume",
    "return",
    "sbyte",
    "select",
    "set",
    "shadows",
    "shared",
    "short",
    "single",
    "static",
    "step",
    "stop",
    "string",
    "structure",
    "sub",
    "then",
    "throw",
    "to",
    "true",
    "try",
    "uint",
    "ulong",
    "using",
    "variant",
    "when",
    "widening",
    "with",
];

/// Names that describe a type rather than the value.
const TYPE_NAMES: &[&str] = &[
    "bool", "byte", "char", "decimal", "double", "float", "int", "int16", "int32", "int64", "integer", "long", "object", "sbyte", "short", "single", "string",
    "uint", "uint16", "uint32", "uint64", "ulong", "unsigned", "ushort", "guid", "pointer", "ptr", "intptr",
];

fn types<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    if t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let me = t.self_ty();
    attribute_positional(ctx, t, name);
    let visible = t.is_externally_visible();
    let implements = |ns: &str, n: &str, arity: usize| ctx.project.implements(me, ns, n, arity).is_some();
    let declares = |n: &str| t.members().named(n).iter().any(|m| m.decl.is_some());
    let overrides_equals = t.members().named("Equals").iter().any(|m| m.is_override() && m.params.len() == 1);
    if t.is_struct() && overrides_equals && visible && !declares("op_Equality") {
        let edits = cslint_rules_base::edits::equality_operators(ctx, node, name);
        ctx.report_fix("CA2231", name, format!("`{}` overrides `Equals`; define `==` and `!=` too", t.name), Safety::Safe, edits);
    }
    let comparable = implements("System", "IComparable", 0) || implements("System", "IComparable", 1);
    let own = t.interfaces().iter().any(|i| i.def().is_some_and(|d| d.namespace == "System" && d.name == "IComparable"));
    if !t.is_interface()
        && !t.is_enum()
        && own
        && comparable
        && visible
        && !(overrides_equals && ["op_Equality", "op_Inequality", "op_LessThan", "op_GreaterThan"].iter().all(|o| declares(o)))
    {
        let comparable_method =
            t.members().named("CompareTo").iter().any(|m| !m.is_static() && m.params.len() == 1 && m.access == cslint_lint::semantic::symbol::Access::Public);
        let edits = if comparable_method {
            let own = format!("{}{}", name.text(), node.child(Field::TypeParameters).map_or("", Node::text));
            let optional = if ctx.model.nullable_at(node).annotations { "?" } else { "" };
            let mut members = Vec::new();
            if !overrides_equals {
                members.push(format!("public override bool Equals(object{optional} obj) => obj is {own} other && CompareTo(other) == 0;"));
            }
            if !declares("GetHashCode") {
                members.push("public override int GetHashCode() => 0;".to_string());
            }
            for (op, symbol, cmp) in [
                ("op_Equality", "==", "=="),
                ("op_Inequality", "!=", "!="),
                ("op_LessThan", "<", "<"),
                ("op_GreaterThan", ">", ">"),
                ("op_LessThanOrEqual", "<=", "<="),
                ("op_GreaterThanOrEqual", ">=", ">="),
            ] {
                if !declares(op) {
                    members.push(format!("public static bool operator {symbol}({own} left, {own} right) => left.CompareTo(right) {cmp} 0;"));
                }
            }
            cslint_rules_base::edits::new_members(ctx, node, &members)
        } else {
            vec![]
        };
        ctx.report_fix("CA1036", name, format!("`{}` is ordered; override `Equals` and the comparison operators", t.name), Safety::Suggestion, edits);
    }
    if t.is_enum() {
        let members: Vec<MemberRef<'a>> = t.members().all.iter().copied().filter(|m| m.kind == MemberKind::EnumMember).collect();
        if t.attribute("FlagsAttribute").is_some() {
            let values: Vec<i128> =
                members.iter().filter_map(|m| m.constant().and_then(cslint_lint::semantic::symbol::Const::as_int)).map(|v| v & i128::from(u64::MAX)).collect();
            let bits = values.iter().filter(|v| **v > 0 && (**v & (**v - 1)) == 0).fold(0i128, |a, v| a | *v);
            let valid = values.iter().all(|v| *v >= 0 && (*v & !bits) == 0);
            if !valid {
                let message = format!("`{}` is marked as flags but has a value that is not made of its single-bit members", t.name);
                let edits = node
                    .walk()
                    .filter(|a| a.is(Kind::Attribute) && cslint_rules_base::compiler_signatures::attribute_is(*a, "Flags"))
                    .map(|a| vec![cslint_rules_base::edits::without_attribute(a)])
                    .next()
                    .unwrap_or_default();
                ctx.report_fix("CA2217", name, message, Safety::Suggestion, edits);
            }
        }
        let prefixed = |m: &MemberRef<'a>| {
            m.name.get(..t.name.len()).is_some_and(|p| p.eq_ignore_ascii_case(t.name)) && m.name[t.name.len()..].starts_with(|c: char| !c.is_lowercase())
        };
        if !members.is_empty() && members.iter().filter(|m| prefixed(m)).count() * 4 >= members.len() * 3 {
            for at in members.iter().filter(|m| prefixed(m)).filter_map(|m| m.decl.and_then(Node::name)) {
                ctx.report("CA1712", at, format!("The member repeats the name of `{}`", t.name));
            }
        }
    }
    if visible && KEYWORDS.contains(&t.name.to_ascii_lowercase().as_str()) {
        ctx.report("CA1716", name, format!("`{}` is a keyword in other languages", t.name));
    }
    if visible && t.is_enum() {
        for at in t.members().all.iter().filter(|m| TYPE_NAMES.contains(&m.name.to_ascii_lowercase().as_str())).filter_map(|m| m.decl.and_then(Node::name)) {
            ctx.report("CA1720", at, format!("`{}` names a type, not the value", at.text()));
        }
    }
    if visible && t.container.is_none() && shares_namespace_name(ctx, t) {
        ctx.report("CA1724", name, format!("`{}` is also the name of a namespace", t.name));
    }
    if !t.is_class() || t.is_static() {
        return;
    }
    let disposable = implements("System", "IDisposable", 0) || implements("System", "IAsyncDisposable", 0);
    if !disposable {
        let owns = t.members().all.iter().any(|m| {
            m.is_field()
                && !m.is_static()
                && ctx.project.is_disposable(m.ty)
                && !m.ty.def().is_some_and(|d| matches!(d.name, "Task" | "ValueTask"))
                && creates(ctx, t, m)
        });
        if owns {
            let edits = disposable_fix(ctx, t, node, name);
            ctx.report_fix("CA1001", name, format!("`{}` owns disposable fields; implement `IDisposable`", t.name), Safety::Suggestion, edits);
        }
        return;
    }
    let direct = brings_disposable(ctx, t);
    let pattern = t.members().named("Dispose").iter().any(|m| m.params.len() == 1 && m.params[0].ty.is_bool() && m.is_overridable());
    if direct && !t.is_sealed() && visible && !pattern {
        ctx.report("CA1063", name, format!("Give `{}` a `protected virtual void Dispose(bool)` for derived classes", t.name));
    }
}

/// The type declares an interface that is or extends `IDisposable`.
fn brings_disposable<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    t.interfaces().iter().any(|i| i.is_named("System", "IDisposable", 0) || ctx.project.implements(*i, "System", "IDisposable", 0).is_some())
}

/// Whether this type assigns the field an object of its own.
/// Implements `IDisposable` by disposing the fields this type created.
fn disposable_fix<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>, node: Node<'a>, name: Node<'a>) -> Vec<cslint_lint::Edit> {
    if t.base().is_some_and(|b| !b.is_object()) || t.members().named("Dispose").iter().any(|m| m.params.is_empty()) {
        return vec![];
    }
    let fields: Vec<MemberRef<'a>> = t
        .members()
        .all
        .iter()
        .copied()
        .filter(|m| {
            m.is_field()
                && !m.is_static()
                && ctx.project.is_disposable(m.ty)
                && !m.ty.def().is_some_and(|d| matches!(d.name, "Task" | "ValueTask"))
                && creates(ctx, t, m)
        })
        .collect();
    if fields.is_empty() {
        return vec![];
    }
    let interface = "System.IDisposable";
    let mut edits = match node.find(Kind::BaseList) {
        Some(list) => list.named().last().map(|last| vec![insert(last.end(), format!(", {interface}"))]),
        None => node
            .child(Field::Parameters)
            .or_else(|| node.child(Field::TypeParameters))
            .or(Some(name))
            .map(|at| vec![insert(at.end(), format!(" : {interface}"))]),
    }
    .unwrap_or_default();
    if edits.is_empty() {
        return vec![];
    }
    let body: String = fields.iter().map(|f| format!("((System.IDisposable?){})?.Dispose(); ", f.name)).collect();
    let method = format!("public void Dispose() {{ {body}}}");
    let added = cslint_rules_base::edits::new_members(ctx, node, &[method]);
    if added.is_empty() {
        return vec![];
    }
    edits.extend(added);
    edits
}

fn creates<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>, field: MemberRef<'a>) -> bool {
    let made = |v: Node<'a>| v.is_any(&[Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression]);
    field.decl.and_then(|d| d.child(Field::Value)).is_some_and(made)
        || t.decls.get().into_iter().flatten().any(|d| {
            d.walk().any(|n| n.is(Kind::AssignmentExpression) && n.right().is_some_and(made) && n.left().and_then(|l| ctx.model.member(l)) == Some(field))
        })
}

fn shares_namespace_name<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    let suffix = format!(".{}", t.name);
    let own = ctx.project.namespaces.get().is_some_and(|n| n.keys().any(|k| k.rsplit('.').next() == Some(t.name)));
    own || ["System", "Microsoft"].iter().any(|root| ctx.project.is_namespace(&format!("{root}.{}", t.name)))
        || ["System", "System.Threading", "System.Security", "System.Collections", "System.Net", "System.Runtime", "Microsoft.Extensions"]
            .iter()
            .any(|outer| ctx.project.is_namespace(&format!("{outer}{suffix}")))
}

/// A read-only property for an attribute constructor argument, set in the constructor.
fn attribute_property<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>, ctor: MemberRef<'a>, param: &cslint_lint::semantic::symbol::Param<'a>) -> Vec<cslint_lint::Edit> {
    let (Some(ty_node), Some(owner)) = (param.decl.and_then(Node::ty), t.decls.get().and_then(|d| d.first()).copied()) else {
        return vec![];
    };
    if !std::ptr::eq(owner.file(), ctx.file) || !std::ptr::eq(ty_node.file(), ctx.file) {
        return vec![];
    }
    let mut chars = param.name.chars();
    let Some(first) = chars.next().filter(|c| c.is_ascii_alphabetic()) else { return vec![] };
    let prop = format!("{}{}", first.to_ascii_uppercase(), chars.as_str());
    if t.members().named(&prop).iter().any(|m| m.decl.is_some()) {
        return vec![];
    }
    let property = format!("public {} {prop} {{ get; }}", ty_node.text());
    let mut edits = cslint_rules_base::edits::new_members(ctx, owner, &[property]);
    let Some(ctor_decl) = ctor.decl else { return vec![] };
    let Some(body) = ctor_decl.body().filter(|b| b.is(Kind::Block)) else { return vec![] };
    let open = body.first_leaf();
    if open.text() != "{" {
        return vec![];
    }
    let stmt = format!("{prop} = {};", param.name);
    let nl = ctx.file.newline();
    if let Some(first) = body.named().next() {
        let line = ctx.file.line_range(first.line());
        if first.line() > open.line() && ctx.file.slice(open.end()..line.start).trim().is_empty() {
            let indent = ctx.file.indent_at(first.start());
            edits.push(insert(line.start, format!("{indent}{stmt}{nl}")));
        } else if ctx.file.slice(open.end()..first.start()).trim().is_empty() {
            edits.push(insert(open.end(), format!(" {stmt}")));
        } else {
            return vec![];
        }
    } else {
        let close = body.last_leaf();
        if close.line() == open.line() {
            edits.push(insert(open.end(), format!(" {stmt} ")));
        } else {
            let line = ctx.file.line_range(close.line());
            if !ctx.file.slice(open.end()..line.start).trim().is_empty() {
                return vec![];
            }
            let indent = ctx.file.indent_at(close.start());
            let step = if indent.starts_with('\t') { "\t" } else { "    " };
            edits.push(insert(line.start, format!("{indent}{step}{stmt}{nl}")));
        }
    }
    edits
}

fn attribute_positional<'a>(ctx: &mut Ctx<'a, '_>, t: TypeRef<'a>, name: Node<'a>) {
    let attribute = ctx.project.base_chain(t.self_ty()).skip(1).filter_map(Ty::def).any(|b| b.special == Special::Attribute);
    if !attribute {
        return;
    }
    for c in t.members().named(".ctor").iter().filter(|c| c.access == cslint_lint::semantic::symbol::Access::Public) {
        for p in c.params {
            if p.name.is_empty() {
                continue;
            }
            let property = ctx.project.base_chain(t.self_ty()).filter_map(Ty::def).flat_map(|d| d.members().all.iter().copied()).find(|m| {
                m.is_property()
                    && !m.is_static()
                    && m.name.eq_ignore_ascii_case(p.name)
                    && m.ty.same(p.ty)
                    && m.access == cslint_lint::semantic::symbol::Access::Public
                    && m.getter.as_ref().is_some_and(|g| g.access == cslint_lint::semantic::symbol::Access::Public)
            });
            match property {
                Some(property) if property.setter.as_ref().is_some_and(|s| s.access == cslint_lint::semantic::symbol::Access::Public) => {
                    let at = property.setter.as_ref().and_then(|s| s.decl).unwrap_or(name);
                    ctx.report("CA1019", at, format!("Reduce the accessibility of the setter for `{}`", property.name));
                }
                Some(_) => {}
                None => {
                    let at = p.decl.and_then(Node::name).filter(|n| std::ptr::eq(n.file(), ctx.file)).unwrap_or(name);
                    let edits = attribute_property(ctx, t, c, p);
                    ctx.report_fix("CA1019", at, format!("Add a public read-only property for constructor argument `{}`", p.name), Safety::Safe, edits);
                }
            }
        }
    }
}

fn explicit_contract<'a>(ctx: &Ctx<'a, '_>, m: MemberRef<'a>, node: Node<'a>) -> bool {
    if m.explicit_interface.is_none_or(|i| i.def().is_none_or(|d| d.is_source()))
        || !m.container.is_class()
        || m.container.is_sealed()
        || m.container.is_static()
    {
        return false;
    }
    // Explicit `IDisposable.Dispose` is the normal way to keep it out of the public surface.
    if m.name == "Dispose" && m.params.is_empty() {
        return false;
    }
    // A public/protected counterpart lets derived types call it.
    let counterpart = ctx.model.enclosing_type(node).is_some_and(|t| {
        t.members().named(m.name).iter().any(|o| o != &m && !o.explicit_interface.is_some() && o.access != cslint_lint::semantic::symbol::Access::Private)
    });
    !counterpart
}

fn finalizer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.enclosing_type(node), node.name()) else { return };
    if !t.is_externally_visible() || t.is_sealed() || !brings_disposable(ctx, t) {
        return;
    }
    let forwards =
        node.descendants().any(|n| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(|c| c.name == "Dispose" && c.params.len() == 1));
    if !forwards {
        ctx.report("CA1063", name, "The finalizer should call `Dispose(false)`");
    }
}

fn methods<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if explicit_contract(ctx, m, node) {
        let specifier = node.find(Kind::ExplicitInterfaceSpecifier);
        let access: Vec<Node<'a>> = node.modifiers().filter(|x| matches!(x.text(), "public" | "private" | "protected" | "internal")).collect();
        let edits = match (specifier, node.ty()) {
            (Some(spec), Some(ty)) => {
                let mut edits = vec![delete(spec.start()..name.start())];
                if let Some(first) = access.first() {
                    edits.push(replace(*first, "public"));
                    edits.extend(access[1..].iter().map(|m| cslint_rules_base::edits::without_word(*m)));
                } else {
                    edits.push(insert(ty.start(), "public "));
                }
                edits
            }
            _ => vec![],
        };
        let message = format!("`{}` implements an interface member explicitly; derived types cannot call it", m.name);
        ctx.report_fix("CA1033", name, message, Safety::Suggestion, edits);
    }
    async_iterator(ctx, node, m);
    let visible = m.is_externally_visible();
    if m.name == "Dispose" && m.params.is_empty() && !m.is_static() && m.container.is_externally_visible() && !m.container.is_sealed() {
        let direct = m.container.is_class() && brings_disposable(ctx, m.container);
        let forwards = node.walk().any(|n| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some_and(|c| c.name == "Dispose" && c.params.len() == 1));
        if direct && (visible || m.explicit_interface.is_some()) && !(forwards && !m.is_overridable()) {
            ctx.report("CA1063", name, "`Dispose()` should call `Dispose(true)` and `GC.SuppressFinalize(this)`");
        }
    }
    if !visible || ctx.project.is_contract(m) {
        return;
    }
    let word = |prefix: &str| m.name.strip_prefix(prefix).is_some_and(|rest| rest.is_empty() || rest.starts_with(|c: char| !c.is_lowercase()));
    // Calls may be slow or have side effects, which a property should not hide.
    let calls = node.walk().any(|n| n.is(Kind::InvocationExpression) && ctx.model.call(n).is_some());
    let array = m.ty.element().is_some();
    let overloaded = m.container.members().named(m.name).len() > 1;
    let enumerator = m.ty.def().is_some_and(|d| d.name.ends_with("Enumerator"));
    let paired = m.name.strip_prefix("Get").is_some_and(|stem| !m.container.members().named(&format!("Set{stem}")).is_empty());
    if !overloaded
        && !calls
        && !m.is_overridable()
        && !paired
        && !enumerator
        && word("Get")
        && m.name.len() > 3
        && m.params.is_empty()
        && m.type_params.is_empty()
        && !m.ty.is_void()
        && !array
        && !m.flags.has(cslint_lint::semantic::symbol::Flags::ASYNC)
    {
        let task = m.ty.def().is_some_and(|d| d.namespace == "System.Threading.Tasks");
        if !task && m.name != "GetEnumerator" && m.name != "GetHashCode" && m.name != "GetAwaiter" && m.name != "GetPinnableReference" {
            ctx.report("CA1024", name, format!("`{}` reads like a property", m.name));
        }
    }
    if ["AddOn", "RemoveOn", "Fire", "Raise"].iter().any(|p| word(p)) {
        ctx.report("CA1030", name, format!("`{}` sounds like it should be an event", m.name));
    }
    // A `Name` property next to `GetName()`.
    if let Some(stem) = m.name.strip_prefix("Get").filter(|s| !s.is_empty()) {
        for p in m.container.members().named(stem).iter().filter(|p| p.is_property() && p.is_externally_visible()) {
            if let Some(at) = p.decl.and_then(Node::name) {
                ctx.report("CA1721", at, format!("`{stem}` and `{}` are easy to confuse", m.name));
            }
        }
    }
}

fn parameter_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(name) = node.name() else { return };
    let owner = node.parent().and_then(Node::parent);
    let Some(m) = owner.and_then(|o| ctx.model.member_at(o)).filter(|m| m.is_externally_visible() && !ctx.project.is_contract(m)) else { return };
    let plain = name.text().trim_start_matches('@');
    if TYPE_NAMES.contains(&plain.to_ascii_lowercase().as_str()) {
        ctx.report("CA1720", name, format!("`{plain}` names a type, not the value"));
    } else if (m.is_overridable() || m.container.is_interface()) && KEYWORDS.contains(&plain) {
        ctx.report("CA1716", name, format!("`{plain}` is a keyword in other languages"));
    }
}

fn keyword_member<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    let overridable = m.is_overridable() || m.container.is_interface();
    if overridable && !m.is_override() && m.is_externally_visible() && KEYWORDS.contains(&m.name.to_ascii_lowercase().as_str()) {
        ctx.report("CA1716", name, format!("`{}` is a keyword in other languages", m.name));
    }
}

/// A method after the operator that does the same.
fn alternate<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: &str) -> Vec<cslint_lint::Edit> {
    let params: Vec<Node<'a>> = node.params().collect();
    let names: Vec<&str> = params.iter().filter_map(|p| p.name()).map(Node::text).collect();
    let owner = node.parent().and_then(|p| if p.kind().is_type_declaration() { Some(p) } else { p.parent() });
    let (Some(ty), Some(owner), Some(list)) = (node.ty(), owner.filter(|o| !o.is(Kind::InterfaceDeclaration)), node.child(Field::Parameters)) else {
        return vec![];
    };
    let sound = name.bytes().all(|b| b.is_ascii_alphanumeric()) && names.len() == params.len() && !node.has_modifier("unsafe");
    if !sound || node.has(Kind::KwChecked) || owner.name().is_none_or(|n| n.text() == name) {
        return vec![];
    }
    let conversion = node.is(Kind::ConversionOperatorDeclaration);
    let operator = node.child(Field::Operator).map_or("", Node::text);
    // These need a variable of their own to change.
    let (head, value) = match names[..] {
        [_] if conversion && name.starts_with("To") => (format!("public {} {name}()", ty.text()), format!("({})this", ty.text())),
        [one] if conversion => (format!("public static {} {name}{}", ty.text(), list.text()), format!("({}){one}", ty.text())),
        [one] if matches!(operator, "+" | "-" | "!" | "~") => (format!("public static {} {name}{}", ty.text(), list.text()), format!("{operator}{one}")),
        [left, right] if matches!(operator, "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>") => {
            (format!("public static {} {name}{}", ty.text(), list.text()), format!("{left} {operator} {right}"))
        }
        _ => return vec![],
    };
    let nl = ctx.file.newline();
    vec![insert(node.end(), format!("{nl}{nl}{}{head} => {value};", ctx.file.indent_at(node.start())))]
}

fn operators<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_externally_visible()) else { return };
    let target;
    let alternates: &[&str] = match m.name {
        "op_Addition" => &["Add"],
        "op_Subtraction" => &["Subtract"],
        "op_Multiply" => &["Multiply"],
        "op_Division" => &["Divide"],
        "op_Modulus" => &["Mod", "Remainder"],
        "op_UnaryNegation" => &["Negate"],
        "op_UnaryPlus" => &["Plus"],
        "op_Increment" => &["Increment"],
        "op_Decrement" => &["Decrement"],
        "op_LogicalNot" => &["LogicalNot"],
        "op_BitwiseAnd" => &["BitwiseAnd"],
        "op_BitwiseOr" => &["BitwiseOr"],
        "op_ExclusiveOr" => &["Xor"],
        "op_OnesComplement" => &["OnesComplement"],
        "op_LeftShift" => &["LeftShift"],
        "op_RightShift" => &["RightShift"],
        "op_LessThan" | "op_GreaterThan" | "op_LessThanOrEqual" | "op_GreaterThanOrEqual" => &["CompareTo", "Compare"],
        "op_Equality" | "op_Inequality" => &["Equals"],
        "op_Implicit" | "op_Explicit" => {
            let other = if m.ty.def() == Some(m.container) { m.params.first().map(|p| p.ty) } else { Some(m.ty) };
            let Some(other) = other else { return };
            let short = other.def().map_or_else(|| other.display(), |d| d.name.to_string());
            let verb = if m.ty.def() == Some(m.container) { "From" } else { "To" };
            target = [format!("{verb}{short}")];
            if m.container.members().named(&target[0]).is_empty() {
                let at = node.ty().unwrap_or(node);
                let edits = alternate(ctx, node, &target[0]);
                ctx.report_fix("CA2225", at, format!("Offer `{}` for languages without this conversion", target[0]), Safety::Safe, edits);
            }
            return;
        }
        _ => return,
    };
    if alternates.iter().all(|a| m.container.members().named(a).is_empty()) {
        let at = node.child(Field::Operator).or_else(|| node.find(Kind::KwOperator)).unwrap_or(node);
        let edits = alternate(ctx, node, alternates[0]);
        ctx.report_fix("CA2225", at, format!("Offer `{}` for languages without this operator", alternates[0]), Safety::Safe, edits);
    }
}

fn unexpected_throw<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(thrown) = node.expr() else { return };
    let Some(exception) = ctx.model.ty(thrown).def() else { return };
    let function = node.ancestors().find(|a| a.kind().is_member_declaration() || a.kind().is_function_boundary() || a.is(Kind::AccessorDeclaration));
    let Some(function) = function else { return };
    let owner = match function.kind() {
        Kind::AccessorDeclaration => function.parent().and_then(Node::parent).filter(|_| function.name().is_some_and(|n| n.text() == "get")),
        _ => Some(function),
    };
    let Some(m) = owner.and_then(|o| ctx.model.member_at(o)) else { return };
    let allowed: &[&str] = match m.kind {
        MemberKind::Property => &["InvalidOperationException", "NotSupportedException"],
        MemberKind::Indexer => &["InvalidOperationException", "NotSupportedException", "ArgumentException", "KeyNotFoundException"],
        MemberKind::Destructor | MemberKind::StaticConstructor | MemberKind::Conversion => &["NotSupportedException"],
        MemberKind::Method if m.is_override() && matches!(m.name, "Equals" | "GetHashCode" | "ToString") => &["NotSupportedException"],
        MemberKind::Method if m.name == "Dispose" && m.params.is_empty() => &["NotSupportedException"],
        MemberKind::Operator if matches!(m.name, "op_Equality" | "op_Inequality") => &["NotSupportedException"],
        // An expression-bodied property.
        _ => return,
    };
    let fine = |name: &str| allowed.contains(&name);
    let derived = ctx.project.base_chain(exception.self_ty()).filter_map(Ty::def).any(|d| fine(d.name));
    if !derived {
        ctx.report("CA1065", node, format!("Callers do not expect `{}` from `{}`", exception.name, m.name.trim_start_matches('.')));
    }
}

/// The names inside `{...}` of a logging template.
fn holes(template: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        rest = &rest[start + 1..];
        if let Some(stripped) = rest.strip_prefix('{') {
            rest = stripped;
            continue;
        }
        let Some(end) = rest.find('}') else { break };
        out.push(rest[..end].split([',', ':']).next().unwrap_or(""));
        rest = &rest[end + 1..];
    }
    out
}

/// Whether every hole of a message template is closed. `{{` and `}}` are plain braces.
fn is_balanced(template: &str) -> bool {
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.next_if_eq(&'{').is_some() => {}
            '{' => loop {
                match chars.next() {
                    Some('}') => break,
                    Some('{') | None => return false,
                    _ => {}
                }
            },
            '}' if chars.next_if_eq(&'}').is_none() => return false,
            _ => {}
        }
    }
    true
}

fn logging<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let extension = m.container.is_named("Microsoft.Extensions.Logging", "LoggerExtensions");
    let scope = extension && m.name == "BeginScope" || m.container.is_named("Microsoft.Extensions.Logging", "LoggerMessage");
    if !(scope || extension && m.name.starts_with("Log")) {
        return;
    }
    if extension {
        ctx.report("CA1848", node, "A `[LoggerMessage]` delegate logs without boxing or parsing");
    }
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let Some(at) = m.params.iter().position(|p| matches!(p.name, "message" | "messageFormat" | "formatString")) else { return };
    // The receiver of an extension call is not among the arguments.
    let offset = m.params.len() - m.params.iter().skip_while(|p| p.name == "logger").count();
    let Some(template) = at.checked_sub(offset).and_then(|i| args.get(i)).copied() else { return };
    let index = at - offset;
    let values = &args[(index + 1).min(args.len())..];
    let quiet = matches!(m.name, "LogTrace" | "LogDebug" | "LogInformation");
    let interpolated = template.is(Kind::InterpolatedStringExpression);
    if quiet && (interpolated || !values.is_empty()) {
        // Without an interpolation the array for the values is what costs.
        ctx.report("CA1873", if interpolated { template } else { node }, "The arguments are evaluated even when this level is off");
    }
    let Some(text) = ctx.model.constant(template).and_then(Const::as_str) else {
        ctx.report("CA2254", template, "Keep the message template constant and pass values as arguments");
        return;
    };
    if !is_balanced(text) {
        ctx.report("CA2023", template, "The braces of this message template do not match");
        return;
    }
    let names = holes(text);
    if names.iter().any(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        ctx.report("CA2253", template, "Name the placeholders instead of numbering them");
        return;
    }
    if names.iter().any(|n| n.starts_with(|c: char| c.is_lowercase())) {
        ctx.report("CA1727", template, "Start placeholder names with a capital");
    }
    let spread = values.len() == 1 && ctx.model.ty(values[0]).element().is_some();
    if m.name != "Define" && names.len() != values.len() && !spread && !scope {
        ctx.report("CA2017", template, "The number of placeholders and values differs");
    }
}

fn calls<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    let callee = node.expr().filter(|e| e.is(Kind::MemberAccessExpression));
    let receiver = callee.and_then(Node::expr);
    if m.is("System.Linq", "Enumerable", m.name) && matches!(m.name, "Last" | "First" | "LastOrDefault" | "FirstOrDefault") && args.is_empty() {
        let indexed = receiver.is_some_and(|r| {
            let t = ctx.model.ty(r);
            t.is_interface() && t.def().is_some_and(|d| matches!(d.name, "IReadOnlyList" | "IList"))
        });
        if indexed && !m.name.ends_with("OrDefault") {
            let list = receiver.filter(|r| cslint_rules_base::edits::steady(*r)).map(cslint_rules_base::edits::receiver);
            let edits = list.map(|r| replace(node, if m.name == "First" { format!("{r}[0]") } else { format!("{r}[{r}.Count - 1]") })).into_iter().collect();
            ctx.report_fix("CA1826", node, "Index the list instead of enumerating it", Safety::Suggestion, edits);
        }
    }
    if m.is("System.Text", "StringBuilder", "Append") && m.params.len() == 1 && m.params[0].ty.is_string() {
        let inner = args.first().copied().filter(|a| ctx.model.call(*a).is_some_and(|c| c.name == "ToString" && c.params.is_empty()));
        let value = inner.and_then(|c| c.expr()).and_then(Node::expr);
        let supported = value.is_some_and(|v| {
            let t = ctx.model.ty(v);
            t.is_numeric() || t.is_bool() || t.is(Special::Char)
        });
        if let (Some(call), Some(v), true) = (inner, value, supported) {
            ctx.report_fix("CA1830", call, "`Append` formats the value itself", Safety::Safe, vec![replace(call, v.text())]);
        }
    }
    // `Cast<T>` and `OfType<T>` cannot turn one unrelated value type or sealed class into another.
    if m.is("System.Linq", "Enumerable", m.name) && matches!(m.name, "Cast" | "OfType") {
        let source = receiver.map(|r| ctx.model.ty(r)).and_then(|t| {
            t.element().or_else(|| ctx.project.implements(t, "System.Collections.Generic", "IEnumerable", 1).and_then(|i| i.args().first().copied()))
        });
        let wanted = node.expr().and_then(Node::name).and_then(|n| n.find(Kind::TypeArgumentList)).and_then(|l| l.named().next()).map(|t| ctx.model.ty(t));
        if let (Some(from), Some(to)) = (source, wanted) {
            let closed = |t: Ty<'a>| t.is_value_type() || t.def().is_some_and(|d| d.is_sealed());
            if closed(from) && closed(to) && !from.same(to) && from.nullable_underlying().is_none() && to.nullable_underlying().is_none() {
                ctx.report("CA2021", node, "No element of this type can ever convert");
            }
        }
    }
    if !args.is_empty()
        && args[0].is(Kind::TypeofExpression)
        && m.params.first().is_some_and(|p| p.ty.is_named("System", "Type", 0))
        && m.type_params.is_empty()
    {
        let generic = ctx
            .project
            .lookup(m.container.self_ty(), m.name)
            .iter()
            .map(|f| f.member)
            .find(|g| g.type_params.len() == 1 && g.params.len() == m.params.len() - 1);
        if let Some(generic) = generic {
            let ty = args[0].ty().or_else(|| args[0].first_named());
            let name = node.expr().map(|e| e.name().unwrap_or(e));
            let end = node.args().nth(1).map_or(node.last_leaf().start(), Node::start);
            let first = node.args().next().map_or(end, Node::start);
            let ty = ty.filter(|t| generic_result_fits(ctx, node, m, generic, *t));
            let edits = ty.zip(name).map_or(vec![], |(t, n)| vec![insert(n.end(), format!("<{}>", t.text())), delete(first..end)]);
            ctx.report_fix("CA2263", node, "Use the generic overload", Safety::Suggestion, edits);
        }
    }
}

/// Whether `F<T>()` compiles in place of `F(typeof(T))`: `T` meets the constraints and the result is as useful.
fn generic_result_fits<'a>(ctx: &Ctx<'a, '_>, call: Node<'a>, plain: MemberRef<'a>, generic: MemberRef<'a>, arg: Node<'a>) -> bool {
    let ty = ctx.model.ty(arg);
    // `typeof(List<>)` has no generic counterpart.
    if !ty.is_known() || ty.has_error() || arg.walk().any(|n| n.is(Kind::TypeArgumentList) && n.named().next().is_none()) {
        return false;
    }
    let param = generic.type_params[0];
    let c = param.constraints();
    let own = |f: fn(&Constraints) -> bool| matches!(ty.kind, TyKind::Param(p) if f(p.constraints()));
    let met = (!(c.value || c.unmanaged) || ty.is_value_type() && ty.nullable_underlying().is_none())
        && (!c.unmanaged || !ty.is_type_param() || own(|c| c.unmanaged))
        && (!c.class || ty.is_reference_type())
        && (!c.new || !ty.is_type_param() || ty.is_value_type() || own(|c| c.new))
        && c.types.iter().all(|t| ctx.project.implicit(ty, None, *t).is_some());
    let result = generic.ty.substitute(ctx.project.world, &|p| (p == param).then_some(ty));
    if !met || !result.same(plain.ty) && ctx.project.implicit(result, None, plain.ty).is_none() {
        return false;
    }
    // The remaining arguments must still convert to the substituted parameters.
    let plain_args: Vec<Node<'a>> = call.args().collect();
    if plain_args.iter().any(|a| a.name().is_some()) || plain.is_extension() {
        return false;
    }
    for (i, p) in generic.params.iter().enumerate() {
        let Some(arg) = plain_args.get(i + 1).copied().and_then(Node::expr) else {
            if p.is_optional() || i + 1 == generic.params.len() && p.is_params() {
                continue;
            }
            return false;
        };
        let expected = p.ty.substitute(ctx.project.world, &|q| (q == param).then_some(ty));
        let given = ctx.model.ty(arg);
        if given.is_known() && !given.has_error() && ctx.project.implicit(given, ctx.model.constant(arg), expected).is_none() {
            return false;
        }
    }
    // Casts from `object` always compile, those from a type parameter do not.
    let whole = call.outer_paren();
    let cast = match whole.parent() {
        Some(p) if p.is(Kind::CastExpression) => p.ty().map(|t| (t, result)),
        Some(p) if p.is(Kind::ForeachStatement) && p.expr() == Some(whole) => p.ty().filter(|t| !t.is(Kind::ImplicitType)).zip(result.element()),
        _ => None,
    };
    cast.is_none_or(|(to, from)| !from.is_type_param() || from.same(ctx.model.ty(to)))
}

/// `a[1..]` copies the array or string although only a view is needed.
fn range_copy<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ranged = node.args().filter_map(Node::expr).next().is_some_and(|a| a.is(Kind::RangeExpression));
    let Some(receiver) = node.expr().filter(|_| ranged) else { return };
    let (from, to) = (ctx.model.ty(receiver), ctx.model.converted(node));
    let read_only = to.is_named("System", "ReadOnlySpan", 1) || to.is_named("System", "ReadOnlyMemory", 1);
    let writable = to.is_named("System", "Span", 1) || to.is_named("System", "Memory", 1);
    let memory = to.is_named("System", "ReadOnlyMemory", 1) || to.is_named("System", "Memory", 1);
    let known = cslint_rules_base::edits::type_name(ctx, node, "System", "MemoryExtensions") == "MemoryExtensions" && cslint_rules_base::edits::one_target(ctx);
    let slice = || if known { vec![insert(receiver.end(), if memory { ".AsMemory()" } else { ".AsSpan()" })] } else { vec![] };
    if from.is_string() && read_only {
        ctx.report_fix("CA1831", node, "Slice with `AsSpan` instead of copying the string", Safety::Safe, slice());
    } else if from.element().is_some() && read_only {
        ctx.report_fix("CA1832", node, "Slice with `AsSpan` or `AsMemory` instead of copying the array", Safety::Suggestion, slice());
    } else if from.element().is_some() && writable {
        ctx.report_fix("CA1833", node, "`AsSpan` shares the elements, a range copies them", Safety::Suggestion, slice());
    }
}

fn continuation_state<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let ty = ctx.model.ty(node);
    let source = ty.def().is_some_and(|d| d.namespace == "System.Threading.Tasks" && d.name == "TaskCompletionSource");
    let wrong = node.args().filter_map(Node::expr).find(|a| ctx.model.ty(*a).is_named("System.Threading.Tasks", "TaskContinuationOptions", 0));
    if source && wrong.is_some() {
        let edits = wrong
            .filter(|a| a.text().contains("TaskContinuationOptions"))
            .map(|a| vec![replace(a, a.text().replacen("TaskContinuationOptions", "TaskCreationOptions", 1))])
            .unwrap_or_default();
        ctx.report_fix("CA2247", node, "This is stored as state; pass `TaskCreationOptions`", Safety::Suggestion, edits);
    }
}

fn compare_to_zero<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(l), Some(r), "==" | "!=") = (node.left(), node.right(), node.op()) else { return };
    let compare = ctx.model.call(l).filter(|c| c.container.special == Special::String && matches!(c.name, "Compare" | "CompareOrdinal"));
    if compare.is_some() && ctx.model.constant(r).and_then(Const::as_int) == Some(0) && !ctx.in_expression_tree(node) {
        let args: Vec<Node<'a>> = l.unparen().args().filter_map(Node::expr).collect();
        let comparison = cslint_rules_base::edits::type_name(ctx, node, "System", "StringComparison");
        let given = args.get(2).map(|a| (a, ctx.model.ty(*a)));
        let mode = match (compare.map(|c| c.name), args.len(), given) {
            (Some("CompareOrdinal"), 2, _) => Some(format!("{comparison}.Ordinal")),
            (Some("Compare"), 2, _) => Some(format!("{comparison}.CurrentCulture")),
            (Some("Compare"), 3, Some((a, t))) if t.def().is_some_and(|d| d.name == "StringComparison") => Some(a.text().to_string()),
            _ => None,
        };
        let not = if node.op() == "!=" { "!" } else { "" };
        let edits = mode.map(|m| replace(node, format!("{not}string.Equals({}, {}, {m})", args[0].text(), args[1].text()))).into_iter().collect();
        ctx.report_fix("CA2251", node, "`string.Equals` answers this without ordering", Safety::Safe, edits);
    }
}

/// `[EnumeratorCancellation]` connects the token given to `WithCancellation`.
fn async_iterator<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) {
    if !node.has_modifier("async") || !m.ty.is_named("System.Collections.Generic", "IAsyncEnumerable", 1) {
        return;
    }
    let token = |t: Ty<'a>| t.is_named("System.Threading", "CancellationToken", 0);
    if m.params.iter().any(|p| token(p.ty)) && !m.params.iter().any(|p| p.attributes.iter().any(|a| a.is("EnumeratorCancellationAttribute"))) {
        if let Some(name) = node.name() {
            ctx.report("CS8425", name, "Mark the token `[EnumeratorCancellation]` so `WithCancellation` reaches it");
        }
    }
}
