//! ReSharper's checks of ASP.NET Core route templates and of names passed to MVC helpers.
use cslint_lint::semantic::symbol::{Access, Const, MemberRef, TypeRef};
use cslint_lint::semantic::ty::Ty;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use std::ops::Range;

pub const CHECKS: &[Check] = &[
    Check {
        ids: &[
            "RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute",
            "RouteTemplates.AmbiguousMatchingConstraintConstructor",
            "RouteTemplates.ConstraintArgumentCannotBeConverted",
            "RouteTemplates.ControllerRouteParameterIsNotPassedToMethods",
            "RouteTemplates.MatchingConstraintConstructorNotResolved",
            "RouteTemplates.MethodMissingRouteParameters",
            "RouteTemplates.OptionalParameterCanBePrecededOnlyBySinglePeriod",
            "RouteTemplates.OptionalParameterMustBeAtTheEndOfSegment",
            "RouteTemplates.ParameterConstraintCanBeSpecified",
            "RouteTemplates.RouteParameterConstraintNotResolved",
            "RouteTemplates.RouteParameterIsNotPassedToMethod",
            "RouteTemplates.RouteTokenNotResolved",
            "RouteTemplates.SymbolNotResolved",
            "RouteTemplates.SyntaxError",
        ],
        kinds: &[Kind::ClassDeclaration],
        run: controllers,
    },
    Check {
        ids: &[
            "RouteTemplates.AmbiguousMatchingConstraintConstructor",
            "RouteTemplates.ConstraintArgumentCannotBeConverted",
            "RouteTemplates.DuplicatedParameter",
            "RouteTemplates.MatchingConstraintConstructorNotResolved",
            "RouteTemplates.OptionalParameterCanBePrecededOnlyBySinglePeriod",
            "RouteTemplates.OptionalParameterMustBeAtTheEndOfSegment",
            "RouteTemplates.ParameterConstraintCanBeSpecified",
            "RouteTemplates.ParameterTypeAndConstraintsMismatch",
            "RouteTemplates.ParameterTypeCanBeMadeStricter",
            "RouteTemplates.RouteParameterConstraintNotResolved",
            "RouteTemplates.RouteParameterIsNotPassedToMethod",
            "RouteTemplates.SymbolNotResolved",
            "RouteTemplates.SyntaxError",
        ],
        kinds: &[Kind::InvocationExpression],
        run: endpoints,
    },
    Check {
        ids: &[
            "Mvc.ActionNotResolved",
            "Mvc.AreaNotResolved",
            "Mvc.ControllerNotResolved",
            "Mvc.InvalidModelType",
            "Mvc.PartialViewNotResolved",
            "Mvc.ViewComponentNotResolved",
            "Mvc.ViewComponentViewNotResolved",
            "Mvc.ViewNotResolved",
        ],
        kinds: &[Kind::InvocationExpression],
        run: mvc_names,
    },
    Check { ids: &["Mvc.MasterpageNotResolved"], kinds: &[Kind::InvocationExpression], run: masters },
    Check { ids: &["Mvc.TemplateNotResolved"], kinds: &[Kind::Attribute], run: templates_not_resolved },
];

pub struct Constraint<'a> {
    /// `min(1)`
    pub range: Range<usize>,
    pub name: &'a str,
    pub args: Option<Vec<Range<usize>>>,
}

pub struct Parameter<'a> {
    /// With braces.
    pub range: Range<usize>,
    pub name: Range<usize>,
    pub text: &'a str,
    pub optional: bool,
    pub catch_all: bool,
    pub constraints: Vec<Constraint<'a>>,
}

pub struct Segment<'a> {
    pub range: Range<usize>,
    pub parameters: Vec<Parameter<'a>>,
}

pub struct Template<'a> {
    pub text: &'a str,
    /// The literal in the file, and where its text starts.
    pub literal: Node<'a>,
    pub start: u32,
    pub segments: Vec<Segment<'a>>,
    pub errors: Vec<(Range<usize>, &'a str)>,
}

impl<'a> Template<'a> {
    pub fn place(&self, r: &Range<usize>) -> Range<u32> {
        self.start + r.start as u32..self.start + r.end as u32
    }

    pub fn parameters(&self) -> impl Iterator<Item = &Parameter<'a>> {
        self.segments.iter().flat_map(|s| &s.parameters)
    }

    fn is_absolute(&self) -> bool {
        self.text.starts_with(['/', '~'])
    }
}

pub fn parse<'a>(literal: Node<'a>) -> Option<Template<'a>> {
    let source = literal.text();
    let prefix = if source.starts_with("@\"") { 2 } else { 1 };
    // Raw literals start with more quotes; they are rare for routes.
    if !matches!(literal.kind(), Kind::StringLiteral | Kind::VerbatimStringLiteral) || source.starts_with("\"\"\"") {
        return None;
    }
    let text = source.get(prefix..source.len().checked_sub(1)?)?;
    let bytes = text.as_bytes();
    let (mut segments, mut errors) = (Vec::new(), Vec::new());
    let mut segment = Segment { range: 0..0, parameters: Vec::new() };
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' => {
                segment.range.end = i;
                if bytes.get(i + 1) == Some(&b'/') {
                    errors.push((i..i + 2, "Two slashes in a row are not allowed"));
                    i += 1;
                }
                segments.push(std::mem::replace(&mut segment, Segment { range: i + 1..i + 1, parameters: Vec::new() }));
            }
            b'{' if bytes.get(i + 1) == Some(&b'{') => i += 1,
            b'{' => {
                let end = parameter_end(bytes, i + 1);
                let inner = i + 1..end.unwrap_or(bytes.len());
                let whole = i..end.map_or(bytes.len(), |e| e + 1);
                if end.is_none() {
                    errors.push((whole.clone(), "`}` is missing"));
                } else if inner.is_empty() {
                    errors.push((whole.clone(), "The parameter needs a name"));
                }
                if let Some(at) = text[inner.clone()].split([':', '=']).next().and_then(|n| n.find(['{', '}'])) {
                    errors.push((inner.start + at..inner.end, "A parameter name cannot contain braces"));
                }
                segment.parameters.push(parameter(text, whole.clone(), inner));
                i = whole.end - 1;
            }
            b'?' => errors.push((i..i + 1, "`?` starts the query, which is not part of a route")),
            _ => {}
        }
        i += 1;
    }
    segment.range.end = bytes.len();
    segments.push(segment);
    Some(Template { text, literal, start: literal.start() + prefix as u32, segments, errors })
}

/// The closing brace of a parameter; `}}` is an escaped brace.
fn parameter_end(bytes: &[u8], mut i: usize) -> Option<usize> {
    while i < bytes.len() {
        if bytes[i] == b'}' {
            if bytes.get(i + 1) != Some(&b'}') {
                return Some(i);
            }
            i += 1;
        }
        i += 1;
    }
    None
}

fn parameter<'a>(text: &'a str, range: Range<usize>, inner: Range<usize>) -> Parameter<'a> {
    let mut start = inner.start;
    let stars = text[inner.clone()].len() - text[inner.clone()].trim_start_matches('*').len();
    start += stars;
    let rest = &text[start..inner.end];
    let length = rest.find([':', '=', '?']).unwrap_or(rest.len());
    let name = start..start + length;
    let mut constraints = Vec::new();
    let mut at = name.end;
    while text.as_bytes().get(at) == Some(&b':') && at < inner.end {
        let from = at + 1;
        let mut depth = 0;
        let mut end = from;
        for (i, c) in text[from..inner.end].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ':' | '=' | '?' if depth == 0 => break,
                _ => {}
            }
            end = from + i + c.len_utf8();
        }
        let body = &text[from..end];
        let args = body.find('(').filter(|_| body.ends_with(')')).map(|open| {
            let (first, last) = (from + open + 1, end - 1);
            let mut found = Vec::new();
            let mut start = first;
            for part in text[first..last].split(',') {
                found.push(start..start + part.len());
                start += part.len() + 1;
            }
            found
        });
        constraints.push(Constraint { range: from..end, name: body.split('(').next().unwrap_or(""), args });
        at = end;
    }
    Parameter { range, text: &text[name.clone()], name, optional: text[..inner.end].ends_with('?'), catch_all: stars > 0, constraints }
}

/// Text constraints say nothing about the type of a parameter.
fn constraint_type(name: &str) -> Option<&'static str> {
    Some(match name {
        "int" => "Int32",
        "long" | "min" | "max" | "range" => "Int64",
        "bool" => "Boolean",
        "datetime" => "DateTime",
        "decimal" => "Decimal",
        "double" => "Double",
        "float" => "Single",
        "guid" => "Guid",
        _ => return None,
    })
}

fn is_known(name: &str) -> bool {
    constraint_type(name).is_some() || matches!(name, "minlength" | "maxlength" | "length" | "alpha" | "regex" | "required" | "file" | "nonfile" | "exists")
}

fn constraint_for<'a>(ty: Ty<'a>) -> Option<&'static str> {
    let ty = ty.strip_nullable();
    let d = ty.def().filter(|d| d.namespace == "System")?;
    Some(match d.name {
        "Int32" => "int",
        "Int64" => "long",
        "Boolean" => "bool",
        "DateTime" => "datetime",
        "Decimal" => "decimal",
        "Double" => "double",
        "Single" => "float",
        "Guid" => "guid",
        _ => return None,
    })
}

/// A parameter of the action or handler.
struct Input<'a> {
    name: &'a str,
    ty: Ty<'a>,
    at: Option<Node<'a>>,
}

/// Reports everything that only needs the template, and what it says about the inputs.
fn check<'a>(ctx: &mut Ctx<'a, '_>, t: &Template<'a>, inputs: Option<&[Input<'a>]>, minimal: bool) {
    const RT: &str = "RouteTemplates.";
    let mut found: Vec<(&str, Range<u32>, String)> = Vec::new();
    for (r, message) in &t.errors {
        found.push(("SyntaxError", t.place(r), message.to_string()));
    }
    for (i, s) in t.segments.iter().enumerate() {
        for (k, p) in s.parameters.iter().enumerate() {
            if p.catch_all && i + 1 < t.segments.len() {
                found.push(("SyntaxError", t.literal.range(), format!("`{}` takes the rest of the path, so nothing can follow it", p.text)));
            }
            if p.optional {
                if k + 1 < s.parameters.len() || p.range.end < s.range.end {
                    found.push((
                        "OptionalParameterMustBeAtTheEndOfSegment",
                        t.place(&s.range),
                        format!("Nothing can follow the optional `{}` in its segment", p.text),
                    ));
                } else if p.range.start > s.range.start {
                    found.push((
                        "OptionalParameterCanBePrecededOnlyBySinglePeriod",
                        t.place(&s.range),
                        format!("Only a period can come before the optional `{}` in its segment", p.text),
                    ));
                }
            }
            for c in &p.constraints {
                constraint(ctx, t, c, &mut found);
            }
        }
    }
    let Some(inputs) = inputs else {
        for (id, at, message) in found {
            ctx.report(&format!("{RT}{id}"), at, message);
        }
        return;
    };
    for p in t.parameters().filter(|p| !p.text.is_empty()) {
        if minimal && t.parameters().filter(|o| o.text.eq_ignore_ascii_case(p.text)).count() > 1 {
            found.push(("DuplicatedParameter", t.place(&p.range), format!("The route names `{}` more than once", p.text)));
        }
        let clean = p.text.trim_end_matches('}');
        let Some(input) = inputs.iter().find(|i| i.name.eq_ignore_ascii_case(clean)) else {
            found.push(("RouteParameterIsNotPassedToMethod", t.place(&p.name), format!("Nothing receives `{}`", p.text)));
            continue;
        };
        let required = p.constraints.iter().find_map(|c| constraint_type(c.name).map(|t| (c, t)));
        match (required, constraint_for(input.ty)) {
            (None, Some(fits)) => {
                found.push((
                    "ParameterConstraintCanBeSpecified",
                    t.place(&p.name),
                    format!("`{}` is a `{}`; `{{{}:{fits}}}` rejects other values early", p.text, input.ty.display(), p.text),
                ));
            }
            (Some((c, ty)), _) if minimal => {
                let Some(at) = input.at else { continue };
                let given = input.ty.strip_nullable();
                let number = |name: &str| matches!(name, "Int32" | "Int64" | "Decimal" | "Double" | "Single");
                let same = given.def().is_some_and(|d| d.name == ty) || number(ty) && given.is_numeric();
                if given.is_string() || given.is_object() {
                    let message = format!("The route only accepts `{}` here; `{}` can have that type", c.name, input.name);
                    found.push(("ParameterTypeCanBeMadeStricter", at.range(), message));
                } else if given.is_value_type() && !same {
                    let message = format!("The route only accepts `{}` here, which never fits `{}`", c.name, input.name);
                    found.push(("ParameterTypeAndConstraintsMismatch", at.range(), message));
                }
            }
            _ => {}
        }
    }
    for (id, at, message) in found {
        ctx.report(&format!("{RT}{id}"), at, message);
    }
}

fn custom_constraint<'a>(ctx: &Ctx<'a, '_>, name: &str) -> Option<TypeRef<'a>> {
    let wanted = format!("{name}RouteConstraint");
    let mut types = ctx.project.types.get()?.iter().copied();
    let constraint = |t: &TypeRef<'a>| {
        ctx.project
            .base_chain(t.self_ty())
            .any(|b| b.def().is_some_and(|d| d.interfaces().iter().any(|i| i.is_named("Microsoft.AspNetCore.Routing", "IRouteConstraint", 0))))
    };
    types.find(|t| t.name.eq_ignore_ascii_case(&wanted) && constraint(t))
}

fn constraint<'a>(ctx: &Ctx<'a, '_>, t: &Template<'a>, c: &Constraint<'a>, found: &mut Vec<(&'static str, Range<u32>, String)>) {
    if c.range.is_empty() {
        return;
    }
    let given = c.args.as_deref().unwrap_or(&[]);
    if !is_known(c.name) {
        let Some(ty) = custom_constraint(ctx, c.name) else {
            found.push(("RouteParameterConstraintNotResolved", t.place(&c.range), format!("There is no constraint `{}`", c.name)));
            return;
        };
        let count = ty
            .members()
            .all
            .iter()
            .filter(|m| {
                m.kind == cslint_lint::semantic::symbol::MemberKind::Constructor
                    && !m.is_static()
                    && m.access == Access::Public
                    && m.params.len() == given.len()
            })
            .count();
        if count == 0 {
            found.push(("MatchingConstraintConstructorNotResolved", t.place(&c.range), format!("`{}` does not take {} arguments", c.name, given.len())));
        } else if count > 1 {
            found.push(("AmbiguousMatchingConstraintConstructor", t.place(&c.range), format!("More than one constructor of `{}` matches", ty.name)));
        }
        return;
    }
    let fits = match c.name {
        "min" | "max" | "minlength" | "maxlength" => given.len() == 1,
        "length" => matches!(given.len(), 1 | 2),
        "range" => given.len() == 2,
        // Commas are part of the pattern.
        "regex" => !given.is_empty(),
        _ => given.is_empty(),
    };
    if !fits {
        found.push(("MatchingConstraintConstructorNotResolved", t.place(&c.range), format!("`{}` does not take {} arguments", c.name, given.len())));
        return;
    }
    if !matches!(c.name, "min" | "max" | "minlength" | "maxlength" | "length" | "range") {
        return;
    }
    for a in given {
        if t.text[a.clone()].trim().parse::<i64>().is_err() {
            found.push(("ConstraintArgumentCannotBeConverted", t.place(a), format!("`{}` needs a number", c.name)));
        }
    }
}

pub fn is_controller<'a>(ctx: &Ctx<'a, '_>, t: TypeRef<'a>) -> bool {
    ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is_named("Microsoft.AspNetCore.Mvc", "ControllerBase", 0))
}

/// The template literals among the attributes of a declaration.
fn templates<'a>(attributes: &[cslint_lint::semantic::symbol::Attr<'a>]) -> Vec<Template<'a>> {
    let provider = |a: &&cslint_lint::semantic::symbol::Attr<'a>| {
        a.ty.def().is_some_and(|d| {
            d.namespace == "Microsoft.AspNetCore.Mvc" && (d.name == "RouteAttribute" || d.name.starts_with("Http") && d.name != "HttpMethodAttribute")
        })
    };
    let first = |a: &cslint_lint::semantic::symbol::Attr<'a>| a.decl?.args().find(|x| x.name().is_none())?.expr();
    attributes.iter().filter(provider).filter_map(first).filter_map(|e| parse(e.unparen())).collect()
}

fn inputs<'a>(m: MemberRef<'a>) -> Vec<Input<'a>> {
    m.params.iter().map(|p| Input { name: p.name, ty: p.ty, at: p.decl }).collect()
}

fn actions<'a>(t: TypeRef<'a>) -> Vec<MemberRef<'a>> {
    let action =
        |m: &MemberRef<'a>| m.is_method() && m.access == Access::Public && !m.is_static() && !m.is_override() && m.attribute("NonActionAttribute").is_none();
    t.members().all.iter().map(|m| &**m).filter(action).collect()
}

fn controllers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let actions = actions(t);
    let own = templates(t.attributes());
    let mut routes = Vec::new();
    for m in actions.iter().filter(|m| m.decl.is_some_and(|d| node.contains(d))) {
        let inputs = inputs(m);
        for r in templates(m.attributes()) {
            check(ctx, &r, Some(&inputs), false);
            tokens(ctx, &r);
            defaults(ctx, &r, t);
            routes.push((*m, r));
        }
    }
    // Parts of a partial class are reported with the first one.
    if t.decls.get().and_then(|d| d.first()) != Some(&node) || !is_controller(ctx, t) {
        return;
    }
    for r in &own {
        check(ctx, r, None, false);
        tokens(ctx, r);
        defaults(ctx, r, t);
        let lacks = |m: &&MemberRef<'a>, p: &Parameter<'a>| !m.params.iter().any(|x| x.name.eq_ignore_ascii_case(p.text));
        for p in r.parameters().filter(|p| !p.text.is_empty()) {
            let typed = actions.iter().flat_map(|m| m.params).find(|x| x.name.eq_ignore_ascii_case(p.text)).and_then(|x| constraint_for(x.ty));
            if let Some(fits) = typed.filter(|_| !p.constraints.iter().any(|c| constraint_type(c.name).is_some())) {
                let message = format!("`{{{}:{fits}}}` rejects other values early", p.text);
                ctx.report("RouteTemplates.ParameterConstraintCanBeSpecified", r.place(&p.name), message);
            }
            if actions.iter().any(|m| lacks(&m, p)) {
                ctx.report(
                    "RouteTemplates.ControllerRouteParameterIsNotPassedToMethods",
                    r.place(&p.name),
                    format!("Some actions of `{}` do not receive `{}`", t.name, p.text),
                );
            }
        }
        for m in actions.iter().filter(|m| r.parameters().any(|p| !p.text.is_empty() && lacks(m, p))) {
            if let Some(name) = m.decl.and_then(Node::name) {
                ctx.report(
                    "RouteTemplates.MethodMissingRouteParameters",
                    name,
                    format!("The route of `{}` has parameters that `{}` does not receive", t.name, m.name),
                );
            }
        }
    }
    common_prefix(ctx, &actions, &routes);
}

/// Default values of `{controller=...}` and `{action=...}` name existing symbols.
fn defaults<'a>(ctx: &mut Ctx<'a, '_>, t: &Template<'a>, controller: TypeRef<'a>) {
    for p in t.parameters() {
        let raw = &t.text[p.range.clone()];
        let Some(eq) = raw.find('=') else { continue };
        let value = raw[eq + 1..].trim_end_matches('}').trim_end_matches('?');
        if value.is_empty() {
            continue;
        }
        let at = t.place(&(p.range.start + eq + 1..p.range.start + eq + 1 + value.len()));
        if p.text.eq_ignore_ascii_case("controller") {
            if find_controller(ctx, controller, value).is_empty() {
                ctx.report("RouteTemplates.SymbolNotResolved", at, format!("There is no controller `{value}`"));
            }
        } else if p.text.eq_ignore_ascii_case("action") {
            let has = actions(controller).iter().any(|a| a.name.eq_ignore_ascii_case(value));
            if !has {
                ctx.report("RouteTemplates.SymbolNotResolved", at, format!("There is no action `{value}`"));
            }
        }
    }
}

/// Literal segments that every action starts with.
fn common_prefix<'a>(ctx: &mut Ctx<'a, '_>, actions: &[MemberRef<'a>], routes: &[(MemberRef<'a>, Template<'a>)]) {
    let relative: Vec<&Template<'a>> = routes.iter().map(|(_, r)| r).filter(|r| !r.is_absolute()).collect();
    let covered = actions.iter().all(|m| routes.iter().any(|(o, _)| o == m));
    if relative.len() < 2 || !covered {
        return;
    }
    let literal = |r: &Template<'a>, i: usize| {
        let s = r.segments.get(i).filter(|s| s.parameters.is_empty())?;
        let text = &r.text[s.range.clone()];
        (!text.is_empty() && !text.contains('[')).then(|| text.to_ascii_lowercase())
    };
    let mut shared = 0;
    while let Some(text) = literal(relative[0], shared) {
        if !relative.iter().all(|r| literal(r, shared).as_ref() == Some(&text)) {
            break;
        }
        shared += 1;
    }
    if shared == 0 {
        return;
    }
    for r in relative {
        let range = r.segments[0].range.start..r.segments[shared - 1].range.end;
        let message = format!("Every action starts with `{}`; it can move to the route of the controller", &r.text[range.clone()]);
        ctx.report("RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute", r.place(&range), message);
    }
}

/// `[controller]` and the like.
fn tokens<'a>(ctx: &mut Ctx<'a, '_>, t: &Template<'a>) {
    let mut i = 0;
    while let Some(open) = t.text[i..].find('[').map(|p| i + p) {
        if t.text[open + 1..].starts_with('[') {
            i = open + 2;
            continue;
        }
        let Some(close) = t.text[open..].find(']').map(|p| open + p) else { return };
        let token = &t.text[open + 1..close];
        if !["controller", "action", "area"].iter().any(|k| k.eq_ignore_ascii_case(token)) && !t.text[..open].contains('{') {
            ctx.report("RouteTemplates.RouteTokenNotResolved", t.place(&(open + 1..close)), format!("There is no token `[{token}]`"));
        }
        i = close + 1;
    }
}

fn endpoints<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) =
        ctx.model.call(node).filter(|m| m.name.starts_with("Map") && m.container.is_named("Microsoft.AspNetCore.Builder", "EndpointRouteBuilderExtensions"))
    else {
        return;
    };
    let args: Vec<Node<'a>> = node.args().filter_map(Node::expr).map(Node::unparen).collect();
    let Some(template) = args.first().and_then(|a| parse(*a)) else { return };
    // Groups pass their parameters on to the endpoints in them.
    if m.name == "MapGroup" {
        check(ctx, &template, None, true);
        return;
    }
    let Some(handler) = args.last().filter(|_| args.len() >= 2).copied() else { return };
    let inputs = if handler.is(Kind::LambdaExpression) {
        handler.params().filter_map(|p| Some(Input { name: p.name()?.text(), ty: ctx.model.declared(p)?.ty, at: Some(p) })).collect::<Vec<_>>()
    } else {
        match ctx.model.member(handler).filter(|m| m.is_method()) {
            Some(m) => inputs(m),
            None => return,
        }
    };
    check(ctx, &template, Some(&inputs), true);
}

/// Another controller by the name used in routes.
fn find_controller<'a>(ctx: &Ctx<'a, '_>, from: TypeRef<'a>, name: &str) -> Vec<TypeRef<'a>> {
    let wanted = format!("{name}Controller");
    let types = from.assembly.types.get().into_iter().flatten().copied();
    types.filter(|t| t.name.eq_ignore_ascii_case(&wanted) && is_controller(ctx, t)).collect()
}

fn mvc_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node).filter(|m| m.container.namespace.starts_with("Microsoft.AspNetCore.Mvc")) else { return };
    let Some(t) = ctx.model.enclosing_type(node).filter(|t| is_controller(ctx, t)) else { return };
    let extension = usize::from(m.is_static() && m.is_extension());
    let argument = |names: &[&str]| {
        node.args().enumerate().find_map(|(i, a)| {
            let name = a.name().map(Node::text).or_else(|| m.params.get(i + extension).map(|p| p.name))?;
            names.contains(&name).then(|| a.expr()).flatten()
        })
    };
    let text = |e: Node<'a>| ctx.model.constant(e).and_then(Const::as_str).filter(|_| e.unparen().is(Kind::StringLiteral)).filter(|s| !s.is_empty());
    let inside = |e: Node<'a>| e.start() + 1..e.end() - 1;
    let controller_name = t.name.strip_suffix("Controller").unwrap_or(t.name);
    let mut found: Vec<(&str, Range<u32>, String)> = Vec::new();
    if matches!(m.name, "View" | "PartialView") && m.container.is_named("Microsoft.AspNetCore.Mvc", "Controller") {
        let id = if m.name == "View" { "Mvc.ViewNotResolved" } else { "Mvc.PartialViewNotResolved" };
        let given = argument(&["viewName"]);
        let action = ctx.model.enclosing_member(node).filter(|m| m.is_method()).map(|m| m.name);
        let (name, at) = match given {
            Some(e) => match text(e) {
                Some(name) => (name, inside(e)),
                None => return,
            },
            None => match (action, node.expr()) {
                (Some(name), Some(callee)) => (name, callee.name().unwrap_or(callee).range()),
                _ => return,
            },
        };
        if !t.is_abstract() && !view_exists(ctx, controller_name, name) {
            found.push((id, at, format!("There is no view `{name}`")));
        } else if m.name == "View" {
            if let (Some(e), Some(path)) = (argument(&["model"]), view_path(ctx, controller_name, name)) {
                if let Some(expected) = model_directive(ctx, &path) {
                    let given = ctx.model.ty(e).strip_nullable();
                    if let Some(def) = given.def() {
                        if def.full_name() != expected.full_name() && !given.has_error() {
                            found.push(("Mvc.InvalidModelType", e.range(), format!("The view expects `{}`, not `{}`", expected.full_name(), def.full_name())));
                        }
                    }
                }
            }
        }
    }
    if m.name == "ViewComponent" && m.container.is_named("Microsoft.AspNetCore.Mvc", "ControllerBase") {
        if let Some(e) = argument(&["viewComponentName"]) {
            if let Some(name) = text(e) {
                let component = find_view_component(ctx, name);
                if component.is_none() {
                    found.push(("Mvc.ViewComponentNotResolved", inside(e), format!("There is no view component `{name}`")));
                } else if !view_component_view_exists(ctx, controller_name, name) {
                    found.push(("Mvc.ViewComponentViewNotResolved", inside(e), format!("There is no view for view component `{name}`")));
                }
            }
        }
    }
    let helper = matches!(m.name, "RedirectToAction" | "RedirectToActionPermanent" | "RedirectToActionPreserveMethod" | "CreatedAtAction" | "AcceptedAtAction")
        || m.name == "Action" && m.container.name == "UrlHelperExtensions";
    if helper {
        let controller = argument(&["controllerName", "controller"]);
        let targets = match controller {
            Some(e) => {
                let Some(name) = text(e) else { return };
                let targets = find_controller(ctx, t, name);
                if targets.is_empty() {
                    found.push(("Mvc.ControllerNotResolved", inside(e), format!("There is no controller `{name}`")));
                }
                targets
            }
            None => vec![t],
        };
        if let Some((e, name)) = argument(&["actionName", "action"]).and_then(|e| Some((e, text(e)?))) {
            let has = |t: &TypeRef<'a>| {
                ctx.project.base_chain(t.self_ty()).filter_map(Ty::def).filter(|d| d.is_source()).any(|d| {
                    actions(d).iter().any(|a| {
                        let renamed = a.attribute("ActionNameAttribute").and_then(|n| n.const_arg(0)).and_then(Const::as_str);
                        // Routing drops the suffix.
                        renamed.unwrap_or(a.name.strip_suffix("Async").unwrap_or(a.name)).eq_ignore_ascii_case(name)
                    })
                })
            };
            if !targets.iter().any(has) {
                found.push(("Mvc.ActionNotResolved", inside(e), format!("There is no action `{name}`")));
            }
        }
        let values = argument(&["routeValues", "values"]).map(Node::unparen).filter(|v| v.is(Kind::AnonymousObjectCreationExpression));
        let area = values.and_then(|v| {
            v.descendants()
                .find(|n| n.is(Kind::AnonymousObjectMember) && n.name().is_some_and(|x| x.text() == "area"))
                .and_then(|n| n.child(Field::Value).or_else(|| n.expr()))
        });
        if let Some((e, name)) = area.and_then(|e| Some((e, text(e)?))) {
            if !ctx.project.info.dir.join("Areas").join(name).is_dir() {
                found.push(("Mvc.AreaNotResolved", inside(e), format!("There is no area `{name}`")));
            }
        }
    }
    for (id, at, message) in found {
        ctx.report(id, at, message);
    }
}

fn view_path<'a>(ctx: &Ctx<'a, '_>, controller: &str, name: &str) -> Option<std::path::PathBuf> {
    let file = if name.ends_with(".cshtml") { name.to_string() } else { format!("{name}.cshtml") };
    let root = &ctx.project.info.dir;
    if let Some(path) = file.strip_prefix("~/").or_else(|| file.strip_prefix('/')) {
        return Some(root.join(path)).filter(|p| p.is_file());
    }
    let within = |base: &std::path::Path| {
        let views = base.join("Views");
        [views.join(controller).join(&file), views.join("Shared").join(&file)].into_iter().find(|p| p.is_file())
    };
    if let Some(p) = within(root) {
        return Some(p);
    }
    let pages = root.join("Pages").join("Shared").join(&file);
    if pages.is_file() {
        return Some(pages);
    }
    let areas = std::fs::read_dir(root.join("Areas")).into_iter().flatten().flatten().map(|e| e.path());
    areas.into_iter().find_map(|base| within(&base))
}

fn view_exists<'a>(ctx: &Ctx<'a, '_>, controller: &str, name: &str) -> bool {
    view_path(ctx, controller, name).is_some()
}

fn master_path<'a>(ctx: &Ctx<'a, '_>, controller: Option<&str>, name: &str) -> Option<std::path::PathBuf> {
    let file = if name.to_ascii_lowercase().ends_with(".master") { name.to_string() } else { format!("{name}.master") };
    let root = &ctx.project.info.dir;
    if let Some(path) = file.strip_prefix("~/").or_else(|| file.strip_prefix('/')) {
        return Some(root.join(path)).filter(|p| p.is_file());
    }
    let within = |base: &std::path::Path| {
        let views = base.join("Views");
        let shared = views.join("Shared").join(&file);
        let own = controller.map(|c| views.join(c).join(&file));
        own.into_iter().chain([shared]).find(|p| p.is_file())
    };
    if let Some(p) = within(root) {
        return Some(p);
    }
    let areas = std::fs::read_dir(root.join("Areas")).into_iter().flatten().flatten().map(|e| e.path());
    areas.into_iter().find_map(|base| within(&base))
}

fn master_exists<'a>(ctx: &Ctx<'a, '_>, controller: Option<&str>, name: &str) -> bool {
    master_path(ctx, controller, name).is_some()
}

/// Master pages named by `Controller.View(view, master)` and by parameters marked `[AspMvcMaster]`.
fn masters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(m) = ctx.model.call(node) else { return };
    let extension = usize::from(m.is_static() && m.is_extension());
    let known = m.name == "View" && m.container.is_named("System.Web.Mvc", "Controller");
    let Some(e) = node.args().enumerate().find_map(|(i, a)| {
        let named = a.name().map(Node::text);
        let param = match named {
            Some(n) => m.params.iter().find(|p| p.name == n),
            None => m.params.get(i + extension),
        }?;
        let by_name = named == Some("masterName") || named.is_none() && param.name == "masterName";
        let annotated = param.attributes.iter().any(|a| a.ty.def().is_some_and(|d| d.name == "AspMvcMasterAttribute"));
        ((known && by_name) || annotated).then(|| a.expr()).flatten()
    }) else {
        return;
    };
    let literal = e.unparen();
    if !literal.is(Kind::StringLiteral) {
        return;
    }
    let Some(name) = ctx.model.constant(e).and_then(Const::as_str).filter(|s| !s.is_empty()) else { return };
    let controller =
        ctx.model.enclosing_type(node).filter(|t| ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is_named("System.Web.Mvc", "Controller", 0)));
    let controller_name = controller.map(|t| t.name.strip_suffix("Controller").unwrap_or(t.name));
    if !master_exists(ctx, controller_name, name) {
        ctx.report("Mvc.MasterpageNotResolved", literal.start() + 1..literal.end() - 1, format!("There is no master page `{name}`"));
    }
}

fn find_view_component<'a>(ctx: &Ctx<'a, '_>, name: &str) -> Option<TypeRef<'a>> {
    let types = ctx.project.types.get()?.iter().copied();
    types.filter(|t| ctx.project.base_chain(t.self_ty()).skip(1).any(|b| b.is_named("Microsoft.AspNetCore.Mvc", "ViewComponent", 0))).find(|t| {
        let renamed = t.attribute("ViewComponentAttribute").and_then(|a| a.named_arg("Name")).and_then(|v| match v {
            cslint_lint::semantic::symbol::AttrValue::Const(c) => c.as_str(),
            _ => None,
        });
        renamed.is_some_and(|n| n.eq_ignore_ascii_case(name)) || t.name.strip_suffix("ViewComponent").is_some_and(|n| n.eq_ignore_ascii_case(name))
    })
}

fn view_component_view_exists<'a>(ctx: &Ctx<'a, '_>, controller: &str, name: &str) -> bool {
    let root = &ctx.project.info.dir;
    let dirs = [
        root.join("Views").join("Shared").join("Components").join(name).join("Default.cshtml"),
        root.join("Views").join(controller).join("Components").join(name).join("Default.cshtml"),
        root.join("Pages").join("Shared").join("Components").join(name).join("Default.cshtml"),
    ];
    if dirs.iter().any(|p| p.is_file()) {
        return true;
    }
    std::fs::read_dir(root.join("Areas")).into_iter().flatten().flatten().any(|e| {
        let views = e.path().join("Views");
        views.join("Shared").join("Components").join(name).join("Default.cshtml").is_file()
            || views.join(controller).join("Components").join(name).join("Default.cshtml").is_file()
    })
}

fn model_directive<'a>(ctx: &Ctx<'a, '_>, path: &std::path::Path) -> Option<TypeRef<'a>> {
    let text = std::fs::read_to_string(path).ok()?;
    let line = text.lines().find_map(|l| l.trim().strip_prefix("@model"))?;
    let name = line.split_whitespace().next()?;
    let short = name.rsplit('.').next()?;
    let mut types = ctx.project.types.get()?.iter().copied();
    types.find(|t| t.name == short && (name == short || t.namespace == name.rsplit_once('.').map_or("", |(n, _)| n)))
}

fn templates_not_resolved<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.name().and_then(|n| n.text().rsplit('.').next()).is_some_and(|n| n.trim_end_matches("Attribute") == "UIHint") {
        return;
    }
    let Some(e) = node.args().next().and_then(Node::expr).map(Node::unparen) else { return };
    if !e.is(Kind::StringLiteral) {
        return;
    }
    let Some(name) = ctx.model.constant(e).and_then(Const::as_str) else { return };
    if name.is_empty() {
        return;
    }
    let file = if name.ends_with(".cshtml") { name.to_string() } else { format!("{name}.cshtml") };
    let root = &ctx.project.info.dir;
    let found = std::fs::read_dir(root.join("Views")).into_iter().flatten().flatten().any(|entry| {
        let dir = entry.path();
        let dir_name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        (dir_name == "editortemplates" || dir_name == "displaytemplates") && dir.join(&file).is_file()
    });
    if !found {
        ctx.report("Mvc.TemplateNotResolved", e.range(), format!("There is no template `{name}`"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaped_braces_do_not_end_a_parameter() {
        assert_eq!(parameter_end(b"{id}", 1), Some(3));
        assert_eq!(parameter_end(b"{id:regex(a{{2}})}", 1), Some(17));
        assert_eq!(parameter_end(b"{id}}", 1), None);
    }

    #[test]
    fn constraints_keep_their_arguments_apart() {
        let p = parameter("{id:range(1,20):int?}", 0..21, 1..20);
        assert_eq!((p.text, p.optional, p.constraints.len()), ("id", true, 2));
        assert_eq!(p.constraints[0].args.as_deref(), Some(&[10..11, 12..14][..]));
        assert_eq!(p.constraints[1].name, "int");
    }

    #[test]
    fn number_types_are_told_apart() {
        assert_eq!(constraint_type("min"), Some("Int64"));
        assert_eq!(constraint_type("alpha"), None);
        assert!(is_known("regex") && !is_known("foo"));
    }
}
