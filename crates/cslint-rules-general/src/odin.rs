//! ReSharper Unity's Odin Inspector grouping rules.
use cslint_lint::semantic::symbol::{Attr, AttrValue, Const, MemberRef, TypeRef};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx, Safety, replace};
use rustc_hash::{FxHashMap, FxHashSet};

const TYPES: &[Kind] = &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::InterfaceDeclaration, Kind::RecordDeclaration];

pub const CHECKS: &[Check] = &[Check {
    ids: &["Odin.OdinMemberPresentInMultipleGroups", "Odin.OdinMemberWrongGroupingAttribute", "Odin.OdinUnknownGroupingPath"],
    kinds: TYPES,
    run: groups,
}];

const LAYOUT_ATTRIBUTES: &[(&str, &str)] = &[
    ("BoxGroup", "group"),
    ("ButtonGroup", "group"),
    ("HorizontalGroup", "group"),
    ("ResponsiveButtonGroup", "group"),
    ("VerticalGroup", "groupId"),
    ("FoldoutGroup", "groupName"),
    ("TabGroup", "group"),
    ("ToggleGroup", "toggleMemberName"),
    ("TitleGroup", "title"),
    ("HideIfGroup", "path"),
    ("ShowIfGroup", "path"),
];

fn layout_param<'a>(attr: &Attr<'a>) -> Option<&'static str> {
    let d = attr.ty.def()?;
    if d.namespace != "Sirenix.OdinInspector" {
        return None;
    }
    let name = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    LAYOUT_ATTRIBUTES.iter().find(|(n, _)| *n == name).map(|(_, param)| *param)
}

fn has_odin<'a>(ctx: &Ctx<'a, '_>) -> bool {
    ctx.project.namespace("Sirenix.OdinInspector").is_some()
        || LAYOUT_ATTRIBUTES.iter().any(|(name, _)| ctx.project.find_type("Sirenix.OdinInspector", &format!("{name}Attribute"), 0).is_some())
}

fn constructor_param<'a>(attr: &Attr<'a>, param: &str) -> Option<(usize, bool)> {
    let d = attr.ty.def()?;
    let positional = attr.args.len();
    let ctors: Vec<MemberRef<'a>> = d.members().named(".ctor").to_vec();
    let mut best: Option<(usize, bool)> = None;
    for ctor in ctors {
        let Some(index) = ctor.params.iter().position(|p| p.name == param) else { continue };
        let exact = ctor.params.len() == positional;
        let accepts = ctor.params.len() >= positional;
        if exact {
            return Some((index, true));
        }
        if accepts && best.is_none() {
            best = Some((index, true));
        }
    }
    best
}

fn attr_string<'a>(attr: &Attr<'a>, param: &str) -> Option<(String, bool)> {
    // Returns the string and whether it came from a positional constructor argument.
    if let Some((index, _)) = constructor_param(attr, param) {
        if let Some(value) = attr.args.get(index) {
            return match value {
                AttrValue::Const(Const::Str(s)) => Some((s.clone(), true)),
                _ => None,
            };
        }
    }
    if let Some(AttrValue::Const(Const::Str(s))) = attr.named_arg(param) {
        return Some((s.clone(), false));
    }
    None
}

fn base_group_path<'a>(attr: &Attr<'a>, param: &str) -> Option<String> {
    let d = attr.ty.def()?;
    let name = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    if let Some((value, _)) = attr_string(attr, param) {
        return Some(value);
    }
    if name == "TabGroup" {
        return Some("_DefaultTabGroup".to_string());
    }
    None
}

fn major_group_path<'a>(attr: &Attr<'a>, param: &str) -> Option<String> {
    let base = base_group_path(attr, param)?;
    let d = attr.ty.def()?;
    let name = d.name.strip_suffix("Attribute").unwrap_or(d.name);
    if name == "TabGroup" {
        let tab = attr_string(attr, "tab").map(|(s, _)| s).unwrap_or_default();
        return Some(format!("{base}/{tab}"));
    }
    Some(base)
}

fn arg_node<'a>(attr: &Attr<'a>, param: &str, positional: bool) -> Option<Node<'a>> {
    let decl = attr.decl?;
    let args: Vec<Node<'a>> = decl.args().collect();
    if positional {
        let index = constructor_param(attr, param)?.0;
        let arg = args.iter().filter(|a| a.name().is_none()).nth(index)?;
        arg.expr()
    } else {
        let arg = args.iter().find(|a| a.name().is_some_and(|n| n.text() == param))?;
        arg.expr()
    }
}

fn attr_value_node<'a>(attr: &Attr<'a>, param: &str) -> Option<Node<'a>> {
    let (_, positional) = attr_string(attr, param)?;
    arg_node(attr, param, positional)
}

fn attr_name_node<'a>(attr: &Attr<'a>) -> Option<Node<'a>> {
    let decl = attr.decl?;
    decl.name().or(Some(decl))
}

struct Member<'a> {
    key: Node<'a>,
    name: Node<'a>,
    attrs: Vec<&'a Attr<'a>>,
}

fn member_name<'a>(node: Node<'a>) -> Option<Node<'a>> {
    if let Some(n) = node.name() {
        return Some(n);
    }
    let decl = node.find(Kind::VariableDeclaration)?;
    let declarator = decl.find(Kind::VariableDeclarator)?;
    declarator.name()
}

fn collect_members<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> Vec<Member<'a>> {
    let Some(body) = node.child(Field::Body) else { return Vec::new() };
    let mut out = Vec::new();
    for member in body.named() {
        if member.kind().is_type_declaration() || !member.kind().is_member_declaration() {
            continue;
        }
        let symbol = if member.is(Kind::FieldDeclaration) || member.is(Kind::EventFieldDeclaration) {
            let Some(declarator) = member.find(Kind::VariableDeclaration).and_then(|d| d.find(Kind::VariableDeclarator)) else { continue };
            ctx.model.member_at(declarator)
        } else {
            ctx.model.member_at(member)
        };
        let Some(symbol) = symbol else { continue };
        let attrs: Vec<&'a Attr<'a>> = symbol
            .attributes()
            .iter()
            .filter(|a| a.decl.is_some_and(|d| std::ptr::eq(d.file(), node.file()) && d.start() >= member.start() && d.end() <= member.end()))
            .collect();
        let layout: Vec<&'a Attr<'a>> = attrs.into_iter().filter(|a| layout_param(a).is_some()).collect();
        if layout.is_empty() {
            continue;
        }
        if member.is(Kind::FieldDeclaration) || member.is(Kind::EventFieldDeclaration) {
            let decl = member.find(Kind::VariableDeclaration);
            if let Some(decl) = decl {
                for d in decl.find_all(Kind::VariableDeclarator) {
                    if let Some(name) = d.name() {
                        out.push(Member { key: d, name, attrs: layout.clone() });
                    }
                }
            }
        } else if let Some(name) = member_name(member) {
            out.push(Member { key: member, name, attrs: layout });
        }
    }
    out
}

fn attr_type<'a>(attr: &Attr<'a>) -> Option<TypeRef<'a>> {
    attr.ty.def()
}

fn expected_short_name<'a>(t: TypeRef<'a>) -> &'a str {
    t.name.strip_suffix("Attribute").unwrap_or(t.name)
}

fn groups<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !has_odin(ctx) {
        return;
    }
    let members = collect_members(ctx, node);
    if members.is_empty() {
        return;
    }

    let mut trie: FxHashSet<String> = FxHashSet::default();
    let mut existing: FxHashMap<String, TypeRef<'a>> = FxHashMap::default();
    let mut origin: FxHashMap<String, Node<'a>> = FxHashMap::default();
    let mut conflicting: FxHashSet<Node<'a>> = FxHashSet::default();

    for member in &members {
        for attr in &member.attrs {
            let Some(param) = layout_param(attr) else { continue };
            let Some(base) = base_group_path(attr, param) else { continue };
            let Some(major) = major_group_path(attr, param) else { continue };
            let Some(ty) = attr_type(attr) else { continue };
            for path in [major, base] {
                trie.insert(path.clone());
                if let Some(previous) = existing.get(&path).copied() {
                    if previous != ty {
                        conflicting.insert(member.key);
                        if let Some(first) = origin.get(&path).copied() {
                            conflicting.insert(first);
                        }
                    }
                } else {
                    existing.insert(path.clone(), ty);
                    origin.insert(path, member.key);
                }
            }
        }
    }

    for member in &members {
        let mut local: Vec<String> = Vec::new();
        for attr in &member.attrs {
            let Some(param) = layout_param(attr) else { continue };
            let Some(major) = major_group_path(attr, param) else { continue };
            local.push(major.clone());
            let Some(ty) = attr_type(attr) else { continue };

            if conflicting.contains(&member.key) {
                if let Some(expected) = existing.get(&major).copied() {
                    if expected != ty {
                        if let Some(at) = attr_name_node(attr) {
                            let expected_name = expected_short_name(expected);
                            let message = format!("Group `{major}` is already defined as `{expected_name}`");
                            let edits = vec![replace(at, expected_name)];
                            ctx.report_fix("Odin.OdinMemberWrongGroupingAttribute", at, message, Safety::Suggestion, edits);
                        }
                    }
                }
            }

            let mut current = String::new();
            for (index, section) in major.split('/').enumerate() {
                if index > 0 {
                    current.push('/');
                }
                current.push_str(section);
                if !trie.contains(&current) {
                    if let Some(expr) = attr_value_node(attr, param) {
                        if expr.kind().is_string_literal() {
                            let start = expr.start() + 1;
                            let end = start + current.len() as u32;
                            let message = format!("Group path `{current}` is not defined");
                            ctx.report("Odin.OdinUnknownGroupingPath", start..end, message);
                        }
                    }
                    break;
                }
            }
        }
        if local.len() > 1 {
            local.sort();
            if local.windows(2).any(|w| !w[1].starts_with(&w[0])) {
                ctx.report("Odin.OdinMemberPresentInMultipleGroups", member.name, "This member appears in multiple unrelated UI groups");
            }
        }
    }
}
