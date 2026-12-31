//! Rules about the shape of types and members.
use super::style::common_type;
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::{Access, Flags, MemberKind, MemberRef, Special, TypeKind};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_expression, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::compiler_signatures::attribute_is;
use cslint_rules_base::edits::changed_in_place;
use cslint_rules_base::statements::whole_lines;

const CLASSES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["ConvertToPrimaryConstructor"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration], run: primary_constructor },
    Check { ids: &["IDE0290"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration], run: ide_primary_constructor },
    Check {
        ids: &["RedundantTypeDeclarationBody", "RedundantExtendsListEntry", "MemberHidesStaticFromOuterClass", "ConvertToExtensionBlock"],
        kinds: CLASSES,
        run: type_shape,
    },
    Check { ids: &["ReplaceWithFieldKeyword"], kinds: &[Kind::PropertyDeclaration], run: field_keyword },
    Check {
        ids: &["ArrangeTypeMemberModifiers"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::EventDeclaration,
            Kind::ConstructorDeclaration,
            Kind::VariableDeclarator,
        ],
        run: explicit_access,
    },
    Check {
        ids: &["NonReadonlyMemberInGetHashCode", "BaseObjectGetHashCodeCallInGetHashCode", "BaseObjectEqualsIsObjectEquals", "IDE0070"],
        kinds: &[Kind::MethodDeclaration],
        run: equality,
    },
    Check { ids: &["IDE0220", "PossibleInvalidCastExceptionInForeachLoop"], kinds: &[Kind::ForeachStatement], run: foreach_cast },
    Check { ids: &["VirtualMemberCallInConstructor", "CA2214"], kinds: &[Kind::ConstructorDeclaration], run: virtual_call },
    Check { ids: &["ValueParameterNotUsed"], kinds: &[Kind::AccessorDeclaration], run: ignored_value },
    Check { ids: &["ParameterHidesMember", "LocalVariableHidesMember"], kinds: &[Kind::CompilationUnit], run: hidden_members },
    Check { ids: &["UseCollectionExpression", "IDE0303", "IDE0305", "IDE0306"], kinds: CREATIONS, run: collection_expression },
    Check { ids: &["RedundantExplicitArrayCreation"], kinds: &[Kind::ArrayCreationExpression], run: array_type },
    Check { ids: &["SimilarAnonymousTypeNearby"], kinds: &[Kind::AnonymousObjectCreationExpression], run: similar_anonymous },
    Check { ids: &["InlineTemporaryVariable"], kinds: &[Kind::VariableDeclarator, Kind::DeclarationPattern], run: temporary },
    Check { ids: &["MethodHasAsyncOverload", "MethodHasAsyncOverloadWithCancellation", "CA1849"], kinds: &[Kind::InvocationExpression], run: async_overload },
    Check { ids: &["UseAwaitUsing"], kinds: &[Kind::UsingStatement, Kind::LocalDeclarationStatement], run: await_using },
    Check { ids: &["RedundantTypeArgumentsOfMethod"], kinds: &[Kind::GenericName], run: type_arguments },
    Check { ids: &["MoveLocalFunctionAfterJumpStatement"], kinds: &[Kind::LocalFunctionStatement], run: function_order },
    Check { ids: &["DuplicatedSequentialIfBodies", "RedundantCheckBeforeAssignment"], kinds: &[Kind::IfStatement], run: branches },
];

const CREATIONS: &[Kind] = &[
    Kind::ObjectCreationExpression,
    Kind::ImplicitObjectCreationExpression,
    Kind::ArrayCreationExpression,
    Kind::ImplicitArrayCreationExpression,
    Kind::InitializerExpression,
    Kind::InvocationExpression,
];

fn own_member<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<MemberRef<'a>> {
    let e = e.unparen();
    let own = e.is(Kind::Identifier) || e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|r| r.is(Kind::This));
    ctx.model.member(e).filter(|_| own)
}

fn primary_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node).filter(|_| ctx.project.info.lang_version.at_least(12)) else { return };
    if node.child(Field::Parameters).is_some() || t.is_static() || node.has_modifier("partial") || t.decls.get().is_some_and(|d| d.len() > 1) {
        return;
    }
    let constructors: Vec<Node<'a>> =
        node.body().into_iter().flat_map(|b| b.find_all(Kind::ConstructorDeclaration)).filter(|c| !c.has_modifier("static")).collect();
    let chained = |c: &Node<'a>| c.find(Kind::ConstructorInitializer).is_some_and(|i| i.has(Kind::This));
    let mains: Vec<Node<'a>> = constructors.iter().copied().filter(|c| !chained(c)).collect();
    let max = mains.iter().map(|c| c.params().count()).max().unwrap_or(0);
    let mut widest = mains.iter().filter(|c| c.params().count() == max);
    let (Some(c), None) = (widest.next().copied(), widest.next()) else { return };
    let (Some(name), Some(body)) = (c.name(), c.body().or_else(|| c.find(Kind::ArrowExpressionClause))) else { return };
    // A primary constructor is as accessible as its type.
    let narrower = ctx.model.member_at(c).is_none_or(|m| m.access != Access::Public);
    if narrower {
        return;
    }
    let documented = ctx.file.comments.iter().rfind(|cm| cm.end <= c.start()).is_some_and(|cm| {
        let text = ctx.file.slice(cm.start..cm.end);
        (text.starts_with("///") || text.starts_with("/**")) && ctx.file.slice(cm.end..c.start()).trim().is_empty()
    });
    // Hints to the runtime are no reason to keep a constructor, but the fix would lose them.
    let marked = c.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| !attribute_is(a, "MethodImpl"));
    if c.params().next().is_none()
        || marked
        || c.has_modifier("unsafe")
        || documented
        || c.params().any(|p| p.modifiers().any(|m| matches!(m.text(), "ref" | "out")))
    {
        return;
    }
    // Initializers cannot refer to the instance.
    let uses_instance = |e: Node<'a>| {
        e.walk().any(|n| {
            n.is(Kind::This)
                || n.is(Kind::Identifier)
                    && access_expression(n) == n
                    && !n.parent().is_some_and(|p| p.parent_kind() == Kind::InitializerExpression && n.field() == Field::Left)
                    && ctx.model.member(n).is_some_and(|m| !m.is_static() && m.kind != MemberKind::Constructor)
        })
    };
    let params: Vec<_> = c.params().filter_map(|p| ctx.model.declared(p)).collect();
    // The values that a constructor stores in members of this type, if it does nothing else.
    let stores = |body: Node<'a>| -> Option<Vec<(MemberRef<'a>, Node<'a>)>> {
        let store = |s: Node<'a>| {
            let e = s.expr().or_else(|| s.first_named()).filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=")?;
            let (m, value) = (own_member(ctx, e.left()?)?, e.right()?);
            let stored = m.is_field() || m.is_property() && m.flags.has(Flags::AUTO);
            (stored && m.container == t && !m.is_static() && !uses_instance(value)).then_some((m, value))
        };
        if body.is(Kind::Block) { body.named().map(store).collect() } else { Some(vec![store(body)?]) }
    };
    let Some(found) = stores(body) else { return };
    // Each member needs room for one initializer.
    let initialized = |m: MemberRef<'a>| m.decl.is_none_or(|d| d.child(Field::Value).is_some());
    if found.iter().enumerate().any(|(i, (m, _))| initialized(m) || found[..i].iter().any(|(o, _)| o == m)) {
        return;
    }
    let base = c.find(Kind::ConstructorInitializer);
    let passed: Vec<_> = found
        .iter()
        .map(|(_, value)| *value)
        .chain(base)
        .flat_map(Node::walk)
        .filter(|n| n.is(Kind::Identifier) && !n.ancestors().take_while(|a| *a != c).any(|a| a.expr().is_some_and(|e| e.text() == "nameof")))
        .filter_map(|n| ctx.model.local(n))
        .collect();
    if params.iter().any(|p| !passed.contains(p)) {
        return;
    }
    let others: Vec<Node<'a>> = mains.iter().copied().filter(|o| *o != c).collect();
    // Another constructor can call the primary one when both only store values.
    let plain = || base.is_none() && found.iter().all(|(_, value)| ctx.model.local(*value).is_some_and(|l| params.contains(&l)));
    let callable = |o: &Node<'a>| {
        let body = o.body().or_else(|| o.find(Kind::ArrowExpressionClause));
        o.find(Kind::ConstructorInitializer).is_none()
            && body.and_then(stores).is_some_and(|s| !s.is_empty() && s.iter().all(|(m, _)| found.iter().any(|(f, _)| f == m)))
    };
    if !others.is_empty() && !(plain() && others.iter().all(callable)) {
        return;
    }
    let edits = if others.is_empty() { cslint_rules_base::edits::primary_constructor(ctx, node, c, &found) } else { vec![] };
    ctx.report_fix("ConvertToPrimaryConstructor", name, "The constructor only passes its parameters on", Safety::Safe, edits);
}

/// Roslyn's primary-constructor suggestion: one instance constructor whose
/// parameters only feed assignments to this type's members.
fn ide_primary_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(12) {
        return;
    }
    let Some(t) = ctx.model.type_at(node) else { return };
    if t.is_record() || t.decls.get().and_then(|d| d.first()) != Some(&node) {
        return;
    }
    let constructors: Vec<Node<'a>> =
        node.body().into_iter().flat_map(|b| b.find_all(Kind::ConstructorDeclaration).filter(|c| !c.has_modifier("static"))).collect();
    let chained = |c: &Node<'a>| c.find(Kind::ConstructorInitializer).is_some_and(|i| i.has(Kind::This));
    let mut mains = constructors.iter().copied().filter(|c| !chained(c));
    let Some(c) = mains.next().filter(|_| mains.next().is_none()) else { return };
    let public = ctx.model.member_at(c).is_some_and(|m| m.access.is_external());
    let params: Vec<&'a str> = c.params().filter_map(Node::name).map(Node::text).collect();
    if !public || params.is_empty() {
        return;
    }
    let base = c.find(Kind::ConstructorInitializer);
    let base_uses_param = base.is_some_and(|b| params.iter().any(|p| b.walk().any(|n| n.is(Kind::Identifier) && n.text() == *p)));
    let Some(body) = c.body().or_else(|| c.find(Kind::ArrowExpressionClause)) else { return };
    let statements: Vec<Node<'a>> = if body.is(Kind::Block) { body.named().collect() } else { vec![body] };
    let mut used_param = base_uses_param;
    let mut assigned = Vec::new();
    for s in statements {
        let Some(a) = s.expr().filter(|e| s.is(Kind::ExpressionStatement) && e.is(Kind::AssignmentExpression) && e.op() == "=") else { return };
        let (Some(l), Some(r)) = (a.left(), a.right()) else { return };
        assigned.push(a);
        let target = l.unparen();
        let own = target.is(Kind::Identifier) || target.is(Kind::MemberAccessExpression) && target.expr().is_some_and(|e| e.is(Kind::This));
        let Some(m) = ctx.model.member(target).filter(|m| own && m.container == t && !m.is_static() && m.decl.is_some_and(|d| node.contains(d))) else {
            return;
        };
        if !(m.is_field() || m.is_property() && m.setter.is_some()) {
            return;
        }
        // The value must be computable from parameters and static state, not from this instance.
        let uses_this = r.walk().any(|n| {
            if n.is_any(&[Kind::This, Kind::Base]) {
                return true;
            }
            if let Sym::Member(m) = ctx.model.sym(n) {
                if m.is_static() || m.container != t {
                    return false;
                }
                // `point.X` reads another object's member, not ours.
                let access = n.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n));
                return access.is_none() || access.and_then(Node::expr).is_some_and(|e| e.is(Kind::This));
            }
            false
        });
        if uses_this {
            return;
        }
        if params.iter().any(|p| r.walk().any(|n| n.is(Kind::Identifier) && n.text() == *p)) {
            used_param = true;
        }
    }
    if used_param {
        if let Some(name) = c.name() {
            let found: Vec<(MemberRef<'a>, Node<'a>)> = assigned.iter().filter_map(|a| Some((ctx.model.member(a.left()?.unparen())?, a.right()?))).collect();
            let one_part = t.decls.get().is_some_and(|d| d.len() == 1) && node.child(Field::Parameters).is_none();
            let edits = if one_part { cslint_rules_base::edits::primary_constructor(ctx, node, c, &found) } else { vec![] };
            ctx.report_fix("IDE0290", name, "Use a primary constructor", Safety::Safe, edits);
        }
    }
}

fn type_shape<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    if let Some(body) = node.body().filter(|b| b.is(Kind::DeclarationList) && b.named().next().is_none() && !b.has_comments()) {
        if ctx.project.info.lang_version.at_least(12) {
            let start = body.prev_leaf().map_or(body.start(), Node::end);
            // `class C { };` already ends in one.
            let terminated = ctx.file.text[body.end() as usize..].trim_start().starts_with(';');
            let edits = vec![cslint_lint::Edit { range: start..body.end(), text: if terminated { "" } else { ";" }.into() }];
            ctx.report_fix("RedundantTypeDeclarationBody", body, "An empty body can be a semicolon", Safety::Safe, edits);
        }
    }
    if let Some(list) = node.find(Kind::BaseList) {
        let entries: Vec<(Node<'a>, Ty<'a>)> =
            list.named().map(|n| (n, ctx.model.ty(if n.is(Kind::PrimaryConstructorBaseType) { n.ty().unwrap_or(n) } else { n }))).collect();
        for (n, ty) in entries.iter().filter(|(_, t)| t.is_interface()) {
            let implied = entries.iter().any(|(o, other)| o != n && other.is_interface() && ctx.project.all_interfaces(*other).iter().any(|i| i.same(*ty)));
            if implied {
                let edits = match n.next_named() {
                    Some(next) => vec![delete(n.start()..next.start())],
                    None => n.prev_named().map(|p| vec![delete(p.end()..n.end())]).unwrap_or_default(),
                };
                ctx.report_fix("RedundantExtendsListEntry", *n, "Another entry already brings this interface", Safety::Safe, edits);
            }
        }
    }
    if let Some(outer) = t.container {
        for m in t
            .members()
            .all
            .iter()
            .filter(|m| !m.is_override() && m.explicit_interface.is_none() && !matches!(m.kind, MemberKind::Constructor | MemberKind::StaticConstructor))
        {
            let Some(at) = m.decl.filter(|d| node.contains(*d)).and_then(Node::name).filter(|n| n.is(Kind::Identifier)) else { continue };
            if ctx.project.lookup(outer.self_ty(), m.name).iter().any(|f| (f.member.is_static() || f.member.is_const()) && !f.member.name.starts_with('.')) {
                let wanted = cslint_rules_base::edits::fresh_variant(at, at.text());
                let edits = if ctx.project.implemented(m).is_empty() { cslint_rules_base::naming::renamed(ctx, at, Sym::Member(m), &wanted) } else { vec![] };
                ctx.report_fix(
                    "MemberHidesStaticFromOuterClass",
                    at,
                    format!("`{}` hides the static member of `{}`", m.name, outer.name),
                    Safety::Suggestion,
                    edits,
                );
            }
        }
    }
    if ctx.project.info.lang_version.at_least(14) && t.is_static() {
        let extensions: Vec<MemberRef<'a>> = t
            .members()
            .all
            .iter()
            .copied()
            .filter(|m| {
                m.is_extension()
                    && m.decl.is_some_and(|d| {
                        d.is(Kind::MethodDeclaration) && node.contains(d) && !d.ancestors().take_while(|a| *a != node).any(|a| a.is(Kind::ExtensionDeclaration))
                    })
            })
            .collect();
        let receiver = |m: MemberRef<'a>| m.params.first().map(|p| p.ty);
        for (i, m) in extensions.iter().enumerate() {
            let same = |o: &MemberRef<'a>| receiver(o).zip(receiver(m)).is_some_and(|(a, b)| a.same(b));
            if !extensions[..i].iter().any(same) && extensions[i + 1..].iter().any(same) {
                if let Some(name) = m.decl.and_then(Node::name) {
                    let edits = (|| {
                        let close = node.last_leaf();
                        if close.text() != "}" {
                            return None;
                        }
                        let shape = |o: &MemberRef<'a>| -> Option<(String, String, Vec<String>)> {
                            let p = o.params.first()?.decl.filter(|d| d.is(Kind::Parameter) && std::ptr::eq(d.file(), ctx.file))?;
                            let ty = p.ty()?.text().to_string();
                            let name = p.name()?.text().to_string();
                            let mods = p.modifiers().map(|n| n.text().to_string()).filter(|m| m != "this").collect::<Vec<_>>();
                            Some((ty, name, mods))
                        };
                        let target = shape(m)?;
                        if extensions.iter().filter(|o| same(o)).any(|o| shape(o) != Some(target.clone())) {
                            return None;
                        }
                        let mut converted = Vec::new();
                        let mut edits = Vec::new();
                        for member in extensions.iter().filter(|o| same(o)) {
                            let method = member.decl.filter(|d| d.is(Kind::MethodDeclaration) && std::ptr::eq(d.file(), ctx.file))?;
                            let first = method.params().next().filter(|p| p.has_modifier("this"))?;
                            let text = method.text();
                            let param_start = (first.start() - method.start()) as usize;
                            let param_end = (first.end() - method.start()) as usize;
                            let head = text[..param_start].replacen("static ", "", 1);
                            let mut tail = &text[param_end..];
                            if let Some(rest) = tail.strip_prefix(',') {
                                tail = rest.trim_start();
                            }
                            converted.push(format!("{head}{tail}"));
                            edits.push(delete(method.range()));
                        }
                        let receiver_param = m.params.first().and_then(|p| p.decl).filter(|d| d.is(Kind::Parameter) && std::ptr::eq(d.file(), ctx.file))?;
                        let ty = receiver_param.ty()?;
                        let pname = receiver_param.name()?.text().to_string();
                        let mods = receiver_param.modifiers().map(Node::text).filter(|m| *m != "this").collect::<Vec<_>>();
                        let receiver = if mods.is_empty() { format!("{} {pname}", ty.text()) } else { format!("{} {} {pname}", mods.join(" "), ty.text()) };
                        let block = format!("extension({receiver}) {{ {} }}", converted.join(" "));
                        edits.push(insert(close.start(), format!("{block} ")));
                        Some(edits)
                    })()
                    .unwrap_or_default();
                    ctx.report_fix(
                        "ConvertToExtensionBlock",
                        name,
                        "Extension methods on the same type can share an `extension` block",
                        Safety::Suggestion,
                        edits,
                    );
                }
            }
        }
    }
}

fn field_keyword<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(property) = ctx.model.member_at(node).filter(|_| ctx.project.info.lang_version.at_least(14)) else { return };
    if property.flags.has(Flags::AUTO) || property.container.is_interface() {
        return;
    }
    let mut fields: Vec<MemberRef<'a>> = Vec::new();
    for (_, i) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier) && node.contains(*n)) {
        if let Sym::Member(m) = i.sym {
            if m.is_field() && m.container == property.container && !fields.contains(&m) {
                fields.push(m);
            }
        }
    }
    let candidates: Vec<MemberRef<'a>> = fields
        .into_iter()
        .filter(|f| {
            f.access == Access::Private
                && f.is_static() == property.is_static()
                && f.ty == property.ty
                && f.attributes().is_empty()
                && !f.flags.any(Flags::READONLY | Flags::CONST | Flags::VOLATILE)
                && !ctx.usage.member(f).by_ref
                && !ctx.usage.may_mean(f.name)
        })
        .collect();
    let [field] = candidates[..] else { return };
    let Some(declaration) = field.decl.and_then(Node::parent).and_then(Node::parent) else { return };
    let single = declaration.descendants().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1;
    // Partial types keep some uses in other files; the index knows the total.
    let inside = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(field) && node.contains(*n)).count() as u32;
    let all = ctx.model.nodes().filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(field) && !declaration.contains(*n)).count() as u32;
    let one_file = field.container.decls.get().is_some_and(|d| d.len() == 1);
    let shadowed = node.walk().any(|n| n.is(Kind::Identifier) && n.text() == "field");
    if single && one_file && inside == all && !shadowed && !is_plain_wrapper(ctx, node, field) {
        let uses: Vec<Node<'a>> = ctx
            .model
            .nodes()
            .filter(|(n, i)| n.is(Kind::Identifier) && i.sym == Sym::Member(field) && node.contains(*n))
            .map(|(n, _)| access_expression(n))
            .collect();
        let value = field.decl.and_then(|d| d.child(Field::Value));
        let accessors = node.child(Field::Accessors);
        let named = uses.iter().any(|u| u.ancestors().take_while(|a| *a != node).any(|a| a.expr().is_some_and(|e| e.text() == "nameof")));
        let foreign = uses.iter().any(|u| u.is(Kind::MemberAccessExpression) && !u.expr().is_some_and(|e| e.is(Kind::This)));
        let edits = if named || foreign || node.child(Field::Value).is_some() || value.is_some() && accessors.is_none() {
            vec![]
        } else {
            let mut edits: Vec<Edit> = uses.iter().map(|u| replace(*u, "field")).collect();
            edits.extend(value.map(|v| insert(node.end(), format!(" = {};", v.text()))));
            edits.push(delete(whole_lines(declaration)));
            edits
        };
        ctx.report_fix(
            "ReplaceWithFieldKeyword",
            declaration,
            format!("Only `{}` uses this field; the `field` keyword can replace it", property.name),
            Safety::Safe,
            edits,
        );
    }
}

/// Accessors that do nothing else; an auto-property is the better answer.
fn is_plain_wrapper<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, field: MemberRef<'a>) -> bool {
    let plain = |body: Node<'a>| {
        let e = if body.is(Kind::Block) {
            let mut inner = body.named();
            inner.next().filter(|_| inner.next().is_none()).and_then(Node::expr)
        } else {
            body.expr().or_else(|| body.first_named())
        };
        e.is_some_and(|e| {
            let read = own_member(ctx, e) == Some(field);
            let write = e.is(Kind::AssignmentExpression)
                && e.op() == "="
                && e.left().and_then(|l| own_member(ctx, l)) == Some(field)
                && e.right().is_some_and(|r| r.text() == "value");
            read || write
        })
    };
    let accessors: Vec<Node<'a>> = node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).collect();
    if accessors.is_empty() {
        return node.find(Kind::ArrowExpressionClause).is_some_and(plain);
    }
    accessors.iter().all(|a| a.body().or_else(|| a.find(Kind::ArrowExpressionClause)).is_some_and(plain))
}

fn explicit_access<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let holder = if node.is(Kind::VariableDeclarator) {
        let Some(h) = node.parent().and_then(Node::parent).filter(|h| h.is_any(&[Kind::FieldDeclaration, Kind::EventFieldDeclaration])) else { return };
        h
    } else {
        node
    };
    let Some(m) = ctx.model.member_at(node) else { return };
    let exempt = m.container.is_interface()
        || m.explicit_interface.is_some()
        || m.kind == MemberKind::StaticConstructor
        || holder.ancestor(Kind::ExtensionDeclaration).is_some();
    if exempt || holder.modifiers().any(|x| matches!(x.text(), "public" | "private" | "protected" | "internal" | "partial")) {
        return;
    }
    let first = holder.modifiers().next().or_else(|| holder.children().find(|c| !c.is(Kind::AttributeList))).unwrap_or(holder);
    if let Some(name) = node.name().or_else(|| node.find(Kind::This)) {
        ctx.report_fix(
            "ArrangeTypeMemberModifiers",
            name,
            format!("Say that `{}` is private", name.text()),
            Safety::Safe,
            vec![insert(first.start(), "private ")],
        );
    }
}

fn is_hash_code_combiner<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, m: MemberRef<'a>) -> bool {
    if !m.is_override() || !m.ty.is(Special::Int32) || node.find(Kind::ArrowExpressionClause).is_some() {
        return false;
    }
    let Some(body) = node.body().filter(|b| b.is(Kind::Block)) else { return false };
    let statements: Vec<Node<'a>> = body.named().collect();
    let [first, last] = match statements.as_slice() {
        [first, .., last] => [*first, *last],
        _ => return false,
    };
    let Some(decl) = first.find(Kind::VariableDeclaration).and_then(|d| d.find(Kind::VariableDeclarator)) else { return false };
    let Some(init) = decl.child(Field::Value).filter(|v| ctx.model.constant(*v).is_some()) else { return false };
    let _ = init;
    let Some(hash) = decl.name() else { return false };
    let Some(ret) = last.expr().filter(|_| last.is(Kind::ReturnStatement)) else { return false };
    if !ret.is(Kind::Identifier) || ret.text() != hash.text() {
        return false;
    }
    let middle = &statements[1..statements.len() - 1];
    if middle.is_empty() {
        return false;
    }
    middle.iter().all(|s| {
        let Some(a) = s.expr().filter(|e| s.is(Kind::ExpressionStatement) && e.is(Kind::AssignmentExpression) && e.op() == "=") else { return false };
        let (Some(l), Some(r)) = (a.left(), a.right()) else { return false };
        if l.text() != hash.text() || !r.is(Kind::BinaryExpression) || r.op() != "+" {
            return false;
        }
        let (Some(m), Some(g)) = (r.left(), r.right()) else { return false };
        let scaled = m.is(Kind::BinaryExpression)
            && m.op() == "*"
            && m.left().is_some_and(|x| x.is(Kind::Identifier) && x.text() == hash.text())
            && ctx.model.constant(m.right().unwrap_or(m)).is_some();
        let hashed =
            g.is(Kind::InvocationExpression) && g.expr().is_some_and(|e| e.name().is_some_and(|n| n.text() == "GetHashCode")) || g.is(Kind::Identifier);
        scaled && hashed
    })
}

fn foreach_cast<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(source), Some(variable)) = (node.expr(), node.name().and_then(|n| ctx.model.declared(n).or_else(|| ctx.model.declared(node)))) else {
        return;
    };
    let collection = ctx.model.ty(source);
    let element = collection
        .element()
        .or_else(|| ctx.project.implements(collection, "System.Collections.Generic", "IEnumerable", 1).and_then(|t| t.args().first().copied()));
    let Some(element) = element.filter(|e| e.is_known() && !e.has_error()) else { return };
    let target = variable.ty;
    if !target.is_known() || target.has_error() || element.same(target) || target.is_type_param() || element.is_type_param() {
        return;
    }
    let implicit = ctx.project.implicit(element, None, target).is_some();
    let explicit = ctx.project.explicit(element, None, target);
    if !implicit && explicit {
        if let Some(ty) = node.ty() {
            let message = format!("`foreach` converts `{}` to `{}`; add an explicit cast", element.display(), target.display());
            let cast = element.is_reference_type() && !ty.is(Kind::ImplicitType) && explicit;
            let imported = cslint_rules_base::edits::type_name(ctx, node, "System.Linq", "Enumerable") == "Enumerable";
            let edits =
                if cast && imported { vec![replace(source, format!("{}.Cast<{}>()", cslint_rules_base::edits::receiver(source), ty.text()))] } else { vec![] };
            ctx.report_fix("IDE0220", node.start()..ty.end(), message.clone(), Safety::Safe, edits);
            // ReSharper keeps quiet about `object`, interfaces and numbers.
            let class = |t: Ty<'a>| t.def().is_some_and(|d| d.is_class()) && !t.is_object();
            if class(element) && class(target) {
                ctx.report("PossibleInvalidCastExceptionInForeachLoop", ty, message);
            }
        }
    }
}

fn equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_override() && !m.container.is_struct()) else { return };
    let base_call = |name: &str| {
        node.walk().find(|n| {
            n.is(Kind::MemberAccessExpression)
                && n.expr().is_some_and(|e| e.is(Kind::Base))
                && ctx.model.member(*n).is_some_and(|b| b.name == name && b.container.special == cslint_lint::semantic::symbol::Special::Object)
        })
    };
    if m.name == "Equals" && m.params.len() == 1 {
        if let Some(call) = base_call("Equals") {
            ctx.report("BaseObjectEqualsIsObjectEquals", call, "`object.Equals` compares references");
        }
    }
    if m.name != "GetHashCode" || !m.params.is_empty() {
        return;
    }
    if is_hash_code_combiner(ctx, node, m) {
        if let Some(name) = node.name() {
            let edits = (|| {
                let body = node.body()?;
                let statements: Vec<Node<'a>> = body.named().collect();
                let mut values = Vec::new();
                for s in &statements[1..statements.len() - 1] {
                    let r = s.expr()?.right()?;
                    let g = r.right()?;
                    let value = if g.is(Kind::InvocationExpression) { g.expr()?.expr()?.text().to_string() } else { g.text().to_string() };
                    values.push(value);
                }
                if values.is_empty() || values.len() > 8 {
                    return None;
                }
                let helper = cslint_rules_base::edits::type_name(ctx, node, "System", "HashCode");
                let indent = ctx.file.indent_at(node.start());
                let step = if indent.starts_with('\t') { "\t" } else { "    " };
                let nl = ctx.file.newline();
                Some(vec![replace(body, format!("{{{nl}{indent}{step}return {helper}.Combine({});{nl}{indent}}}", values.join(", ")))])
            })()
            .unwrap_or_default();
            ctx.report_fix("IDE0070", name, "Hash code combining can use `HashCode.Combine`", Safety::Suggestion, edits);
        }
    }
    if let Some(name) = base_call("GetHashCode").and_then(Node::name) {
        ctx.report("BaseObjectGetHashCodeCallInGetHashCode", name, "`object.GetHashCode` is different for every instance");
    }
    let mut found = Vec::new();
    for (n, i) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier) && node.contains(*n)) {
        let Sym::Member(u) = i.sym else { continue };
        let own = own_member(ctx, access_expression(n)) == Some(u) && !u.is_static();
        let mutable = match u.kind {
            MemberKind::Field => !u.flags.any(Flags::READONLY | Flags::CONST),
            MemberKind::Property => u.setter.is_some_and(|s| !s.init),
            _ => false,
        };
        if own && mutable && u.is_source() {
            found.push((n, u));
        }
    }
    for (n, u) in found {
        let edits = if u.kind == MemberKind::Field && u.access == cslint_lint::semantic::symbol::Access::Private {
            let decl = u.decl.and_then(|d| d.parent()?.parent()).filter(|d| d.is(Kind::FieldDeclaration) && std::ptr::eq(d.file(), ctx.file));
            let written = ctx.model.nodes().any(|(x, i)| {
                i.sym == Sym::Member(u)
                    && x.is(Kind::Identifier)
                    && access_of(x) != Use::Read
                    && !x.ancestors().find(|a| a.kind().is_member_declaration()).is_some_and(|m| m.is(Kind::ConstructorDeclaration))
            });
            match decl.filter(|_| !written) {
                Some(d) if !d.has_modifier("readonly") => {
                    d.find(Kind::VariableDeclaration).and_then(|v| v.ty()).map(|t| vec![insert(t.start(), "readonly ")]).unwrap_or_default()
                }
                _ => vec![],
            }
        } else {
            vec![]
        };
        ctx.report_fix("NonReadonlyMemberInGetHashCode", n, format!("The hash code changes when `{}` does", u.name), Safety::Suggestion, edits);
    }
}

fn virtual_call<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.enclosing_type(node).filter(|t| t.kind == TypeKind::Class && !t.is_sealed()) else { return };
    let mut found = Vec::new();
    for n in node.walk_same_function().filter(|n| n.is_any(&[Kind::Identifier, Kind::GenericName])) {
        let whole = access_expression(n);
        let own = whole == n || whole.expr().is_some_and(|e| e.is(Kind::This));
        let initializer =
            n.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.parent_kind() == Kind::InitializerExpression && n.field() == Field::Left);
        if let Some(m) =
            ctx.model.member(n).filter(|m| own && !initializer && m.is_overridable() && ctx.project.derives_from(t.self_ty(), m.container.self_ty()))
        {
            let named = whole.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(whole)) || m.is_property();
            if named {
                found.push((n, m));
            }
        }
    }
    for (n, m) in found {
        let message = format!("An override of `{}` would run before its own constructor", m.name);
        let edits = (|| {
            if m.is_override() || m.explicit_interface.is_some() {
                return None;
            }
            let decl = m.decl.filter(|d| std::ptr::eq(d.file(), ctx.file))?;
            let virt = decl.modifiers().find(|x| x.text() == "virtual")?;
            let derived = ctx
                .project
                .types
                .get()
                .into_iter()
                .flatten()
                .any(|other| other.self_ty() != t.self_ty() && ctx.project.base_chain(other.self_ty()).any(|b| b.def() == Some(t)));
            if derived {
                return None;
            }
            Some(vec![cslint_rules_base::edits::without_word(virt)])
        })()
        .unwrap_or_default();
        ctx.report_fix("VirtualMemberCallInConstructor", n, message.clone(), Safety::Suggestion, edits);
        // Roslyn skips calls that already bind to an override in this type.
        if !m.is_override() && !m.is_property() {
            ctx.report("CA2214", n, message);
        }
    }
}

fn ignored_value<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(keyword), Some(body)) = (node.name(), node.body().or_else(|| node.find(Kind::ArrowExpressionClause))) else { return };
    let Some(owner) = node.parent().and_then(Node::parent) else { return };
    if keyword.text() == "get" || ctx.model.member_at(owner).is_none_or(|m| ctx.project.is_contract(m)) {
        return;
    }
    let throws = body.walk().any(|n| n.is_any(&[Kind::ThrowStatement, Kind::ThrowExpression]));
    if !throws && !body.walk().any(|n| n.is(Kind::Identifier) && n.text() == "value") {
        let edits = (|| {
            if !owner.is(Kind::EventDeclaration) || ctx.model.enclosing_type(owner).is_some_and(|t| t.is_interface()) {
                return None;
            }
            let list = owner.child(Field::Accessors)?;
            let accessors: Vec<Node<'a>> = list.find_all(Kind::AccessorDeclaration).collect();
            if accessors.len() != 2 {
                return None;
            }
            let empty = |a: &Node<'a>| {
                a.find(Kind::ArrowExpressionClause).is_none() && a.body().is_some_and(|b| b.is(Kind::Block) && b.first_named().is_none() && !b.has_comments())
            };
            if !accessors.iter().all(empty) {
                return None;
            }
            let prefix = ctx.file.slice(owner.start()..list.start()).trim_end();
            Some(vec![replace(owner, format!("{prefix};"))])
        })()
        .unwrap_or_default();
        ctx.report_fix("ValueParameterNotUsed", keyword, "The accessor ignores `value`", Safety::Suggestion, edits);
    }
}

fn hidden_members<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut found = Vec::new();
    for l in ctx.model.locals() {
        let id = match l.kind {
            LocalKind::Value | LocalKind::BackingField | LocalKind::Range => continue,
            _ if l.is_parameter() => "ParameterHidesMember",
            _ => "LocalVariableHidesMember",
        };
        let at = l.decl.name().unwrap_or(l.decl);
        let Some(owner) = l.function() else { continue };
        // Constructors conventionally name parameters after what they initialize.
        if !at.is(Kind::Identifier) || owner.is(Kind::ConstructorDeclaration) && l.is_parameter() || owner.kind().is_type_declaration() {
            continue;
        }
        let Some(t) = ctx.model.enclosing_type(l.decl) else { continue };
        if t.is_interface() || owner.is(Kind::MethodDeclaration) && owner.body().is_none() && !owner.has(Kind::ArrowExpressionClause) {
            continue;
        }
        let in_static = l.decl.ancestors().find(|a| a.kind().is_member_declaration()).is_some_and(|m| m.has_modifier("static"));
        let hidden = ctx.project.lookup(t.self_ty(), l.name).into_iter().find(|f| !f.member.is_method() && (f.member.is_static() || !in_static));
        if hidden.is_some() && l.decl.ancestors().any(|a| a.kind().is_member_declaration()) {
            found.push((id, at, l));
        }
    }
    for (id, at, local) in found {
        let wanted = cslint_rules_base::edits::fresh_variant(at, at.text());
        let edits = cslint_rules_base::naming::renamed(ctx, at, Sym::Local(local), &wanted);
        ctx.report_fix(id, at, format!("`{}` is also a member of this type", at.text()), Safety::Safe, edits);
    }
}

/// `[...]` can create the type and `Add` fills it.
fn is_collection_target<'a>(ctx: &Ctx<'a, '_>, ty: Ty<'a>, bare: bool) -> bool {
    let project = ctx.project;
    let Some(d) = ty.def() else { return false };
    if d.is_interface() || d.is_abstract() || d.is_value_type() {
        return false;
    }
    let element = project.implements(ty, "System.Collections.Generic", "IEnumerable", 1).and_then(|t| t.args().first().copied());
    let accepts = |to: Ty<'a>| element.is_some_and(|e| project.implicit(e, None, to).is_some());
    let adds = project.lookup(ty, "Add").iter().any(|f| f.member.params.len() == 1 && accepts(f.map(f.member.params[0].ty)));
    let creates = !bare || project.constructors(ty).iter().any(|c| c.member.params.iter().all(|p| p.is_optional()) && c.member.access == Access::Public);
    adds && creates
}

/// `[.. x]` for `x.ToList()`, where the type cannot depend on the expression.
fn spread<'a>(node: Node<'a>, parent: Node<'a>, source: Option<Node<'a>>) -> Vec<Edit> {
    let open = matches!(parent.kind(), Kind::Argument | Kind::InitializerExpression | Kind::ConditionalExpression | Kind::BinaryExpression);
    source
        .filter(|_| !open)
        .map(|s| vec![Edit { range: node.start()..s.start(), text: "[.. ".into() }, Edit { range: s.end()..node.end(), text: "]".into() }])
        .unwrap_or_default()
}

fn collection_expression<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.info.lang_version.at_least(12) || ctx.in_expression_tree(node) {
        return;
    }
    let Some((parent, target)) = node.parent().and_then(|p| Some((p, target_type(ctx, node, p)?))) else { return };
    if cslint_rules_base::netquality::is_discard_assignment(ctx, parent)
        || target.has_error()
        || !target.is_known()
        || target.def().is_some_and(|d| d.flags.has(Flags::REF_LIKE))
    {
        return;
    }
    // `x = new C(); x.P = 1;` wants an object initializer instead.
    let statement = parent.ancestors().find(|a| a.kind().is_statement()).filter(|s| s.is_any(&[Kind::LocalDeclarationStatement, Kind::ExpressionStatement]));
    let variable = parent.left().or_else(|| parent.name());
    let configures = statement
        .and_then(Node::next_named)
        .and_then(Node::expr)
        .and_then(Node::left)
        .is_some_and(|l| l.is(Kind::MemberAccessExpression) && l.expr().zip(variable).is_some_and(|(e, v)| e.same_code(v)));
    if configures && node.kind() != Kind::InvocationExpression {
        return;
    }
    let ty = ctx.model.ty(node);
    let (at, values): (std::ops::Range<u32>, Option<Node<'a>>) = match node.kind() {
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => {
            let initializer = node.find(Kind::InitializerExpression);
            let object = initializer.is_some_and(|i| i.named().any(|e| e.is(Kind::AssignmentExpression) || e.is(Kind::InitializerExpression)));
            if !ty.same(target) || object || !is_collection_target(ctx, ty, node.args().next().is_none()) || !understands_arguments(ctx, node, ty) {
                // ReSharper also suggests a collection expression for constructors of other enumerable
                // types. The compiler rejects many of those, so report without a fix.
                let enumerable = ctx.project.implements(ty, "System.Collections.Generic", "IEnumerable", 1).is_some();
                let def = ty.def();
                let primary = def.and_then(|d| d.decls.get()).and_then(|d| d.first()).is_some_and(|n| n.child(Field::Parameters).is_some());
                let special_add = def.is_some_and(|d| {
                    let members = d.members();
                    !members.named("Enqueue").is_empty()
                        || !members.named("Push").is_empty()
                        || !members.named("TryAdd").is_empty()
                        || members.named("Add").iter().any(|m| m.params.len() != 1)
                });
                if ty.same(target) && !object && enumerable && !ty.is(Special::String) && node.args().next().is_some() && !primary && !special_add {
                    ctx.report("UseCollectionExpression", node.first_leaf().range(), "A collection expression says the same");
                }
                return;
            }
            (node.first_leaf().range(), initializer)
        }
        Kind::ArrayCreationExpression | Kind::ImplicitArrayCreationExpression => {
            let initializer = node.find(Kind::InitializerExpression);
            let empty = node.is(Kind::ArrayCreationExpression) && node.descendants().any(|n| n.is(Kind::ArrayRankSpecifier) && n.text() == "[0]");
            let nested = initializer.is_some_and(|i| i.named().any(|e| e.is_any(&[Kind::ArrayCreationExpression, Kind::InitializerExpression])));
            if initializer.is_none() && !empty || nested || !accepts_array(ctx, ty, target) {
                return;
            }
            let end = initializer.and_then(Node::prev_leaf).map_or(node.end(), Node::end);
            (node.start()..end, initializer)
        }
        Kind::InitializerExpression => {
            // `int[] a = { 1 };`
            if target.element().is_none() || node.named().any(|e| e.is(Kind::InitializerExpression)) {
                return;
            }
            (node.first_leaf().range(), Some(node))
        }
        _ => {
            let Some(callee) = node.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return };
            let (Some(name), Some(m)) = (callee.name(), ctx.model.call(node)) else { return };
            let range = name.start()..node.end();
            let of = |ns: &str, t: &str| m.container.is_named(ns, t);
            if m.name == "Empty" && (of("System", "Array") || of("System.Linq", "Enumerable")) && accepts_array(ctx, ty, target) {
                (range, None)
            } else if matches!(m.name, "ToList" | "ToArray")
                && (of("System.Linq", "Enumerable")
                    || of("System", "ReadOnlySpan")
                    || of("System", "Span")
                    || of("System", "MemoryExtensions")
                    || m.container.namespace.starts_with("System.Collections"))
                && accepts_array(ctx, ty, target)
                && node.args().next().is_none()
            {
                // An interface gets a type of the compiler's choice.
                let safety = if ty.bare(ctx.project.world).same(target.bare(ctx.project.world)) { Safety::Safe } else { Safety::Suggestion };
                let edits = spread(node, parent, callee.expr());
                if of("System.Linq", "Enumerable") {
                    ctx.report_fix("IDE0305", range.clone(), "Collection initialization can be simplified", safety, edits.clone());
                }
                ctx.report_fix("UseCollectionExpression", range, "A collection expression says the same", safety, edits);
                return;
            } else if m.name == "Create" && of("System.Collections.Immutable", "ImmutableArray") && node.args().next().is_some() {
                let (first, last) = (node.args().next().map_or(node.end(), Node::start), node.args().last().map_or(node.end(), Node::end));
                let several = node.args().count() > 1 && !matches!(parent.kind(), Kind::Argument | Kind::ConditionalExpression | Kind::BinaryExpression);
                let edits = if several {
                    vec![Edit { range: node.start()..first, text: "[".into() }, Edit { range: last..node.end(), text: "]".into() }]
                } else {
                    vec![]
                };
                ctx.report_fix("IDE0303", range.clone(), "Collection initialization can be simplified", Safety::Safe, edits.clone());
                ctx.report_fix("UseCollectionExpression", name, "A collection expression says the same", Safety::Safe, edits);
                return;
            } else if m.name == "ToImmutableArray" && m.container.namespace == "System.Collections.Immutable" && node.args().next().is_none() {
                ctx.report_fix("UseCollectionExpression", range, "A collection expression says the same", Safety::Safe, spread(node, parent, callee.expr()));
                return;
            } else {
                return;
            }
        }
    };
    // Overloads could resolve differently for an argument, and custom collections may do more in `Add`.
    let library = target.element().is_some() || target.def().is_some_and(|d| d.namespace.starts_with("System.Collections"));
    let plain = node.args().next().is_none() || node.is(Kind::InvocationExpression);
    let mut edits = Vec::new();
    if library && plain && !matches!(parent.kind(), Kind::Argument | Kind::InitializerExpression | Kind::ConditionalExpression | Kind::BinaryExpression) {
        let inner = values.map_or("", |v| ctx.file.slice(v.first_leaf().end()..v.last_leaf().start()).trim());
        match values.filter(|_| inner.contains(['\n', '/'])) {
            // Only the braces change, so that layout and comments stay.
            Some(v) => {
                edits.push(cslint_lint::Edit { range: node.start()..v.first_leaf().end(), text: "[".into() });
                edits.push(replace(v.last_leaf(), "]"));
            }
            None => edits.push(replace(node, format!("[{inner}]"))),
        }
        // The declared type now decides what is created.
        if let Some(t) = parent.parent().filter(|_| parent.is(Kind::VariableDeclarator)).and_then(Node::ty) {
            edits.push(replace(t, t.text()));
        }
    }
    ctx.report_fix("UseCollectionExpression", at.clone(), "A collection expression says the same", Safety::Safe, edits.clone());
    let copied = node.args().count() == 1
        && node.args().filter_map(Node::expr).next().is_some_and(|a| {
            let t = ctx.model.ty(a);
            t.element().is_some() || ctx.project.implements(t, "System.Collections.Generic", "IEnumerable", 1).is_some()
        });
    if matches!(node.kind(), Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression)
        && copied
        && ty.def().is_some_and(|d| d.namespace.starts_with("System.Collections"))
    {
        ctx.report_fix(
            "IDE0306",
            at,
            "Collection initialization can be simplified",
            Safety::Safe,
            if values.is_none() { spread(node, parent, node.args().next().and_then(Node::expr)) } else { vec![] },
        );
    }
}

/// Capacity, comparer and source sequence have a collection expression form.
fn understands_arguments<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, ty: Ty<'a>) -> bool {
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).collect();
    match args[..] {
        [] => true,
        [a] => {
            let given = ctx.model.ty(a);
            let sequence = ctx.project.implements(given, "System.Collections.Generic", "IEnumerable", 1).is_some();
            sequence || ctx.project.info.lang_version.at_least(15) && !ty.has_error()
        }
        _ => ctx.project.info.lang_version.at_least(15),
    }
}

fn accepts_array<'a>(ctx: &Ctx<'a, '_>, from: Ty<'a>, to: Ty<'a>) -> bool {
    from.bare(ctx.project.world).same(to.bare(ctx.project.world))
        || to.def().is_some_and(|d| {
            d.namespace == "System.Collections.Generic" && matches!(d.name, "IEnumerable" | "IReadOnlyList" | "IReadOnlyCollection" | "IList" | "ICollection")
        }) && ctx.project.implicit_reference(from, to)
}

/// The type the context gives the expression, or `None` where `[]` would have nothing to go by.
fn target_type<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, parent: Node<'a>) -> Option<Ty<'a>> {
    match parent.kind() {
        Kind::VariableDeclarator => parent.parent()?.ty().filter(|t| !t.is(Kind::ImplicitType) && t.text() != "var").map(|t| ctx.model.ty(t)),
        Kind::AssignmentExpression if node.field() == Field::Right && matches!(parent.op(), "=" | "??=") => {
            let object_initializer = node.is(Kind::InitializerExpression);
            parent.left().filter(|_| !object_initializer).map(|l| ctx.model.ty(l))
        }
        Kind::PropertyDeclaration => Some(ctx.model.converted(node)),
        Kind::ReturnStatement | Kind::ArrowExpressionClause | Kind::YieldStatement => {
            // A lambda's result has no declared type for a collection expression to use.
            let function =
                node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration() || a.is(Kind::LocalFunctionStatement))?;
            (!function.kind().is_lambda() && !function.is(Kind::AnonymousMethodExpression)).then(|| ctx.model.converted(node))
        }
        Kind::Argument if parent.parent().is_some_and(|l| l.parent_kind() != Kind::ElementAccessExpression && !l.is(Kind::TupleExpression)) => {
            // Inferred type arguments depend on the argument's own type.
            let call = parent.parent()?.parent()?;
            let generic = ctx.model.call(call).is_none_or(|m| !m.type_params.is_empty());
            (!generic).then(|| ctx.model.converted(node))
        }
        Kind::ConditionalExpression if node.field() != Field::Condition => Some(ctx.model.converted(node)),
        Kind::BinaryExpression if parent.op() == "??" && node.field() == Field::Right => Some(ctx.model.converted(node)),
        Kind::InitializerExpression => {
            let outer = parent.parent()?;
            outer.is(Kind::ArrayCreationExpression).then(|| ctx.model.ty(outer).element()).flatten()
        }
        _ => None,
    }
}

fn array_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(initializer), Some(element)) = (node.find(Kind::InitializerExpression), ctx.model.ty(node).element()) else { return };
    let values: Vec<Node<'a>> = initializer.named().collect();
    // Naming tuple elements is worth something.
    if matches!(element.kind, cslint_lint::semantic::ty::TyKind::Tuple(_, names) if names.iter().any(Option::is_some)) {
        return;
    }
    let Some(ty) = node.ty().and_then(|t| if t.is(Kind::ArrayType) { t.ty().or_else(|| t.first_named()) } else { Some(t) }) else { return };
    if values.is_empty() || values.iter().any(|v| v.is(Kind::InitializerExpression)) || !common_type(ctx, &values).is_some_and(|t| t.same(element)) {
        return;
    }
    // Only the innermost element type of a one-dimensional array can go.
    let ranks: Vec<Node<'a>> = node.ty().into_iter().flat_map(|t| t.find_all(Kind::ArrayRankSpecifier)).collect();
    let edits = match ranks[..] {
        // `new[]` takes its length from the elements.
        [rank] => std::iter::once(ty).chain(rank.first_named()).map(|n| delete(n.range())).collect(),
        _ => vec![],
    };
    let end = ranks.last().map_or(ty.end(), |r| r.start());
    ctx.report_fix("RedundantExplicitArrayCreation", ty.start()..end, "The elements already give the array this type", Safety::Safe, edits);
}

fn member_names<'a>(node: Node<'a>) -> Vec<&'a str> {
    let names: Vec<&str> = node
        .descendants()
        .filter(|m| m.is(Kind::AnonymousObjectMember) && m.ancestor(Kind::AnonymousObjectCreationExpression) == Some(node))
        .filter_map(|m| m.name().or_else(|| m.expr().map(|e| if e.is(Kind::MemberAccessExpression) { e.name().unwrap_or(e) } else { e })))
        .map(Node::text)
        .collect();
    names
}

fn similar_anonymous<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(owner) = node.ancestors().find(|a| a.kind().is_member_declaration()) else { return };
    let names = member_names(node);
    let reordered = |other: Vec<&str>| other.len() == names.len() && other != names && other.iter().all(|n| names.contains(n));
    let similar = owner.walk().any(|n| n.is(Kind::AnonymousObjectCreationExpression) && n != node && reordered(member_names(n)));
    if similar && !names.is_empty() {
        let members: Vec<(String, String)> = node
            .descendants()
            .filter(|m| m.is(Kind::AnonymousObjectMember) && m.ancestor(Kind::AnonymousObjectCreationExpression) == Some(node))
            .filter_map(|m| {
                let name = m.name().or_else(|| m.expr().map(|e| if e.is(Kind::MemberAccessExpression) { e.name().unwrap_or(e) } else { e }))?;
                Some((name.text().to_string(), m.text().to_string()))
            })
            .collect();
        let mut sorted = members.clone();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        let edits = (|| {
            if sorted.iter().map(|m| &m.0).eq(members.iter().map(|m| &m.0)) {
                return None;
            }
            let text = node.text();
            let open = text.find('{')?;
            let close = text.rfind('}')?;
            let joined = sorted.iter().map(|m| m.1.as_str()).collect::<Vec<_>>().join(", ");
            Some(vec![replace(node, format!("{} {joined} {}", &text[..=open], &text[close..]))])
        })()
        .unwrap_or_default();
        ctx.report_fix(
            "SimilarAnonymousTypeNearby",
            node.first_leaf(),
            "Another anonymous type here has the same members in another order",
            Safety::Suggestion,
            edits,
        );
    }
}

/// The expression without the `!` and the parentheses around it: `ref x!`.
fn passed<'a>(node: Node<'a>) -> Node<'a> {
    let whole = node.outer_paren();
    whole.parent().filter(|p| p.is(Kind::PostfixUnaryExpression) && p.op() == "!").map_or(whole, passed)
}

fn temporary<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (value, name) = if node.is(Kind::DeclarationPattern) {
        // `x is string s` on a string only renames it.
        let Some(value) = node.parent().filter(|p| p.is(Kind::IsPatternExpression)).and_then(Node::expr) else { return };
        let same = node.ty().is_some_and(|t| ctx.model.ty(t).same(ctx.model.ty(value)));
        (same.then_some(value), node.child(Field::Designation).or_else(|| node.name()))
    } else {
        let local = node.parent().is_some_and(|d| d.parent_kind() == Kind::LocalDeclarationStatement && d.find_all(Kind::VariableDeclarator).count() == 1);
        (node.child(Field::Value).filter(|_| local), node.name())
    };
    let (Some(value), Some(name)) = (value.filter(|v| v.is(Kind::Identifier)), name) else { return };
    let (Some(local), Some(source)) = (ctx.model.declared(node).or_else(|| ctx.model.declared(name)), ctx.model.local(value)) else { return };
    if !local.ty.same(source.ty) || matches!(source.kind, LocalKind::BackingField | LocalKind::Value) || local.flags.any(Flags::REF) {
        return;
    }
    // `using var x = y;` also disposes it.
    if node.parent().and_then(Node::parent).is_some_and(|s| s.is(Kind::LocalDeclarationStatement) && s.has(Kind::KwUsing)) {
        return;
    }
    // The original may change through another name.
    if source.flags.any(Flags::REF | Flags::OUT | Flags::IN | Flags::REF_READONLY) {
        return;
    }
    let mut used = false;
    for (n, i) in ctx.model.nodes().filter(|(n, _)| n.is(Kind::Identifier) && *n != name) {
        let Sym::Local(l) = i.sym else { continue };
        if l == local || l == source {
            used |= l == local;
            if changed_in_place(ctx, n) {
                return;
            }
            let captured = n.ancestors().take_while(|a| !a.contains(l.decl)).any(|a| a.kind().is_lambda());
            let member_written =
                n.parent().is_some_and(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(n) && access_of(p) != Use::Read && l.ty.is_value_type());
            // The step of a loop runs after the copy is out of scope.
            let steps = l == source
                && n.ancestors().any(|a| {
                    a.field() == Field::Update && a.parent().is_some_and(|f| f.is(Kind::ForStatement) && f.body().is_some_and(|b| b.contains(local.decl)))
                });
            // Passing by reference needs a variable of its own.
            let by_reference = l == local && passed(n).parent().is_some_and(|p| p.is(Kind::Argument) && p.modifiers().any(|m| m.text() != "in"));
            if by_reference || access_of(n) != Use::Read && !steps || member_written || captured && l == local {
                return;
            }
        }
    }
    if used {
        let edits = if node.is(Kind::DeclarationPattern) {
            vec![]
        } else if let Some(statement) = node.parent().and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement)) {
            let mut edits: Vec<Edit> = ctx
                .model
                .nodes()
                .filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && *n != name)
                .map(|(n, _)| replace(n, value.text()))
                .collect();
            edits.push(delete(whole_lines(statement)));
            edits
        } else {
            vec![]
        };
        ctx.report_fix("InlineTemporaryVariable", name, format!("`{}` only repeats `{}`", name.text(), value.text()), Safety::Safe, edits);
    }
}

fn in_async<'a>(node: Node<'a>) -> bool {
    node.ancestors()
        .find(|a| {
            a.is_any(&[Kind::MethodDeclaration, Kind::LocalFunctionStatement, Kind::LambdaExpression, Kind::AnonymousMethodExpression])
                || a.kind().is_member_declaration()
        })
        .is_some_and(|f| f.has_modifier("async"))
}

fn async_overload<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| !m.name.ends_with("Async") && in_async(node)) else { return };
    let (Some(callee), false) = (node.expr(), node.ancestors().any(|a| a.is(Kind::LockStatement))) else { return };
    let name = if callee.is(Kind::MemberAccessExpression) { callee.name().unwrap_or(callee) } else { callee };
    let task = |t: Ty<'a>| t.def().is_some_and(|d| d.namespace == "System.Threading.Tasks" && matches!(d.name, "Task" | "ValueTask"));
    if task(m.ty) {
        return;
    }
    // Waiting for a task, in all its forms. The analyzer does not know the newer span overload.
    let spans = m.name == "WaitAll"
        && ctx.project.lookup(m.container.self_ty(), m.name).iter().any(|f| f.member.params.iter().any(|p| p.ty.is_named("System", "ReadOnlySpan", 1)));
    let blocks = match (m.container.namespace, m.container.name, m.container.arity) {
        ("System.Threading.Tasks", "Task", _) => {
            m.name == "Wait" && m.params.is_empty() || matches!(m.name, "WaitAll" | "WaitAny") && m.params.len() == 1 && !spans
        }
        ("System.Runtime.CompilerServices", "TaskAwaiter" | "ValueTaskAwaiter", 0) => m.name == "GetResult",
        _ => false,
    };
    if blocks {
        ctx.report("CA1849", node, format!("`{}` blocks; await the task", m.name));
        return;
    }
    // Entity Framework only needs the asynchronous form for special value generators.
    if m.container.namespace == "Microsoft.EntityFrameworkCore" && m.name.starts_with("Add") {
        return;
    }
    let candidates = ctx.project.lookup(m.container.self_ty(), &format!("{}Async", m.name));
    let same_result = |o: MemberRef<'a>| {
        task(o.ty) && if m.ty.is_void() { o.ty.args().is_empty() } else { o.ty.args().first().is_some_and(|a| a.same(m.ty)) || !m.type_params.is_empty() }
    };
    let token = |t: Ty<'a>| t.is_named("System.Threading", "CancellationToken", 0);
    let (mut plain, mut cancellable) = (false, false);
    // `TextWriter.WriteLine(object)` has no `object` async overload, but the
    // analyzer still directs async callers to `WriteLineAsync`.
    if m.container.is_named("System.IO", "TextWriter")
        && m.name == "WriteLine"
        && m.params.len() == 1
        && m.params[0].ty.special() == cslint_lint::semantic::symbol::Special::Object
        && candidates.iter().any(|o| o.member.name == "WriteLineAsync")
    {
        plain = true;
    }
    for o in candidates.iter().map(|f| f.member).filter(|o| o.is_static() == m.is_static() && same_result(o)) {
        let prefix = o.params.len() >= m.params.len()
            && m.params
                .iter()
                .zip(o.params)
                .all(|(a, b)| a.ty.same(b.ty) || o.params.len() > m.params.len() && ctx.project.implicit(a.ty, None, b.ty).is_some());
        match o.params.get(m.params.len()..) {
            Some([]) if prefix => plain = true,
            Some([p]) if prefix && token(p.ty) => {
                cancellable = true;
                plain |= p.is_optional() && m.params.iter().zip(o.params).all(|(a, b)| a.ty.same(b.ty));
            }
            _ => {}
        }
    }
    let available = ctx.model.locals().find(|l| token(l.ty) && l.function().is_some_and(|f| f.contains(node)) && l.decl.start() < node.start());
    let exact = |extra: usize| {
        candidates.iter().map(|f| f.member).any(|o| {
            let rest = o.params.get(m.params.len()..);
            same_result(o)
                && m.params.iter().zip(o.params).all(|(a, b)| a.ty.same(b.ty))
                && rest.is_some_and(|r| if extra == 1 { matches!(r, [p] if token(p.ty)) } else { r.iter().all(|p| p.is_optional()) })
        })
    };
    if let (true, Some(token)) = (cancellable, available) {
        let edits = if exact(1) && node.args().count() == m.params.len() { awaited(ctx, node, name, Some(token.name)) } else { vec![] };
        let message = format!("`{}Async` does not block and can be canceled", m.name);
        ctx.report_fix("MethodHasAsyncOverloadWithCancellation", name, message, Safety::Suggestion, edits.clone());
        ctx.report_fix("CA1849", node, format!("Await `{}Async` in an async method", m.name), Safety::Suggestion, edits);
    } else if plain {
        let edits = if exact(0) { awaited(ctx, node, name, None) } else { vec![] };
        ctx.report_fix("CA1849", node, format!("Await `{}Async` in an async method", m.name), Safety::Suggestion, edits.clone());
        ctx.report_fix("MethodHasAsyncOverload", name, format!("`{}Async` does not block", m.name), Safety::Suggestion, edits);
    }
}

/// `await x.FAsync(…)` for `x.F(…)`, where `await` is allowed.
fn awaited<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, name: Node<'a>, token: Option<&str>) -> Vec<Edit> {
    let conditional = node.expr().is_some_and(|c| c.walk().any(|n| n.is(Kind::MemberBindingExpression)));
    let forbidden = node.ancestors().any(|a| a.is_any(&[Kind::CatchFilterClause, Kind::QueryExpression, Kind::UnsafeStatement, Kind::FixedStatement]));
    // Spans cannot live across an `await`.
    let spans = ctx.model.locals().any(|l| l.ty.def().is_some_and(|d| d.flags.has(Flags::REF_LIKE)) && l.function().is_some_and(|f| f.contains(node)));
    if conditional || forbidden || spans {
        return vec![];
    }
    let close = node.last_leaf().start();
    let mut edits = vec![insert(name.first_leaf().end(), "Async")];
    if let Some(t) = token {
        edits.push(insert(close, if node.args().next().is_some() { format!(", {t}") } else { t.to_string() }));
    }
    let continued = node.parent().is_some_and(|p| {
        p.is_any(&[
            Kind::MemberAccessExpression,
            Kind::ElementAccessExpression,
            Kind::InvocationExpression,
            Kind::ConditionalAccessExpression,
            Kind::PostfixUnaryExpression,
        ]) && p.first_leaf() == node.first_leaf()
    });
    edits.push(insert(node.start(), if continued { "(await " } else { "await " }));
    if continued {
        edits.push(insert(node.end(), ")"));
    }
    edits
}

fn await_using<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(keyword) = node.find(Kind::KwUsing).filter(|_| !node.has(Kind::KwAwait) && in_async(node)) else { return };
    let declaration = node.find(Kind::VariableDeclaration);
    let value = declaration.and_then(|d| d.find(Kind::VariableDeclarator)).and_then(|d| d.child(Field::Value)).or_else(|| node.expr());
    let ty = value.map(|v| ctx.model.ty(v));
    // Disposing a `MemoryStream` never blocks.
    if ty.is_some_and(|t| !t.has_error() && !t.is_named("System.IO", "MemoryStream", 0) && ctx.project.implements(t, "System", "IAsyncDisposable", 0).is_some())
    {
        ctx.report_fix("UseAwaitUsing", keyword, "The resource can be disposed without blocking", Safety::Suggestion, vec![insert(keyword.start(), "await ")]);
    }
}

/// Type arguments that inference would find again, judged by parameters of exactly type `T`.
fn type_arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(list), whole) = (node.find(Kind::TypeArgumentList), access_expression(node)) else { return };
    let Some(call) = whole.parent().filter(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(whole)) else { return };
    let Some(m) = ctx.model.call(call).filter(|m| !m.type_params.is_empty()) else { return };
    let given: Vec<Ty<'a>> = list.named().map(|t| ctx.model.ty(t)).collect();
    let args: Vec<Node<'a>> = call.args().collect();
    let inferred_out_var = args.iter().any(|a| {
        a.modifiers().any(|m| m.text() == "out")
            && a.expr().is_some_and(|e| {
                e.is(Kind::DeclarationExpression) && e.ty().is_some_and(|t| t.is(Kind::ImplicitType))
                    || e.is(Kind::Discard)
                    || e.is(Kind::Identifier) && e.text() == "_"
            })
    });
    let target_typed = args.iter().any(|a| {
        a.expr().is_some_and(|e| {
            e.is_any(&[
                Kind::CollectionExpression,
                Kind::LambdaExpression,
                Kind::AnonymousMethodExpression,
                Kind::ImplicitObjectCreationExpression,
                Kind::NullLiteral,
            ])
        })
    });
    if given.len() != m.type_params.len()
        || args.iter().any(|a| a.name().is_some())
        || inferred_out_var
        || target_typed
        || m.is_extension() && whole.is(Kind::MemberAccessExpression)
    {
        return;
    }
    let inferred = m.type_params.iter().zip(&given).all(|(p, g)| {
        let mut bounds = m.params.iter().zip(&args).filter(|(x, _)| x.ty.contains_param(&|q| std::ptr::eq(q, *p))).peekable();
        bounds.peek().is_some()
            && bounds.all(|(x, a)| {
                let ty = a.expr().map_or_else(|| Ty::error(ctx.project.world), |e| ctx.model.ty(e));
                let each = x.is_params() && x.ty.element().is_some_and(Ty::is_type_param);
                let expected = x.ty.substitute(ctx.project.world, &|q| std::ptr::eq(q, *p).then_some(*g));
                ty.is_known() && !ty.has_error() && ((x.ty.is_type_param() || each) && ty.same(*g) || expected.same(ty))
            })
    });
    let overloaded = ctx.project.lookup(m.container.self_ty(), m.name).len() > 1;
    if inferred && !overloaded {
        ctx.report_fix("RedundantTypeArgumentsOfMethod", list, "The arguments already determine these types", Safety::Safe, vec![delete(list.range())]);
    }
}

fn function_order<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(block), Some(name)) = (node.parent().filter(|p| p.is(Kind::Block)), node.name()) else { return };
    let jumps = block.named().any(|s| !s.is(Kind::LocalFunctionStatement) && s.start() > node.start());
    if jumps {
        let end = block.last_leaf();
        let own_line = end.prev_leaf().is_some_and(|p| p.end_line() < end.line()) && node.first_leaf().prev_leaf().is_some_and(|p| p.end_line() < node.line());
        let edits = if own_line {
            let (newline, indent) = (ctx.file.newline(), ctx.file.indent_at(node.start()));
            vec![delete(whole_lines(node)), insert(ctx.file.line_range(end.line()).start, format!("{newline}{indent}{}{newline}", node.text()))]
        } else {
            vec![]
        };
        ctx.report_fix("MoveLocalFunctionAfterJumpStatement", name, format!("`{}` reads better after the last statement", name.text()), Safety::Safe, edits);
    }
}

fn branches<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(condition), Some(then)) = (node.condition().map(Node::unparen), node.child(Field::Consequence)) else { return };
    let keyword = node.find(Kind::KwIf).unwrap_or(node);
    let list = |b: Node<'a>| -> Vec<Node<'a>> { if b.is(Kind::Block) { b.named().collect() } else { vec![b] } };
    let same = |a: &[Node<'a>], b: &[Node<'a>]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same_code(*y));
    if node.child(Field::Alternative).is_some() {
        return;
    }
    let next = node.next_named().filter(|n| n.is(Kind::IfStatement) && n.child(Field::Alternative).is_none() && node.parent_kind() == Kind::Block);
    if let Some(body) = next.and_then(|n| n.child(Field::Consequence)) {
        if cslint_rules_style::structure::never_completes(then) && list(then).len() > 1 && same(&list(then), &list(body)) {
            let second = next.and_then(Node::condition);
            let edits = node.condition().zip(second).map_or(vec![], |(a, b)| cslint_rules_base::edits::either(a, then, b, body));
            ctx.report_fix("DuplicatedSequentialIfBodies", keyword, "The next `if` does the same; combine the conditions", Safety::Safe, edits);
        }
    }
    // `if (x != value) x = value;`
    let assignment = matches!(list(then)[..], [s] if s.is(Kind::ExpressionStatement))
        .then(|| list(then)[0].expr())
        .flatten()
        .filter(|e| e.is(Kind::AssignmentExpression) && e.op() == "=");
    if let (Some(l), Some(r)) = (assignment.and_then(Node::left), assignment.and_then(Node::right)) {
        let compared = condition.is(Kind::BinaryExpression)
            && condition.op() == "!="
            && condition.left().zip(condition.right()).is_some_and(|(x, y)| x.same_code(l) && y.same_code(r) || x.same_code(r) && y.same_code(l));
        let plain = l.is(Kind::Identifier) && (ctx.model.local(l).is_some() || ctx.model.member(l).is_some_and(|m| m.is_field()));
        if compared && plain {
            let edits =
                if node.has_comments() || r.walk().any(|n| n.is(Kind::InvocationExpression)) { vec![] } else { vec![replace(node, list(then)[0].text())] };
            ctx.report_fix("RedundantCheckBeforeAssignment", condition, "Assigning the same value changes nothing", Safety::Safe, edits);
        }
    }
}
