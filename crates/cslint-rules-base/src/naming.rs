//! `InconsistentNaming` and `IDE1006`.
//!
//! Both read `dotnet_naming_*` rules from `.editorconfig`. They differ in what applies otherwise and in
//! how strict they are: ReSharper splits a name into words, the SDK mostly looks at first letters.
use cslint_lint::semantic::bind::{LocalKind, Sym};
use cslint_lint::semantic::symbol::{Access, Flags, MemberKind, MemberRef, TypeKind, TypeRef};
use cslint_lint::semantic::world::identifier;
use cslint_lint::syntax::{Kind, Node};
use cslint_lint::{Check, Ctx, Edit, Safety, Severity, replace, unity};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::BTreeSet;

pub const CHECKS: &[Check] = &[Check { ids: &["InconsistentNaming", "IDE1006"], kinds: &[Kind::CompilationUnit], run: names }];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Case {
    Pascal,
    Camel,
    FirstUpper,
    AllUpper,
    AllLower,
}

#[derive(Clone, Debug)]
struct Style {
    prefix: String,
    suffix: String,
    separator: String,
    case: Case,
}

struct Rule {
    name: String,
    style: Style,
    severity: Severity,
    /// Empty lists accept everything.
    kinds: Vec<String>,
    access: Vec<String>,
    modifiers: Vec<String>,
}

/// A declared name.
struct Entity<'a> {
    at: Node<'a>,
    /// As in `applicable_kinds`.
    kind: &'static str,
    access: Access,
    modifiers: Vec<&'static str>,
    /// ReSharper's group, prefix and case when no configured rule applies.
    group: (&'static str, &'static str, Case),
    /// What it is, where renaming it is supported.
    target: Sym<'a>,
    /// The name is dictated by something else, by tool: ReSharper, SDK.
    fixed: (bool, bool),
}

/// Splits like ReSharper: at separators, before capitals and after digits.
fn words(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut fresh = true;
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            fresh = true;
            continue;
        }
        let before = i.checked_sub(1).map(|p| chars[p]);
        let starts = match before {
            _ if fresh => true,
            Some(p) if c.is_ascii_digit() => !p.is_alphanumeric(),
            Some(p) if p.is_ascii_digit() => true,
            Some(p) => c.is_uppercase() && (!p.is_uppercase() || chars.get(i + 1).is_some_and(|n| n.is_lowercase())),
            None => true,
        };
        if starts {
            out.push(String::new());
        }
        out.last_mut().unwrap_or(&mut String::new()).push(c);
        fresh = false;
    }
    out
}

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_') && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect())
}

impl Style {
    /// `name` rewritten to follow the style; equal to `name` when it already does.
    fn suggest(&self, name: &str) -> Option<String> {
        let core = name.strip_prefix(self.prefix.as_str()).unwrap_or(name);
        let core = core.strip_suffix(self.suffix.as_str()).unwrap_or(core);
        let words = words(core);
        if words.is_empty() {
            // `_`, or `T` for a type parameter.
            return None;
        }
        let cased: Vec<String> = words
            .iter()
            .enumerate()
            .map(|(i, w)| match self.case {
                Case::Pascal => capitalized(w),
                Case::Camel if i > 0 => capitalized(w),
                Case::FirstUpper if i == 0 => capitalized(w),
                Case::AllUpper => w.to_uppercase(),
                Case::Camel | Case::FirstUpper | Case::AllLower => w.to_lowercase(),
            })
            .collect();
        Some(format!("{}{}{}", self.prefix, cased.join(&self.separator), self.suffix))
    }

    /// The SDK's test: affixes, then the case of each word between separators.
    fn accepts(&self, name: &str) -> bool {
        let Some(core) = name.strip_prefix(self.prefix.as_str()).and_then(|n| n.strip_suffix(self.suffix.as_str())) else { return false };
        // A leading underscore is taken for a prefix nobody asked for.
        if core.starts_with('_') && !core.trim_start_matches('_').is_empty() {
            return false;
        }
        let upper = |w: &str| w.chars().next().is_none_or(|c| !c.is_lowercase());
        let lower = |w: &str| w.chars().next().is_none_or(|c| !c.is_uppercase());
        let mut parts: Vec<&str> = if self.separator.is_empty() { vec![core] } else { core.split(self.separator.as_str()).collect() };
        match self.case {
            Case::Pascal => parts.iter().all(|w| upper(w)),
            Case::Camel => lower(parts.remove(0)) && parts.iter().all(|w| upper(w)),
            Case::FirstUpper => upper(parts.remove(0)) && parts.iter().all(|w| lower(w)),
            Case::AllUpper => !core.chars().any(char::is_lowercase),
            Case::AllLower => !core.chars().any(char::is_uppercase),
        }
    }
}

/// Configured rules, most specific first.
fn configured<'a>(ctx: &Ctx<'a, '_>) -> Vec<Rule> {
    let get = |key: String| ctx.naming_option(&key);
    let list = |value: Option<&str>| -> Vec<String> {
        let items: Vec<String> = value.unwrap_or("*").split(',').map(|v| v.trim().to_ascii_lowercase()).filter(|v| !v.is_empty()).collect();
        if items.iter().any(|v| v == "*") { Vec::new() } else { items }
    };
    let names: BTreeSet<&str> = ctx.naming_options().filter_map(|k| k.strip_prefix("dotnet_naming_rule.")?.split('.').next()).collect();
    let mut rules: Vec<Rule> = names
        .into_iter()
        .filter_map(|name| {
            let symbols = get(format!("dotnet_naming_rule.{name}.symbols"))?.to_ascii_lowercase();
            let style = get(format!("dotnet_naming_rule.{name}.style"))?.to_ascii_lowercase();
            let of_style = |part: &str| get(format!("dotnet_naming_style.{style}.{part}")).unwrap_or("").to_string();
            let case = match of_style("capitalization").to_ascii_lowercase().as_str() {
                "pascal_case" => Case::Pascal,
                "camel_case" => Case::Camel,
                "first_word_upper" => Case::FirstUpper,
                "all_upper" => Case::AllUpper,
                "all_lower" => Case::AllLower,
                _ => return None,
            };
            let of_symbols = |part: &str| get(format!("dotnet_naming_symbols.{symbols}.{part}"));
            Some(Rule {
                name: name.to_string(),
                style: Style { prefix: of_style("required_prefix"), suffix: of_style("required_suffix"), separator: of_style("word_separator"), case },
                severity: get(format!("dotnet_naming_rule.{name}.severity")).and_then(Severity::parse).unwrap_or(Severity::Hint),
                kinds: list(of_symbols("applicable_kinds")),
                access: list(of_symbols("applicable_accessibilities")),
                modifiers: of_symbols("required_modifiers").map(|m| list(Some(m))).unwrap_or_default(),
            })
        })
        .collect();
    let width = |list: &[String]| if list.is_empty() { usize::MAX } else { list.len() };
    rules.sort_by_key(|r| (std::cmp::Reverse(r.modifiers.len()), width(&r.access), width(&r.kinds)));
    rules
}

impl Rule {
    fn applies<'a>(&self, e: &Entity<'a>) -> bool {
        let access = match e.access {
            Access::ProtectedAndInternal => "private_protected",
            Access::ProtectedInternal => "protected_internal",
            a => a.text(),
        };
        // Locals have no accessibility; `local` stands for it.
        let access = if matches!(e.kind, "local" | "parameter" | "local_function" | "type_parameter") { "local" } else { access };
        (self.kinds.is_empty() || self.kinds.iter().any(|k| k == e.kind))
            && (self.access.is_empty() || self.access.iter().any(|a| a == access || a == "friend" && access == "internal"))
            && self.modifiers.iter().all(|m| e.modifiers.contains(&m.as_str()))
    }
}

fn names<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let rules = configured(ctx);
    // The SDK's defaults: interfaces start with `I`, types and members other than fields with a capital.
    let style = |prefix: &str| Style { prefix: prefix.into(), suffix: String::new(), separator: String::new(), case: Case::Pascal };
    let (interface, capital) = (style("I"), style(""));
    let mut renames = None;
    for e in entities(ctx) {
        let name = identifier(e.at);
        if name.is_empty() || !e.at.is(Kind::Identifier) {
            continue;
        }
        let rule = rules.iter().find(|r| r.applies(&e));
        let accepted = match rule {
            Some(r) => r.severity == Severity::Off || r.style.accepts(name),
            None if !rules.is_empty() => true,
            None => match e.kind {
                "interface" => interface.accepts(name),
                "class" | "struct" | "enum" | "property" | "method" | "event" => capital.accepts(name),
                _ => true,
            },
        };
        if !accepted && !e.fixed.1 {
            let expected = rule.map_or("the default naming style".to_string(), |r| format!("naming rule `{}`", r.name));
            let wanted = rule.map_or(if e.kind == "interface" { &interface } else { &capital }, |r| &r.style);
            let better = wanted.suggest(name).filter(|b| wanted.accepts(b) && valid_identifier(b));
            let edits = better.map_or(vec![], |b| renames.get_or_insert_with(|| Renames::of(ctx)).edits(ctx, &e, &b));
            let safety = if matches!(e.target, Sym::Local(_)) { Safety::Safe } else { Safety::Suggestion };
            ctx.report_fix_at("IDE1006", e.at, format!("`{name}` does not follow {expected}"), rule.map(|r| r.severity), safety, edits);
        }
        if e.fixed.0 {
            continue;
        }
        // Underscores in method names are a convention of event handlers and tests.
        if e.kind == "method" && name.trim_start_matches('_').contains('_') {
            continue;
        }
        let (group, prefix, case) = e.group;
        let default = Style { prefix: prefix.into(), suffix: String::new(), separator: String::new(), case };
        // ReSharper keeps its own rule for enum members and offers no name that starts with a digit.
        let rule = rule.filter(|_| group != "Enum members");
        let (style, group) = rule.map_or((&default, group), |r| (&r.style, r.name.as_str()));
        if rule.is_some_and(|r| r.severity == Severity::Off) {
            continue;
        }
        if let Some(better) = style.suggest(name).filter(|b| b != name && valid_identifier(b)) {
            let edits = renames.get_or_insert_with(|| Renames::of(ctx)).edits(ctx, &e, &better);
            let safety = if matches!(e.target, Sym::Local(_)) { Safety::Safe } else { Safety::Suggestion };
            let message = format!("`{name}` does not follow `{group}`; expected `{better}`");
            ctx.report_fix_at("InconsistentNaming", e.at, message, rule.map(|r| r.severity), safety, edits);
        }
    }
}

/// What renaming needs to know about a file.
struct Renames<'a> {
    names: FxHashMap<&'a str, Vec<Node<'a>>>,
    /// New names given out already, and where.
    given: FxHashMap<(String, Node<'a>), Node<'a>>,
    /// Words of text that no identifier stands for: strings, documentation, inactive code.
    mentioned: FxHashSet<&'a str>,
}

impl<'a> Renames<'a> {
    fn of(ctx: &Ctx<'a, '_>) -> Renames<'a> {
        let mut names: FxHashMap<&'a str, Vec<Node<'a>>> = FxHashMap::default();
        let mut mentioned = FxHashSet::default();
        let word = |c: char| !c.is_alphanumeric() && c != '_';
        for n in ctx.file.root().walk() {
            if n.is(Kind::Identifier) {
                names.entry(identifier(n)).or_default().push(n);
            } else if n.kind().is_string_literal() {
                mentioned.extend(n.text().split(word));
            }
        }
        for c in ctx.file.comments.iter().filter(|c| c.doc) {
            mentioned.extend(ctx.file.slice(c.start..c.end).split(word));
        }
        if !ctx.file.directives.is_empty() {
            let mut end = 0;
            let leaves = ctx.file.root().leaves().map(|l| l.range()).chain(std::iter::once(ctx.file.text.len() as u32..ctx.file.text.len() as u32));
            for leaf in leaves {
                if leaf.start > end {
                    mentioned.extend(ctx.file.slice(end..leaf.start).split(word));
                }
                end = end.max(leaf.end);
            }
        }
        Renames { names, given: FxHashMap::default(), mentioned }
    }

    /// Renames<'a> something that only this file can use, everywhere it is used.
    fn edits(&mut self, ctx: &Ctx<'a, '_>, e: &Entity<'a>, wanted: &str) -> Vec<Edit> {
        self.rename(ctx, e.at, e.target, wanted)
    }

    fn rename(&mut self, ctx: &Ctx<'a, '_>, at: Node<'a>, target: Sym<'a>, wanted: &str) -> Vec<Edit> {
        const TAKEN: &[&str] =
            &["value", "field", "var", "async", "await", "yield", "record", "partial", "where", "dynamic", "nameof", "args", "file", "scoped"];
        let name = identifier(at);
        if self.mentioned.contains(name)
            || Kind::keyword(wanted).is_some()
            || TAKEN.contains(&wanted)
            || at.text().starts_with('@')
            || !valid_identifier(wanted)
        {
            return vec![];
        }
        let member = at.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::GlobalStatement)).unwrap_or(ctx.file.root());
        let root = ctx.file.root();
        // Overloads keep sharing one name.
        let mut group = vec![target];
        let place = match target {
            Sym::Local(l) => {
                let own = match l.function() {
                    Some(f) if l.is_parameter() && f.is(Kind::MethodDeclaration) => {
                        ctx.model.member_at(f).is_some_and(|m| m.access == Access::Private && !f.has_modifier("partial") && m.explicit_interface.is_none())
                    }
                    Some(f) if l.is_parameter() => f.kind().is_lambda() || f.is_any(&[Kind::AnonymousMethodExpression, Kind::LocalFunctionStatement]),
                    _ => true,
                };
                if !own || member == root {
                    return vec![];
                }
                member
            }
            Sym::Member(m) => {
                let local = m.decl.is_some_and(|d| d.is(Kind::LocalFunctionStatement));
                if !local {
                    let others: Vec<MemberRef<'a>> = m.container.members().named(name).to_vec();
                    group.extend(others.iter().map(|o| Sym::Member(o)));
                    // Attributes hint at code that looks for the name.
                    let own = |o: &MemberRef<'a>| {
                        o.access == Access::Private
                            && o.explicit_interface.is_none()
                            && o.attributes().is_empty()
                            && o.decl.is_some_and(|d| !d.has_modifier("extern") && !d.has_modifier("partial"))
                    };
                    let single = m.container.decls.get().is_some_and(|d| d.len() == 1);
                    let free = ctx.project.lookup(m.container.self_ty(), wanted).is_empty();
                    if !single || !free || !others.iter().all(own) || !m.container.attributes().is_empty() || ctx.usage.may_mean(name) {
                        return vec![];
                    }
                }
                root
            }
            _ => return vec![],
        };
        // The new name must not mean anything where the old one does.
        let clash = self.names.get(wanted).is_some_and(|l| l.iter().any(|n| place.contains(*n) || !matches!(self::target(ctx, *n), Sym::Local(_))));
        if clash || self.given.iter().any(|((w, p), earlier)| w == wanted && *earlier != at && (*p == place || *p == root || place == root)) {
            return vec![];
        }
        let mut edits = vec![replace(at, wanted)];
        for n in self.names.get(name).into_iter().flatten().filter(|n| **n != at) {
            match self::target(ctx, *n) {
                Sym::None => return vec![],
                t if !group.contains(&t) => continue,
                _ => {}
            }
            // `nameof` writes the name into the program.
            if n.ancestors()
                .take_while(|a| !a.is(Kind::Block) && !a.is(Kind::ArrowExpressionClause))
                .any(|a| a.is(Kind::InvocationExpression) && a.expr().is_some_and(|e| e.text() == "nameof"))
            {
                return vec![];
            }
            // `new { count }` and `(count, 1)` name something after it.
            let whole = cslint_lint::usage::access_expression(*n);
            let names = whole
                .parent()
                .is_some_and(|p| p.name().is_none() && (p.is(Kind::AnonymousObjectMember) || p.is(Kind::Argument) && p.parent_kind() == Kind::TupleExpression));
            if names || n.text().starts_with('@') || n.parent().is_some_and(|p| p.is(Kind::Argument) && p.name() == Some(*n)) {
                return vec![];
            }
            edits.push(replace(*n, wanted));
        }
        self.given.insert((wanted.to_string(), place), at);
        edits
    }
}

/// What an identifier stands for, whether it declares or uses it.
fn target<'a>(ctx: &Ctx<'a, '_>, n: Node<'a>) -> Sym<'a> {
    let sym = ctx.model.sym(n);
    if sym.is_some() {
        return sym;
    }
    let Some(p) = n.parent() else { return Sym::None };
    if p.is(Kind::GenericName) {
        return ctx.model.sym(p);
    }
    let own = ctx.model.declared(n).or_else(|| ctx.model.declared(p).filter(|_| p.name() == Some(n)));
    if let Some(l) = own {
        return Sym::Local(l);
    }
    ctx.model.member_at(p).filter(|_| p.name() == Some(n)).map_or(Sym::None, Sym::Member)
}

/// Renames<'a> a local or a private member that only this file can use.
pub fn renamed<'a>(ctx: &Ctx<'a, '_>, at: Node<'a>, target: Sym<'a>, wanted: &str) -> Vec<Edit> {
    Renames::of(ctx).rename(ctx, at, target, wanted)
}

fn entities<'a>(ctx: &Ctx<'a, '_>) -> Vec<Entity<'a>> {
    let mut out = Vec::new();
    for (node, t) in ctx.model.declared_types() {
        type_entities(ctx, node, t, &mut out);
    }
    for l in ctx.model.locals() {
        let (kind, group) = match l.kind {
            LocalKind::Range | LocalKind::Value | LocalKind::BackingField => continue,
            LocalKind::Const => ("local", ("Local constants", "", Case::Camel)),
            _ if l.is_parameter() => ("parameter", ("Parameters", "", Case::Camel)),
            _ => ("local", ("Local variables", "", Case::Camel)),
        };
        // Positional record parameters are properties.
        if l.kind == LocalKind::Parameter && l.decl.parent().is_some_and(|p| p.parent_kind() == Kind::RecordDeclaration) {
            continue;
        }
        let counter = l.decl.parent().is_some_and(|p| p.is(Kind::VariableDeclaration) && p.parent_kind() == Kind::ForStatement);
        let modifiers = if l.kind == LocalKind::Const { vec!["const"] } else { Vec::new() };
        let at = l.decl.name().unwrap_or(l.decl);
        out.push(Entity { at, kind, access: Access::Private, modifiers, group, target: Sym::Local(l), fixed: (counter, false) });
    }
    let namespaces = ctx.file.root().walk().filter(|n| n.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration]));
    for at in namespaces.filter_map(Node::name).flat_map(|n| n.walk().filter(|n| n.is(Kind::Identifier))) {
        let group = ("Types and namespaces", "", Case::Pascal);
        out.push(Entity { at, kind: "namespace", access: Access::Public, modifiers: Vec::new(), group, target: Sym::None, fixed: (true, false) });
    }
    for f in ctx.file.root().walk().filter(|n| n.is(Kind::LocalFunctionStatement)) {
        if let Some(at) = f.name() {
            let modifiers = ["static", "async"].into_iter().filter(|m| f.has_modifier(m)).collect();
            out.push(Entity {
                at,
                kind: "local_function",
                access: Access::Private,
                modifiers,
                group: ("Local functions", "", Case::Pascal),
                target: ctx.model.member_at(f).map_or(Sym::None, Sym::Member),
                fixed: (false, false),
            });
        }
        type_parameters(f, &mut out);
    }
    out
}

fn type_parameters<'a>(owner: Node<'a>, out: &mut Vec<Entity<'a>>) {
    for p in owner.named().filter(|n| n.is(Kind::TypeParameterList)).flat_map(|l| l.find_all(Kind::TypeParameter)) {
        if let Some(at) = p.name() {
            let group = ("Type parameters", "T", Case::Pascal);
            out.push(Entity { at, kind: "type_parameter", access: Access::Private, modifiers: Vec::new(), group, target: Sym::None, fixed: (false, false) });
        }
    }
}

fn type_entities<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>, t: TypeRef<'a>, out: &mut Vec<Entity<'a>>) {
    let kind = match t.kind {
        TypeKind::Class => "class",
        TypeKind::Struct => "struct",
        TypeKind::Interface => "interface",
        TypeKind::Enum => "enum",
        TypeKind::Delegate => "delegate",
    };
    let group = if kind == "interface" { ("Interfaces", "I", Case::Pascal) } else { ("Types and namespaces", "", Case::Pascal) };
    if let Some(at) = node.name().filter(|n| n.is(Kind::Identifier)) {
        let modifiers = ["static", "abstract", "readonly"].into_iter().filter(|m| node.has_modifier(m)).collect();
        out.push(Entity { at, kind, access: t.access, modifiers, group, target: Sym::None, fixed: (false, false) });
    }
    type_parameters(node, out);
    if kind == "delegate" {
        for at in node.params().filter_map(Node::name) {
            out.push(Entity {
                at,
                kind: "parameter",
                access: Access::Private,
                modifiers: Vec::new(),
                group: ("Parameters", "", Case::Camel),
                target: Sym::None,
                fixed: (false, false),
            });
        }
        return;
    }
    for m in &t.members().all {
        let Some(decl) = m.decl.filter(|d| node.contains(*d)) else { continue };
        let Some(at) = decl.name().filter(|n| n.is(Kind::Identifier)) else { continue };
        // Unity chose the name.
        if m.is_method() && !unity::messages(ctx.project, m.container, m.name).is_empty() {
            continue;
        }
        let private = m.access == Access::Private;
        let (kind, group) = match m.kind {
            MemberKind::EnumMember => ("field", ("Enum members", "", Case::Pascal)),
            MemberKind::Field if unity::is_serialized(m) && unity::is_object(ctx.project, m.container.self_ty()) => {
                ("field", ("Unity serialized field", "", Case::Camel))
            }
            MemberKind::Field => ("field", field_group(m, private)),
            MemberKind::Property => ("property", ("Properties", "", Case::Pascal)),
            MemberKind::Event => ("event", ("Events", "", Case::Pascal)),
            MemberKind::Method => ("method", ("Methods", "", Case::Pascal)),
            _ => continue,
        };
        let flags = [(Flags::STATIC, "static"), (Flags::ABSTRACT, "abstract"), (Flags::READONLY, "readonly"), (Flags::ASYNC, "async"), (Flags::CONST, "const")];
        let mut modifiers: Vec<&'static str> = flags.into_iter().filter(|(f, _)| m.flags.has(*f)).map(|(_, n)| n).collect();
        if m.flags.has(Flags::CONST) {
            modifiers.push("static");
        }
        // The original declaration decides the name of overrides and implementations. ReSharper also leaves
        // native layouts alone, the SDK native functions and enum members.
        let contract = ctx.project.is_contract(m);
        let layout = kind == "field" && !m.is_static() && t.attributes().iter().any(|a| a.is("StructLayoutAttribute") || a.is("InlineArrayAttribute"));
        let native = m.flags.has(Flags::EXTERN) || m.kind == MemberKind::EnumMember;
        out.push(Entity { at, kind, access: m.access, modifiers, group, target: Sym::Member(m), fixed: (contract || layout, contract || native) });
        type_parameters(decl, out);
        // Bodiless members have no bound parameters.
        if !m.flags.has(Flags::HAS_BODY) && m.kind == MemberKind::Method {
            for at in decl.params().filter_map(Node::name) {
                let group = ("Parameters", "", Case::Camel);
                out.push(Entity { at, kind: "parameter", access: Access::Private, modifiers: Vec::new(), group, target: Sym::None, fixed: (false, false) });
            }
        }
    }
}

fn field_group<'a>(m: MemberRef<'a>, private: bool) -> (&'static str, &'static str, Case) {
    let is = |f| m.flags.has(f);
    match (is(Flags::CONST), is(Flags::STATIC), is(Flags::READONLY), private) {
        (true, _, _, false) => ("Constant fields (not private)", "", Case::Pascal),
        (true, _, _, true) => ("Constant fields (private)", "", Case::Pascal),
        (_, true, true, false) => ("Static readonly fields (not private)", "", Case::Pascal),
        (_, true, true, true) => ("Static readonly fields (private)", "", Case::Pascal),
        (_, true, _, false) => ("Static fields (not private)", "", Case::Pascal),
        (_, true, _, true) => ("Static fields (private)", "_", Case::Camel),
        (_, _, _, false) => ("Instance fields (not private)", "", Case::Pascal),
        (_, _, _, true) => ("Instance fields (private)", "_", Case::Camel),
    }
}
