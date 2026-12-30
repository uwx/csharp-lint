//! Rules that suggest shorter ways to write members and object setup, and rules about documentation comments.
use cslint_lint::semantic::bind::Sym;
use cslint_lint::semantic::symbol::{Flags, MemberRef, Special, TypeRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access, access_expression, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, replace};
use cslint_rules_base::statements::whole_lines;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &["ConvertToAutoProperty", "ConvertToAutoPropertyWhenPossible", "ConvertToAutoPropertyWithPrivateSetter", "IDE0032"],
        kinds: &[Kind::PropertyDeclaration],
        run: auto_property,
    },
    Check { ids: &["UseObjectOrCollectionInitializer"], kinds: &[Kind::ObjectCreationExpression], run: object_initializer },
    Check {
        ids: &["ArrangeTrailingCommaInMultilineLists"],
        kinds: &[
            Kind::EnumDeclaration,
            Kind::InitializerExpression,
            Kind::SwitchExpression,
            Kind::AnonymousObjectCreationExpression,
            Kind::CollectionExpression,
            Kind::PropertyPatternClause,
            Kind::ListPattern,
        ],
        run: trailing_comma,
    },
    Check { ids: &["BuiltInTypeReferenceStyleForMemberAccess"], kinds: &[Kind::MemberAccessExpression], run: built_in_access },
    Check {
        ids: &[
            "InvalidXmlDocComment",
            "CS1570",
            "CS1571",
            "CS1572",
            "CS1573",
            "CS1574",
            "CS1587",
            "CS0419",
            "CS1584",
            "CS1589",
            "CS1658",
            "CS1710",
            "CS1711",
            "CS1712",
            "CS1734",
            "CS1735",
            "CS1580",
            "CS1581",
            "CS1590",
            "CS1723",
        ],
        kinds: &[Kind::CompilationUnit],
        run: doc_comments,
    },
];

/// The single field an accessor or expression body returns or assigns.
fn field_of<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<MemberRef<'a>> {
    let e = e.unparen();
    let own = e.is(Kind::Identifier) || e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|r| r.is(Kind::This));
    ctx.model.member(e).filter(|m| own && m.is_field())
}

fn only_statement<'a>(body: Node<'a>) -> Option<Node<'a>> {
    if !body.is(Kind::Block) {
        return body.expr().or_else(|| body.first_named());
    }
    let mut inner = body.named();
    let first = inner.next()?;
    if inner.next().is_some() { None } else { first.expr() }
}

fn auto_property<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(p), Some(name)) = (ctx.model.member_at(node), node.name()) else { return };
    if p.flags.any(Flags::AUTO | Flags::ABSTRACT) || p.explicit_interface.is_some() || node.child(Field::Value).is_some() {
        return;
    }
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    let is = |a: &Node<'a>, k: Kind| a.name().is_some_and(|n| n.is(k));
    let getter =
        if accessors.is_empty() { node.find(Kind::ArrowExpressionClause) } else { accessors.iter().find(|a| is(a, Kind::KwGet)).and_then(|a| a.body()) };
    let Some(field) = getter.and_then(only_statement).and_then(|e| field_of(ctx, e)) else { return };
    let setter = accessors.iter().find(|a| !is(a, Kind::KwGet));
    if let Some(s) = setter {
        let Some(assignment) = s.body().and_then(only_statement).filter(|a| a.is(Kind::AssignmentExpression) && a.op() == "=") else { return };
        let from_value = assignment.right().is_some_and(|r| r.unparen().text() == "value");
        if !from_value || assignment.left().and_then(|l| field_of(ctx, l)) != Some(field) {
            return;
        }
    }
    let private = field.container == p.container && field.access == cslint_lint::semantic::symbol::Access::Private;
    if !private
        || field.is_static() != p.is_static()
        || !field.ty.same(p.ty)
        || field.is_const()
        || !field.attributes().is_empty()
        || field.flags.any(Flags::VOLATILE | Flags::REF_RETURN)
    {
        return;
    }
    let u = ctx.usage.member(field);
    // An auto-property cannot be passed by reference.
    if u.by_ref {
        return;
    }
    // Serializers see the field's name.
    if !field.is_static() && field.container.attribute("SerializableAttribute").is_some() {
        return;
    }
    // Changing part of a struct value, `field[0] = x`, needs the field itself.
    let partial_write = field.ty.def().is_some_and(|d| d.is_struct())
        && ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(field)).any(|(n, _)| {
            let whole = access_expression(n);
            whole.parent().is_some_and(|p| {
                p.is_any(&[Kind::ElementAccessExpression, Kind::MemberAccessExpression]) && p.expr() == Some(whole) && access_of(p) != Access::Read
            })
        });
    let own_writes = u32::from(setter.is_some());
    if partial_write || node.has_modifier("readonly") && u.late_writes > own_writes {
        return;
    }
    let read_only = field.flags.has(Flags::READONLY);
    let external_write = u.late_writes > own_writes;
    let id = if setter.is_none() && !read_only && external_write && !p.container.is_struct() {
        "ConvertToAutoPropertyWithPrivateSetter"
    } else if u.reads > 1 || external_write {
        "ConvertToAutoPropertyWhenPossible"
    } else {
        "ConvertToAutoProperty"
    };
    let edits = auto_property_fix(ctx, node, name, field, setter.is_some(), read_only).unwrap_or_default();
    if let Some(statement) = field.decl.filter(|d| std::ptr::eq(d.file(), ctx.file)).and_then(Node::parent).and_then(Node::parent) {
        ctx.report_fix("IDE0032", statement, format!("`{}` only stores the value of `{}`", field.name, p.name), Safety::Suggestion, edits.clone());
    }
    ctx.report_fix(id, name, format!("`{}` only wraps `{}`; an auto-property does the same", p.name, field.name), Safety::Suggestion, edits);
}

fn auto_property_fix<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: Node<'a>, field: MemberRef<'a>, settable: bool, read_only: bool) -> Option<Vec<Edit>> {
    let declarator = field.decl?;
    let declaration = declarator.parent()?;
    let statement = declaration.parent()?;
    let single = declaration.find_all(Kind::VariableDeclarator).count() == 1;
    let same_file = std::ptr::eq(declarator.file(), ctx.file) && field.container.decls.get().is_some_and(|d| d.len() == 1);
    // Writing to a member of a struct value works on a field but not on a property.
    let copies = field.ty.def().is_some_and(|d| d.is_struct() && d.special == Special::None) || field.ty.is_type_param();
    let documented = statement.prev_leaf().is_some_and(|p| ctx.file.has_trivia(p.end()..statement.start()));
    // Accessors with their own modifiers or attributes need a closer look.
    let plain = node
        .child(Field::Accessors)
        .is_none_or(|l| l.find_all(Kind::AccessorDeclaration).all(|a| a.modifiers().next().is_none() && !a.has(Kind::AttributeList)));
    let readonly_member = node.has_modifier("readonly") || node.has_modifier("override") || node.has_modifier("virtual");
    if !single || !same_file || copies || documented || !plain || readonly_member {
        return None;
    }
    let uses: Vec<Node<'a>> =
        ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(field)).map(|(n, _)| n).filter(|n| !node.contains(*n)).collect();
    let hidden = ctx.model.locals().any(|l| l.name == name.text());
    if hidden || uses.iter().any(|u| u.ancestors().any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"))) {
        return None;
    }
    let mut edits = vec![delete(whole_lines(statement))];
    edits.extend(node.ty().map(|t| replace(t, t.text())));
    edits.extend(uses.into_iter().map(|u| replace(u, name.text())));
    let accessors = match (settable, read_only) {
        (true, _) => " { get; set; }",
        (false, true) => " { get; }",
        (false, false) => " { get; private set; }",
    };
    let value = declarator.child(Field::Value).map_or(String::new(), |v| format!(" = {};", v.text()));
    edits.push(Edit { range: name.end()..node.end(), text: format!("{accessors}{value}") });
    Some(edits)
}

/// `x = new T(); x.A = 1;` can say `new T { A = 1 }`.
fn object_initializer<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(parent) = node.parent() else { return };
    let (statement, target) = match parent.kind() {
        Kind::VariableDeclarator => (parent.parent().and_then(Node::parent), parent.name()),
        Kind::AssignmentExpression if parent.op() == "=" => (parent.parent(), parent.left()),
        _ => return,
    };
    let (Some(statement), Some(target)) = (statement, target) else { return };
    if !statement.is_any(&[Kind::LocalDeclarationStatement, Kind::ExpressionStatement]) || !target.is(Kind::Identifier) {
        return;
    }
    if statement.is(Kind::LocalDeclarationStatement) && statement.descendants().filter(|n| n.is(Kind::VariableDeclarator)).count() != 1 {
        return;
    }
    let mut assigned: Vec<(Node<'a>, Node<'a>, Node<'a>)> = Vec::new();
    let mut next = statement.next_named();
    while let Some(s) = next.filter(|s| s.is(Kind::ExpressionStatement)) {
        let Some(a) = s.expr().filter(|a| a.is(Kind::AssignmentExpression) && a.op() == "=") else { break };
        let (Some(left), Some(value)) = (a.left(), a.right()) else { break };
        let on_target = left.is(Kind::MemberAccessExpression) && left.expr().is_some_and(|e| e.is(Kind::Identifier) && e.text() == target.text());
        let mentions = value.walk().any(|n| n.is(Kind::Identifier) && n.text() == target.text());
        let Some(member) = left.name().filter(|n| on_target && !mentions && !assigned.iter().any(|(m, ..)| m.text() == n.text())) else { break };
        if !ctx.model.member(left).is_some_and(|m| m.is_field() || m.is_property()) {
            break;
        }
        assigned.push((member, value, s));
        next = s.next_named();
    }
    let Some((_, _, last)) = assigned.last().copied() else { return };
    let keyword = node.find(Kind::KwNew).unwrap_or(node);
    let mut edits = Vec::new();
    // An initializer that throws would leave the resource of a `using` undisposed.
    if node.child(Field::Initializer).is_none() && !statement.has(Kind::KwUsing) {
        let indent = ctx.file.indent_at(statement.start());
        let nl = ctx.file.newline();
        let lines: Vec<String> = assigned.iter().map(|(m, v, _)| format!("{indent}    {} = {}", m.text(), v.text())).collect();
        // Keep whatever separates the statements when it holds comments: `report_fix` refuses to drop them.
        edits.push(Edit { range: node.end()..node.end(), text: format!("{nl}{indent}{{{nl}{}{nl}{indent}}}", lines.join(&format!(",{nl}"))) });
        edits.push(delete(statement.end()..last.end()));
    }
    ctx.report_fix("UseObjectOrCollectionInitializer", keyword, "Set these members in an object initializer", Safety::Suggestion, edits);
}

fn trailing_comma<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let list = if node.is(Kind::EnumDeclaration) { node.body().unwrap_or(node) } else { node };
    let children: Vec<Node<'a>> = list.children().collect();
    let [.., comma, close] = children[..] else { return };
    if comma.is(Kind::Comma) && close.is_any(&[Kind::RBrace, Kind::RBracket]) && comma.end_line() != close.line() {
        ctx.report_fix("ArrangeTrailingCommaInMultilineLists", comma, "The last item needs no comma", Safety::Safe, vec![delete(comma.range())]);
    }
}

fn built_in_access<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr().filter(|e| e.is_any(&[Kind::Identifier, Kind::MemberAccessExpression])) else { return };
    let Sym::Type(t) = ctx.model.sym(e) else { return };
    let last = if e.is(Kind::Identifier) { Some(e) } else { e.name() };
    let Some(keyword) = t.special.keyword().filter(|_| last.is_some_and(|n| n.text() == t.name)) else { return };
    if !matches!(t.special, Special::IntPtr | Special::UIntPtr) {
        ctx.report_fix("BuiltInTypeReferenceStyleForMemberAccess", e, format!("Use `{keyword}`"), Safety::Safe, vec![replace(e, keyword)]);
    }
}

/// The compiler checks comments only when it generates documentation.
fn doc<'a>(ctx: &mut Ctx<'a, '_>, compiler_id: &str, at: std::ops::Range<u32>, message: impl Into<String>) {
    let message = message.into();
    if ctx.project.info.documentation {
        ctx.report(compiler_id, at.clone(), message.clone());
    }
    ctx.report("InvalidXmlDocComment", at, message);
}

fn doc_comments<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let file = ctx.file;
    let mut comments = file.comments.iter().filter(|c| c.doc).peekable();
    let mut leaf = Some(root.first_leaf());
    while let Some(first) = comments.next() {
        // Consecutive `///` lines form one comment.
        let mut end = first.end;
        while let Some(c) =
            comments.next_if(|c| !first.block && !c.block && file.slice(end..c.start).trim().is_empty() && file.slice(end..c.start).matches('\n').count() <= 1)
        {
            end = c.end;
        }
        while let Some(l) = leaf.filter(|l| l.start() < end) {
            leaf = l.next_leaf();
        }
        let owner = leaf.and_then(|l| {
            l.ancestors()
                .chain([l])
                .filter(|a| a.start() == l.start())
                .find(|a| (a.kind().is_member_declaration() || a.kind().is_type_declaration()) && a.start() >= end)
        });
        let Some(owner) = owner else {
            doc(ctx, "CS1587", first.start..end, "Nothing here can be documented by this comment");
            continue;
        };
        tags(ctx, first.start, end, owner);
    }
}

/// A method group without a parameter list could mean any overload.
fn overloaded_reference<'a>(
    ctx: &mut Ctx<'a, '_>,
    at: u32,
    text: &str,
    scope: Option<TypeRef<'a>>,
    find: &dyn Fn(&str) -> Option<TypeRef<'a>>,
    arity: Option<usize>,
) {
    if !text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_')) {
        return;
    }
    let (owner, name) = match text.rsplit_once('.') {
        Some((path, name)) if !path.contains('.') => (find(path), name),
        Some(_) => return,
        None => (scope, text),
    };
    let overloads = owner.map_or(0, |t| {
        t.members().named(name).iter().filter(|m| m.is_method() && arity.map_or(m.type_params.is_empty(), |n| m.type_params.len() == n)).count()
    });
    if overloads > 1 {
        if ctx.project.info.documentation {
            ctx.report("CS0419", at..at + text.len() as u32, format!("`{text}` has several overloads; add the parameter types"));
        }
        ctx.report("InvalidXmlDocComment", at..at + text.len() as u32, format!("`{text}` has several overloads; add the parameter types"));
    }
}

/// The type that `explicit operator T(U)` converts to.
fn conversion_reference<'a>(ctx: &mut Ctx<'a, '_>, at: u32, target: &str, owner: Node<'a>) -> bool {
    let env = ctx.project.env(owner, ctx.model.type_at(owner).or_else(|| ctx.model.enclosing_type(owner)));
    let (name, arguments) = target.split_once('{').map_or((target, ""), |(n, a)| (n, a.trim_end_matches('}')));
    let count = if arguments.is_empty() { 0 } else { arguments.split(',').count() };
    let simple = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let parts: Vec<(&str, usize)> =
        std::iter::once((name, count)).chain(arguments.split(',').map(str::trim).filter(|a| !a.is_empty()).map(|a| (a, 0))).collect();
    let unknown = |(word, arity): &(&str, usize)| Special::from_keyword(word) == Special::None && env.simple(ctx.file, word, *arity).is_none();
    let missing = parts.iter().all(|p| simple(p.0)) && parts.iter().any(unknown);
    if missing {
        ctx.report("CS1581", at..at + target.len() as u32, format!("No type is called `{target}`"));
    }
    missing
}

/// Reports a `cref` whose first name means nothing here.
fn reference<'a>(ctx: &mut Ctx<'a, '_>, at: u32, text: &str, owner: Node<'a>) {
    if text.contains('(') && !text.ends_with(')') {
        if ctx.project.info.documentation {
            ctx.report("CS1584", at..at + text.len() as u32, format!("`{text}` is not a complete reference"));
            let end = at + text.len() as u32;
            ctx.report("CS1658", end..end, "`)` is missing");
        }
        return;
    }
    let conversion =
        ["implicit operator ", "explicit operator "].iter().find_map(|k| text.find(k).filter(|i| *i == 0 || text[..*i].ends_with('.')).map(|i| i + k.len()));
    if let Some(from) = conversion {
        let path = text[..from].rsplit_once('.').map(|(path, _)| path);
        let scope = ctx.model.type_at(owner).or_else(|| ctx.model.enclosing_type(owner));
        let holder = match path {
            Some(p) => match ctx.project.env(owner, scope).simple(ctx.file, p, 0) {
                Some(cslint_lint::semantic::world::Named::Type(t)) => Some(t),
                _ => None,
            },
            None => scope,
        };
        let operator = if text[..from].contains("implicit") { "op_Implicit" } else { "op_Explicit" };
        if ctx.project.info.documentation {
            let target = text[from..].split('(').next().unwrap_or_default().trim_end();
            let results: Vec<Special> = holder.map_or(vec![], |t| t.members().named(operator).iter().map(|m| m.ty.special()).collect());
            let wanted = Special::from_keyword(target);
            if holder.is_some() && (results.is_empty() || wanted != Special::None && !results.contains(&wanted)) {
                ctx.report("CS1574", at..at + text.len() as u32, format!("`{text}` refers to nothing"));
                return;
            }
            let unknown = conversion_reference(ctx, at + from as u32, target, owner);
            if unknown {
                ctx.report("CS1574", at..at + text.len() as u32, format!("`{text}` refers to nothing"));
            }
        }
        return;
    }
    let len = text.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(text.len());
    let (name, rest) = text.split_at(len);
    let scope = ctx.model.type_at(owner).or_else(|| ctx.model.enclosing_type(owner));
    let env = ctx.project.env(owner, scope);
    let file = ctx.file;
    if let Some(open) = text.find('{') {
        let close = text[open + 1..].find('}').map_or(text.len(), |i| open + 1 + i);
        let plain = format!("{}{}", &text[..open], &text[close + 1..]);
        if !plain.contains('(') {
            let arity = text[open + 1..close].split(',').filter(|a| !a.trim().is_empty()).count();
            overloaded_reference(
                ctx,
                at,
                &plain,
                scope,
                &|n| match env.simple(file, n, 0) {
                    Some(cslint_lint::semantic::world::Named::Type(t)) => Some(t),
                    _ => None,
                },
                Some(arity),
            );
        }
        return;
    }
    // `T:Name`, `global::Name` and operator references are not checked.
    let checked = !name.is_empty() && !rest.starts_with(':') && name != "operator" && name != "this";
    if !checked || Special::from_keyword(name) != Special::None {
        return;
    }
    let parameter = |word: &str| {
        let lists = owner.ancestors().chain([owner]).filter_map(|a| a.child(Field::TypeParameters));
        lists.flat_map(|l| l.named()).filter_map(Node::name).any(|p| p.text() == word)
    };
    if ctx.project.info.documentation && parameter(text) {
        ctx.report("CS1723", at..at + text.len() as u32, format!("`{text}` is a type parameter; use `typeparamref`"));
        return;
    }
    if let Some((open, close)) = text.find('(').zip(text.rfind(')')).filter(|_| ctx.project.info.documentation) {
        let mut from = open + 1;
        for part in text[open + 1..close].split(',') {
            let word = part.trim();
            let position = from + (part.len() - part.trim_start().len());
            from += part.len() + 1;
            let simple = !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && Special::from_keyword(word) == Special::None;
            if simple && !parameter(word) && env.simple(ctx.file, word, 0).is_none() {
                ctx.report("CS1580", at + position as u32..at + (position + word.len()) as u32, format!("No type is called `{word}`"));
                ctx.report("CS1574", at..at + text.len() as u32, format!("`{text}` refers to nothing"));
                return;
            }
        }
    }
    overloaded_reference(
        ctx,
        at,
        text,
        scope,
        &|n| match env.simple(file, n, 0) {
            Some(cslint_lint::semantic::world::Named::Type(t)) => Some(t),
            _ => None,
        },
        None,
    );
    let member = std::iter::successors(scope, |t| t.container)
        .any(|t| t.name == name || !ctx.project.lookup(t.self_ty(), name).is_empty() || !t.members().named(name).is_empty());
    if !member && env.simple(ctx.file, name, 0).is_none() {
        doc(ctx, "CS1574", at..at + len as u32, format!("Nothing named `{name}` is in scope"));
    }
}

/// Checks that tags are balanced and that parameter names exist.
fn tags<'a>(ctx: &mut Ctx<'a, '_>, start: u32, end: u32, owner: Node<'a>) {
    let text = ctx.file.slice(start..end);
    let mut open: Vec<(&str, u32)> = Vec::new();
    let mut documented: Vec<&str> = Vec::new();
    let mut described: Vec<&str> = Vec::new();
    let type_parameters: Vec<Node<'a>> = owner.child(Field::TypeParameters).into_iter().flat_map(|l| l.named()).filter_map(Node::name).collect();
    let parameters: Vec<Node<'a>> = owner.params().filter_map(Node::name).collect();
    let mut at = 0;
    while let Some(lt) = text[at..].find('<').map(|i| i + at) {
        let rest = &text[lt..];
        if let Some(skip) =
            [("<!--", "-->"), ("<![CDATA[", "]]>")].iter().find(|(o, _)| rest.starts_with(o)).map(|(_, c)| rest.find(c).map_or(rest.len(), |i| i + c.len()))
        {
            at = lt + skip;
            continue;
        }
        let closing = rest[1..].starts_with('/');
        let name_at = lt + 1 + usize::from(closing);
        let len = text[name_at..].find(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '-' | ':' | '.')).unwrap_or(text.len() - name_at);
        let Some(gt) = rest.find('>').map(|i| i + lt).filter(|_| len > 0) else { break };
        let (name, position) = (&text[name_at..name_at + len], start + name_at as u32);
        at = gt + 1;
        if closing {
            match open.iter().rposition(|(n, _)| *n == name) {
                None => doc(ctx, "CS1570", start + lt as u32..start + at as u32, format!("`</{name}>` closes nothing")),
                Some(i) => {
                    if i + 1 < open.len() {
                        for (n, p) in open.drain(i + 1..).collect::<Vec<_>>() {
                            doc(ctx, "CS1570", p..p + n.len() as u32, format!("`<{n}>` is never closed"));
                        }
                        doc(ctx, "CS1570", start + lt as u32..start + lt as u32 + 1, format!("`</{name}>` arrives before inner elements are closed"));
                    }
                    open.truncate(i);
                }
            }
            continue;
        }
        if matches!(name, "param" | "paramref") {
            if let Some(quoted) = text[name_at..gt].split_once("name=").map(|(_, v)| v.trim_start()) {
                let value = quoted.get(1..).and_then(|v| v.split(['"', '\'']).next()).unwrap_or("");
                let from = start + (value.as_ptr() as usize - text.as_ptr() as usize) as u32;
                let known = parameters.iter().any(|p| p.text().trim_start_matches('@') == value)
                    || value == "value" && owner.is_any(&[Kind::PropertyDeclaration, Kind::IndexerDeclaration]);
                if !known && name == "paramref" {
                    let at = from..from + value.len() as u32;
                    if ctx.project.info.documentation {
                        ctx.report("CS1734", at.clone(), format!("There is no parameter `{value}`"));
                    }
                    ctx.report("InvalidXmlDocComment", at, format!("There is no parameter `{value}`"));
                } else if !known {
                    doc(ctx, "CS1572", from..from + value.len() as u32, format!("There is no parameter `{value}`"));
                }
                if name == "param" && documented.contains(&value) {
                    doc(ctx, "CS1571", from..from + value.len() as u32, format!("`{value}` is described twice"));
                }
                if name == "param" {
                    documented.push(value);
                }
            }
        }
        let attribute = |key: &str| {
            text[name_at..gt]
                .split_once(key)
                .and_then(|(_, v)| v.trim_start().strip_prefix('='))
                .and_then(|v| v.trim_start().get(1..)?.split(['"', '\'']).next())
        };
        if let Some(value) = attribute("name").filter(|_| matches!(name, "typeparam" | "typeparamref")) {
            let from = start + (value.as_ptr() as usize - text.as_ptr() as usize) as u32;
            let at = from..from + value.len() as u32;
            let own = type_parameters.iter().any(|p| p.text() == value);
            let outer =
                || owner.ancestors().filter_map(|a| a.child(Field::TypeParameters)).flat_map(|l| l.named()).filter_map(Node::name).any(|p| p.text() == value);
            if name == "typeparamref" {
                if !own && !outer() {
                    if ctx.project.info.documentation {
                        ctx.report("CS1735", at.clone(), format!("There is no type parameter `{value}`"));
                    }
                    ctx.report("InvalidXmlDocComment", at, format!("There is no type parameter `{value}`"));
                }
            } else if !own {
                if ctx.project.info.documentation {
                    ctx.report("CS1711", at.clone(), format!("There is no type parameter `{value}`"));
                }
                ctx.report("InvalidXmlDocComment", at, format!("There is no type parameter `{value}`"));
            } else if described.contains(&value) {
                ctx.report("CS1710", start + (name_at + len + 1) as u32..at.end + 1, format!("`{value}` is described twice"));
            } else {
                described.push(value);
            }
        }
        if name == "include" && ctx.project.info.documentation {
            let path = attribute("file").map(|f| ctx.file.path.parent().map_or_else(|| f.into(), |d| d.join(f)));
            if attribute("file").is_none() || attribute("path").is_none() {
                ctx.report("CS1590", start + lt as u32..start + gt as u32 + 1, "An include needs both a file and a path");
            } else if path.is_some_and(|p: std::path::PathBuf| !p.exists()) {
                ctx.report("CS1589", start + lt as u32..start + gt as u32 + 1, "The included file does not exist");
            }
        }
        if let Some(v) = text[name_at..gt].split_once("cref=\"").and_then(|(_, v)| v.split('"').next()) {
            reference(ctx, start + (v.as_ptr() as usize - text.as_ptr() as usize) as u32, v, owner);
        }
        if !text[..gt].ends_with('/') {
            open.push((name, position));
        }
    }
    for (n, p) in open {
        doc(ctx, "CS1570", p..p + n.len() as u32, format!("`<{n}>` is never closed"));
    }
    if !described.is_empty() {
        for p in type_parameters.iter().filter(|p| !described.contains(&p.text())) {
            ctx.report("CS1712", *p, format!("The comment does not describe `{}`", p.text()));
        }
    }
    // Documenting some parameters but not all looks like an oversight.
    if !documented.is_empty() {
        for p in parameters.iter().filter(|p| !documented.contains(&p.text().trim_start_matches('@'))) {
            doc(ctx, "CS1573", p.range(), format!("The comment does not describe `{}`", p.text()));
        }
    }
}
