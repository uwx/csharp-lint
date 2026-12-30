//! Compiler warnings about single expressions and declarations.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Model, Sym};
use cslint_lint::semantic::relations::Found;
use cslint_lint::semantic::symbol::{Access, Assembly, AssemblyReference, AttrValue, Const, Flags, MemberKind, MemberRef, Param, Special, TypeKind, TypeRef};
use cslint_lint::semantic::ty::{Ann, Ty, TyKind};
use cslint_lint::syntax::{DirectiveKind, Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_of};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, replace};
use cslint_rules_base::compiler_signatures::{attribute_is, in_unsafe};
use cslint_rules_base::nullable_types::annotations_differ;
use rustc_hash::FxHashSet;
use std::ops::Range;

const TYPES: &[Kind] =
    &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration, Kind::InterfaceDeclaration, Kind::EnumDeclaration, Kind::DelegateDeclaration];

pub const CHECKS: &[Check] = &[
    Check { ids: &["CS1072", "CS1633", "CS1634", "CS1635", "CS1687", "CS1695", "CS1696", "CS1697", "CS1692"], kinds: &[Kind::CompilationUnit], run: pragmas },
    Check { ids: &["CS1592"], kinds: &[Kind::CompilationUnit], run: include_xml },
    Check { ids: &["CS8644"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration, Kind::RecordDeclaration], run: base_interface_nullability },
    Check { ids: &["CS9094", "CS9095"], kinds: &[Kind::AssignmentExpression], run: ref_argument_return },
    Check { ids: &["CS9097"], kinds: &[Kind::AssignmentExpression], run: ref_assign_escape },
    Check { ids: &["CS9208"], kinds: &[Kind::CollectionExpression], run: collection_span },
    Check { ids: &["CS9269"], kinds: &[Kind::Attribute], run: unscoped_ref },
    Check { ids: &["CS9270"], kinds: &[Kind::Attribute], run: intercepts_location },
    Check { ids: &["CS9154", "CS9158", "CS9159"], kinds: &[Kind::Attribute], run: interceptor_signature },
    Check {
        ids: &["CS8880", "CS8881", "CS8882", "CS8883", "CS8884", "CS8885", "CS8886", "CS8887", "CS9016", "CS9017"],
        kinds: &[
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::DestructorDeclaration,
            Kind::LocalFunctionStatement,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
            Kind::AccessorDeclaration,
        ],
        run: hidden_struct_assignment,
    },
    Check { ids: &["CS8860", "CS8981"], kinds: &[Kind::CompilationUnit], run: type_names },
    Check { ids: &["CS0282"], kinds: &[Kind::StructDeclaration], run: split_struct },
    Check { ids: &["CS0251"], kinds: &[Kind::ElementAccessExpression], run: negative_index },
    Check {
        ids: &["CS0458", "CS0464", "CS0675", "CS8073"],
        kinds: &[Kind::BinaryExpression, Kind::AssignmentExpression, Kind::PrefixUnaryExpression],
        run: operators,
    },
    Check { ids: &["CS1058", "CS7095", "CS8359", "CS8360"], kinds: &[Kind::TryStatement], run: catches },
    Check { ids: &["CS1981"], kinds: &[Kind::IsExpression, Kind::IsPatternExpression], run: is_dynamic },
    Check { ids: &["CS8519", "CS8520", "CS8793", "CS8794"], kinds: &[Kind::IsPatternExpression], run: certain_pattern },
    Check { ids: &["CS8509", "CS8524", "CS8655", "CS8846", "CS8847"], kinds: &[Kind::SwitchExpression], run: exhaustive },
    Check { ids: &["CS8094"], kinds: &[Kind::InterpolationAlignment], run: alignment },
    Check { ids: &["CS8123"], kinds: &[Kind::TupleExpression], run: tuple_names },
    Check { ids: &["CS0469"], kinds: &[Kind::GotoStatement], run: goto_case },
    Check { ids: &["CS8424"], kinds: &[Kind::Attribute], run: enumerator_cancellation },
    Check { ids: &["CS9216"], kinds: &[Kind::CompilationUnit], run: converted_lock },
    Check { ids: &["CS1974"], kinds: &[Kind::InvocationExpression], run: dynamic_conditional },
    Check { ids: &["CS8500", "CS9123"], kinds: &[Kind::PointerType, Kind::SizeofExpression, Kind::PrefixUnaryExpression, Kind::FixedStatement], run: pointers },
    Check { ids: &["CS9107", "CS9113", "CS9179"], kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration], run: primary_parameters },
    Check {
        ids: &["CS1066"],
        kinds: &[Kind::MethodDeclaration, Kind::IndexerDeclaration, Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration],
        run: ignored_default,
    },
    Check { ids: &["CS0824"], kinds: &[Kind::ConstructorDeclaration], run: extern_constructor },
    Check { ids: &["CS8851"], kinds: &[Kind::RecordDeclaration], run: record_equality },
    Check { ids: &["CS8656"], kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration], run: defensive_copy },
    Check { ids: &["CS9191", "CS9192", "CS9193", "CS9195"], kinds: &[Kind::Argument], run: reference_arguments },
    Check { ids: &["CS9099", "CS9100"], kinds: &[Kind::LambdaExpression], run: lambda_parameters },
    Check { ids: &["CS9258"], kinds: &[Kind::Identifier], run: field_keyword },
    Check { ids: &["CS1720"], kinds: &[Kind::BinaryExpression], run: null_value_type },
    Check { ids: &["CS9181", "CS9182"], kinds: &[Kind::StructDeclaration], run: inline_array },
    Check { ids: &["CS0657", "CS0658", "CS1645", "CS8371"], kinds: &[Kind::AttributeList], run: attribute_target },
    Check { ids: &["CS0435", "CS0437"], kinds: &[Kind::CompilationUnit], run: conflicting_names },
    Check { ids: &["CS8020"], kinds: &[Kind::CompilationUnit], run: unused_extern_aliases },
    Check { ids: &["CS8018"], kinds: &[Kind::CompilationUnit], run: doc_crefs },
    Check { ids: &["CS2029"], kinds: &[Kind::CompilationUnit], run: define_constants },
    Check { ids: &["CS0811"], kinds: &[Kind::CompilationUnit], run: debug_name_too_long },
    Check { ids: &["CS8029"], kinds: &[Kind::CompilationUnit], run: long_local_names },
    Check { ids: &["CS1927", "CS2002", "CS7033"], kinds: &[Kind::CompilationUnit], run: project_options },
    Check { ids: &["CS8105"], kinds: &[Kind::CompilationUnit], run: public_signing_attributes },
    Check { ids: &["CS3013", "CS7090"], kinds: &[Kind::CompilationUnit], run: added_modules },
    Check { ids: &["CS1685"], kinds: &[Kind::CompilationUnit], run: duplicate_predefined },
    Check { ids: &["CS1701", "CS1702"], kinds: &[Kind::CompilationUnit], run: unified_references },
    Check { ids: &["CS1762"], kinds: &[Kind::CompilationUnit], run: indirect_embedded },
];

fn first_file<'a>(ctx: &Ctx<'a, '_>) -> bool {
    ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file))
}

fn project_property<'a>(ctx: &'a Ctx, name: &str) -> &'a str {
    ctx.project.info.properties.get(&name.to_ascii_lowercase()).map_or("", String::as_str)
}

fn is_true_property<'a>(ctx: &Ctx<'a, '_>, name: &str) -> bool {
    matches!(project_property(ctx, name).to_ascii_lowercase().as_str(), "true" | "enable" | "yes" | "on")
}

fn assembly_attributes<'a>(file: &'a cslint_lint::syntax::SourceFile) -> impl Iterator<Item = Node<'a>> {
    file.root()
        .find_all(Kind::AttributeList)
        .filter(|l| l.first_leaf().next_leaf().map(Node::text) == Some("assembly"))
        .flat_map(|l| l.find_all(Kind::Attribute))
}

fn project_options<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !first_file(ctx) {
        return;
    }
    let at = node.first_leaf();
    if project_property(ctx, "outputtype").eq_ignore_ascii_case("module")
        && !is_true_property(ctx, "nowin32manifest")
        && (!project_property(ctx, "applicationmanifest").trim().is_empty() || !project_property(ctx, "win32manifest").trim().is_empty())
    {
        ctx.report("CS1927", at, "A manifest only applies to an assembly, not a module");
    }
    if let Some(duplicate) = ctx.project.info.duplicate_sources.first() {
        let name = duplicate.file_name().map_or_else(|| duplicate.display().to_string(), |n| n.to_string_lossy().into_owned());
        ctx.report("CS2002", at, format!("Source file `{name}` is specified more than once"));
    }
    let has_key = ["keyoriginatorfile", "assemblyoriginatorkeyfile", "keyfile", "publickey", "keycontainer", "cryptokeyfile"]
        .iter()
        .any(|name| !project_property(ctx, name).trim().is_empty());
    let delay_attribute = ctx.project.files.iter().flat_map(|f| assembly_attributes(f)).any(|a| {
        matches!(a.name().map(Node::text), Some("AssemblyDelaySign" | "AssemblyDelaySignAttribute"))
            && a.args().any(|x| x.expr().and_then(|e| ctx.model.constant(e).and_then(cslint_lint::semantic::symbol::Const::as_bool)) == Some(true))
    });
    let key_attribute = ctx
        .project
        .files
        .iter()
        .flat_map(|f| assembly_attributes(f))
        .any(|a| matches!(a.name().map(Node::text), Some("AssemblyKeyFile" | "AssemblyKeyFileAttribute" | "AssemblyKeyName" | "AssemblyKeyNameAttribute")));
    if !is_true_property(ctx, "publicsign") && (is_true_property(ctx, "delaysign") || delay_attribute) && !has_key && !key_attribute {
        ctx.report("CS7033", at, "Delay signing needs a key file or public key");
    }
}

fn public_signing_attributes<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    if !is_true_property(ctx, "publicsign") {
        return;
    }
    let found: Vec<Node<'a>> = assembly_attributes(ctx.file)
        .filter(|a| matches!(a.name().map(Node::text), Some("AssemblyKeyFile" | "AssemblyKeyFileAttribute" | "AssemblyKeyName" | "AssemblyKeyNameAttribute")))
        .filter_map(|a| a.name())
        .collect();
    for name in found {
        ctx.report("CS8105", name, "Public signing ignores this key attribute");
    }
}

fn debug_name_too_long<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let props = &ctx.project.info.properties;
    let debug_type = props.get("debugtype").map(|v| v.to_ascii_lowercase()).unwrap_or_default();
    if !matches!(debug_type.as_str(), "full" | "pdbonly") || props.get("debugsymbols").is_some_and(|v| v.eq_ignore_ascii_case("false")) {
        return;
    }
    let long = node.find_all(Kind::UsingDirective).any(|u| {
        let Some(alias) = u.name() else { return false };
        let target = u.ty().map(Node::text).unwrap_or("");
        let encoded = format!("A{} U{}", alias.text(), target);
        encoded.len() > 2046
    });
    if !long {
        return;
    }
    let at = node.walk().find(|n| n.is(Kind::MethodDeclaration) || n.is(Kind::AccessorDeclaration)).and_then(|n| n.name()).unwrap_or_else(|| node.first_leaf());
    ctx.report("CS0811", at, "A fully qualified debug name is too long for PDB information");
}

fn define_constants<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !ctx.project.files.first().is_some_and(|f| std::ptr::eq(*f, ctx.file)) {
        return;
    }
    let Some(defines) = ctx.project.info.properties.get("defineconstants") else { return };
    let valid = |name: &str| {
        let mut chars = name.chars();
        chars.next().is_some_and(|c| c == '_' || c.is_alphabetic()) && chars.all(|c| c == '_' || c.is_alphanumeric())
    };
    if defines.split(';').map(str::trim).any(|name| !name.is_empty() && !name.contains('$') && !valid(name)) {
        ctx.report("CS2029", node.first_leaf(), "A `DefineConstants` value is not a valid identifier");
    }
}

/// The code of `#pragma` directives, with positions.
fn pragmas<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut checksums: Vec<(String, String, String)> = Vec::new();
    let file = ctx.file;
    for d in file.directives.iter().filter(|d| d.active && d.kind == DirectiveKind::Line) {
        let first = d.argument.split_whitespace().next().unwrap_or("");
        if first == "hidden" || first == "default" {
            continue;
        }
        match first.parse::<u32>() {
            Ok(n) if n > 16_707_565 => ctx.report("CS1687", d.start..d.end, "This line number is beyond the 16,707,565 that debug information can represent"),
            Ok(n) if n >= 1 => {}
            _ => ctx.report("CS1692", d.start..d.end, "A line number, `hidden` or `default` belongs here"),
        }
    }
    for d in file.directives.iter().filter(|d| d.active && d.kind == DirectiveKind::Pragma) {
        let text = file.slice(d.start..d.end);
        let line = text.split("//").next().unwrap_or(text).trim_end();
        let words: Vec<(usize, &str)> = line.split_whitespace().map(|w| (w.as_ptr() as usize - line.as_ptr() as usize, w)).collect();
        // `# pragma` has the name on its own.
        let first = words.iter().position(|(_, w)| w.ends_with("pragma")).map_or(words.len(), |i| i + 1);
        let at = |i: usize| -> Range<u32> {
            match words.get(first + i) {
                Some((from, w)) => d.start + *from as u32..d.start + (from + w.len()) as u32,
                None => d.start + line.len() as u32..d.start + line.len() as u32,
            }
        };
        match words.get(first).map(|(_, w)| *w) {
            Some("warning") => {
                let state = words.get(first + 1).map(|(_, w)| *w);
                if !matches!(state, Some("disable" | "restore")) {
                    ctx.report("CS1634", at(1), "`disable` or `restore` has to follow");
                    continue;
                }
                let Some((from, _)) = words.get(first + 2) else { continue };
                // Codes are separated by commas.
                let mut position = *from;
                let mut rest = &line[position..];
                let mut codes: Vec<(String, Range<u32>)> = Vec::new();
                loop {
                    let code = rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len());
                    let gap = rest[code..].len() - rest[code..].trim_start().len();
                    if code > 0 {
                        let start = d.start + position as u32;
                        codes.push((rest[..code].to_string(), start..start + code as u32));
                    }
                    position += code + gap;
                    rest = &rest[code + gap..];
                    let Some(next) = rest.strip_prefix(',').filter(|_| code > 0) else { break };
                    let gap = next.len() - next.trim_start().len();
                    position += 1 + gap;
                    rest = next.trim_start();
                    if rest.is_empty() {
                        break;
                    }
                }
                if rest.starts_with('"') {
                    let from = d.start + position as u32;
                    ctx.report("CS1072", from..from + rest.len() as u32, "The number or name of a warning belongs here");
                } else if !rest.is_empty() {
                    let from = d.start + position as u32;
                    ctx.report("CS1696", from..from + rest.len() as u32, "Only a comment can follow the list; separate codes with commas");
                } else if state == Some("restore") {
                    for (code, at) in codes {
                        let normalized = if code.bytes().all(|b| b.is_ascii_digit()) { format!("CS{:0>4}", code) } else { code.clone() };
                        if ctx.project.info.no_warn.contains(&normalized) {
                            ctx.report("CS1635", at, format!("`{normalized}` is disabled for the whole project, so this cannot restore it"));
                        }
                    }
                }
            }
            Some("checksum") => {
                let quoted = |i: usize| words.get(first + i).is_some_and(|(_, w)| w.len() > 1 && w.starts_with('"') && w.ends_with('"'));
                if let Some(bad) = (1..=3).find(|i| !quoted(*i)) {
                    ctx.report("CS1695", at(bad), "A checksum needs a file name, an algorithm GUID and the bytes, all in quotes");
                    continue;
                }
                let part = |i: usize| words[first + i].1.to_ascii_lowercase();
                let sum = (words[first + 1].1.to_string(), part(2), part(3));
                if checksums.iter().any(|(name, a, b)| *name == sum.0 && (*a != sum.1 || *b != sum.2)) {
                    ctx.report("CS1697", d.start..d.end, "The file has another checksum above");
                } else {
                    checksums.push(sum);
                }
            }
            _ => ctx.report("CS1633", at(0), "The compiler knows no such `#pragma`"),
        }
    }
}

fn type_names<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    for n in root.walk() {
        let named = n.is_any(TYPES) || n.is(Kind::TypeParameter) || n.is(Kind::UsingDirective);
        let Some(name) = named.then(|| n.name()).flatten() else { continue };
        let text = name.text();
        if text == "record" {
            ctx.report("CS8860", name, "`record` reads like the keyword");
        } else if !text.is_empty() && text.bytes().all(|b| b.is_ascii_lowercase()) {
            ctx.report("CS8981", name, format!("The language may reserve all-lowercase names such as `{text}`"));
        }
    }
}

fn split_struct<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(t), Some(name)) = (ctx.model.type_at(node), node.name()) else { return };
    let Some(decls) = t.decls.get().filter(|d| d.len() > 1 && d.first() == Some(&node)) else { return };
    let stored = |m: &&MemberRef<'a>| !m.is_static() && !m.is_const() && (m.is_field() || m.is_property() && m.flags.has(Flags::AUTO));
    let holders = decls.iter().filter(|d| t.members().all.iter().filter(stored).any(|m| m.decl.is_some_and(|f| d.contains(f)))).count();
    if holders > 1 {
        ctx.report("CS0282", name, format!("The parts of `{}` leave the order of its fields open", t.name));
    }
}

fn negative_index<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.expr().is_some_and(|e| matches!(ctx.model.ty(e).kind, TyKind::Array(_, 1))) {
        return;
    }
    let indices: Vec<Node<'a>> = node.args().filter_map(Node::expr).filter(|e| ctx.model.constant(*e).and_then(Const::as_int).is_some_and(|i| i < 0)).collect();
    for i in indices {
        ctx.report("CS0251", i, "Array indices start at zero");
    }
}

/// `null`, or a nullable value type without a value.
fn is_null<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> bool {
    let node = node.unparen();
    if ctx.model.constant(node) == Some(&Const::Null) {
        return true;
    }
    let nullable = ctx.model.ty(node).nullable_underlying().is_some();
    nullable && (node.is(Kind::DefaultExpression) || node.is(Kind::CastExpression) && node.expr().is_some_and(|e| is_null(ctx, e)))
}

/// Bits that a sign extension may have set without anyone asking for it.
fn extended_bits<'a>(ctx: &Ctx<'a, '_>, node: Node<'a>) -> u64 {
    let node = node.unparen();
    if ctx.model.constant(node).is_some() || !node.is(Kind::CastExpression) {
        return 0;
    }
    node.expr().map_or(0, |e| widened_bits(extended_bits(ctx, e), ctx.model.ty(e), ctx.model.ty(node)))
}

fn width<'a>(ty: Ty<'a>) -> Option<(u32, bool)> {
    Some(match ty.strip_nullable().special() {
        Special::SByte => (8, true),
        Special::Byte => (8, false),
        Special::Int16 => (16, true),
        Special::UInt16 | Special::Char => (16, false),
        Special::Int32 => (32, true),
        Special::UInt32 => (32, false),
        Special::Int64 => (64, true),
        Special::UInt64 => (64, false),
        _ => return None,
    })
}

fn widened_bits<'a>(bits: u64, from: Ty<'a>, to: Ty<'a>) -> u64 {
    let (Some((from, signed)), Some((to, _))) = (width(from), width(to)) else { return 0 };
    let mask = |w: u32| if w == 64 { u64::MAX } else { (1 << w) - 1 };
    if to <= from { bits & mask(to) } else { bits | if signed { mask(to) & !mask(from) } else { 0 } }
}

fn operators<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.model.member(node).is_some_and(|m| m.container.is_source() && !node.is(Kind::AssignmentExpression))
        && !matches!(node.op(), "==" | "!=" | "<" | ">" | "<=" | ">=")
    {
        return;
    }
    if node.is(Kind::PrefixUnaryExpression) {
        if matches!(node.op(), "-" | "+" | "~" | "!") && node.expr().is_some_and(|e| is_null(ctx, e) && ctx.model.ty(e).nullable_underlying().is_some()) {
            ctx.report("CS0458", node, "An operator applied to `null` gives `null`");
        }
        return;
    }
    let (Some(l), Some(r)) = (node.left(), node.right()) else { return };
    let compound = node.is(Kind::AssignmentExpression);
    let op = if compound { node.op().trim_end_matches('=') } else { node.op() };
    let (a, b) = (ctx.model.ty(l), ctx.model.ty(r));
    let absent = [(l, b), (r, a)].into_iter().find(|(e, _)| is_null(ctx, *e)).map(|(_, other)| other);
    if let Some(other) = absent {
        let value = other.strip_nullable();
        let plain = value.is_numeric() || value.is_enum();
        match op {
            "+" | "-" | "*" | "/" | "%" | "<<" | ">>" | ">>>" | "^" | "&" | "|" if plain => {
                ctx.report("CS0458", node, "An operator applied to `null` gives `null`")
            }
            "<" | ">" | "<=" | ">=" if value.is_value_type() && !value.is_type_param() => ctx.report("CS0464", node, "A comparison with `null` is never true"),
            "==" | "!=" if value.is_known() && value.is_value_type() && !value.is_type_param() && other.nullable_underlying().is_none() => {
                let custom = !plain && !value.is_bool() && value.def().is_some_and(|d| !d.members().named("op_Equality").is_empty());
                if custom {
                    ctx.report("CS8073", node, format!("This is always {}: `{}` cannot be `null`", op == "!=", value.display()));
                }
            }
            _ => {}
        }
        return;
    }
    if op == "|" && width(a).is_some() && width(b).is_some() {
        let ty = if compound { a } else { ctx.model.ty(node) };
        let (left, right) = (widened_bits(extended_bits(ctx, l), a, ty), widened_bits(extended_bits(ctx, r), b, ty));
        let left = if ctx.model.constant(l).is_some() || compound { 0 } else { left };
        let right = if ctx.model.constant(r).is_some() { 0 } else { right };
        let surprising = left | right;
        let constant = [l, r].into_iter().find_map(|e| ctx.model.constant(e)).and_then(Const::as_int);
        if left != right && constant.is_none_or(|c| !matches!(c as u64 & surprising, 0) && c as u64 & surprising != surprising) {
            ctx.report("CS0675", node, "Sign extension sets the upper bits of an operand; convert to the unsigned type of the same size first");
        }
    }
}

fn catches<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let clauses: Vec<Node<'a>> = node.find_all(Kind::CatchClause).collect();
    let mut everything = false;
    for c in &clauses {
        let declared = c.find(Kind::CatchDeclaration);
        let filter = c.find(Kind::CatchFilterClause);
        if everything && declared.is_none() && filter.is_none() {
            ctx.report("CS1058", c.first_leaf(), "The `catch` before this one takes every exception");
        }
        let general = declared.and_then(Node::ty).is_some_and(|t| ctx.model.ty(t).is_named("System", "Exception", 0));
        everything |= general && filter.is_none();
        let Some(condition) = filter.and_then(|f| f.expr().or_else(|| f.condition()).or_else(|| f.first_named())) else { continue };
        match ctx.model.constant(condition) {
            Some(Const::Bool(true)) => ctx.report("CS7095", condition, "The filter always lets the exception through"),
            Some(Const::Bool(false)) if clauses.len() == 1 && !node.has(Kind::FinallyClause) => {
                ctx.report("CS8360", condition, "The filter never matches, so the `try` does nothing");
            }
            Some(Const::Bool(false)) => ctx.report("CS8359", condition, "The filter never matches, so the `catch` does nothing"),
            _ => {}
        }
    }
}

fn is_dynamic<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let tested = node.ty().or_else(|| node.child(Field::Pattern));
    if tested.is_some_and(|t| t.text() == "dynamic") {
        ctx.report("CS1981", node, "`is dynamic` means the same as `is object`");
    }
}

/// One representative of the values a type can have.
#[derive(Clone, Debug, PartialEq)]
enum Sample {
    Null,
    Known(Const),
    /// An enum value without a name.
    Unnamed(i128),
    /// Something no pattern singles out.
    Other,
    /// Anything but `null`, so that tests for a derived type are open.
    Any,
    Tuple(Vec<Sample>),
}

/// Collects the constants patterns compare with.
fn mentioned<'a>(ctx: &Ctx<'a, '_>, patterns: &[Node<'a>]) -> Vec<Const> {
    let mut found: Vec<Const> = Vec::new();
    for p in patterns.iter().flat_map(|p| p.walk()).filter(|n| n.is_any(&[Kind::ConstantPattern, Kind::RelationalPattern])) {
        if let Some(c) = p.expr().or_else(|| p.last_named()).and_then(|e| ctx.model.constant(e)) {
            if !found.contains(c) {
                found.push(c.clone());
            }
        }
    }
    found
}

fn samples<'a>(ty: Ty<'a>, constants: &[Const], annotated: bool) -> Vec<Sample> {
    if let Some(inner) = ty.nullable_underlying() {
        let mut all = samples(inner, constants, annotated);
        all.push(Sample::Null);
        return all;
    }
    if let Some(elements) = ty.tuple_elements() {
        let mut all = vec![Vec::new()];
        for e in elements {
            let each = samples(*e, constants, annotated);
            if all.len() * each.len() > 4096 {
                return vec![];
            }
            all = all.iter().flat_map(|head| each.iter().map(move |s| [head.as_slice(), std::slice::from_ref(s)].concat())).collect();
        }
        return all.into_iter().map(Sample::Tuple).collect();
    }
    if ty.is_bool() {
        return vec![Sample::Known(Const::Bool(true)), Sample::Known(Const::Bool(false))];
    }
    let numbers = constants.iter().filter_map(|c| if let Const::Int(i) = c { Some(*i) } else { None });
    if let Some(d) = ty.def().filter(|d| d.is_enum()) {
        let named: Vec<i128> = d.members().all.iter().filter_map(|m| m.constant().and_then(Const::as_int)).collect();
        let mut all: Vec<Sample> = Vec::new();
        for n in &named {
            let s = Sample::Known(Const::Int(*n));
            if !all.contains(&s) {
                all.push(s);
            }
        }
        let (low, high) = d.enum_underlying().range().unwrap_or((i128::from(i32::MIN), i128::from(i32::MAX)));
        let near = numbers.flat_map(|n| [n - 1, n, n + 1]).chain([low, high]);
        for n in near.filter(|n| (low..=high).contains(n) && !named.contains(n)) {
            if !all.contains(&Sample::Unnamed(n)) {
                all.push(Sample::Unnamed(n));
            }
        }
        return all;
    }
    if let Some((low, high)) = ty.special().range() {
        let mut all: Vec<i128> = numbers.flat_map(|n| [n - 1, n, n + 1]).chain([low, high]).filter(|n| (low..=high).contains(n)).collect();
        all.sort_unstable();
        all.dedup();
        return all.into_iter().map(|n| Sample::Known(Const::Int(n))).collect();
    }
    let mut all: Vec<Sample> = Vec::new();
    if ty.is_string() {
        all.extend(constants.iter().filter(|c| matches!(c, Const::Str(_))).cloned().map(Sample::Known));
    }
    all.push(Sample::Other);
    if ty.is_reference_type() && !(annotated && ty.ann == Ann::NotNull) || ty.is_type_param() {
        all.push(Sample::Null);
    }
    all
}

/// Whether the pattern matches, unless that depends on more than the sample.
fn matches_sample<'a>(ctx: &Ctx<'a, '_>, pattern: Node<'a>, value: &Sample, ty: Ty<'a>) -> Option<bool> {
    let of_type = |t: Node<'a>| {
        let tested = ctx.model.ty(t);
        let own = ty.strip_nullable();
        if *value == Sample::Null {
            Some(false)
        } else if tested.same(own) || tested.is_object() || ctx.project.derives_from(own, tested) {
            Some(true)
        } else if own.is_value_type() || *value == Sample::Any {
            None
        } else {
            // Some value has another type.
            Some(false)
        }
    };
    match pattern.kind() {
        Kind::ParenthesizedPattern => matches_sample(ctx, pattern.first_named()?, value, ty),
        Kind::DiscardPattern => Some(true),
        Kind::VarPattern => pattern.walk().all(|n| n.text() != "(").then_some(true),
        Kind::NegatedPattern => matches_sample(ctx, pattern.first_named()?, value, ty).map(|m| !m),
        Kind::AndPattern | Kind::OrPattern => {
            let decided = pattern.is(Kind::OrPattern);
            let results: Vec<Option<bool>> = pattern.named().map(|p| matches_sample(ctx, p, value, ty)).collect();
            if results.contains(&Some(decided)) { Some(decided) } else { results.iter().all(Option::is_some).then_some(!decided) }
        }
        Kind::TypePattern | Kind::DeclarationPattern => of_type(pattern.ty().or_else(|| pattern.first_named())?),
        Kind::ConstantPattern => {
            let e = pattern.expr().or_else(|| pattern.first_named())?;
            if ctx.model.is_type_name(e) {
                return of_type(e);
            }
            let c = ctx.model.constant(e)?;
            Some(match value {
                Sample::Null => *c == Const::Null,
                Sample::Known(v) => v == c,
                Sample::Unnamed(n) => c.as_int() == Some(*n),
                Sample::Other => false,
                Sample::Any if *c == Const::Null => false,
                Sample::Any => return None,
                Sample::Tuple(_) => return None,
            })
        }
        Kind::RelationalPattern => {
            let bound = ctx.model.constant(pattern.expr().or_else(|| pattern.last_named())?)?.as_int()?;
            let n = match value {
                Sample::Known(v) => v.as_int()?,
                Sample::Unnamed(n) => *n,
                Sample::Null => return Some(false),
                _ => return None,
            };
            Some(match pattern.first_leaf().text() {
                "<" => n < bound,
                "<=" => n <= bound,
                ">" => n > bound,
                _ => n >= bound,
            })
        }
        Kind::RecursivePattern => {
            if *value == Sample::Null {
                return Some(false);
            }
            let typed = pattern.ty().map_or(Some(true), of_type)?;
            if !typed {
                return Some(false);
            }
            if pattern.find(Kind::PropertyPatternClause).is_some_and(|c| c.first_named().is_some()) {
                return None;
            }
            let Some(parts) = pattern.find(Kind::PositionalPatternClause) else { return Some(true) };
            let (Sample::Tuple(values), Some(types)) = (value, ty.tuple_elements()) else { return None };
            let patterns: Vec<Node<'a>> = parts.named().filter_map(|s| if s.is(Kind::Subpattern) { s.child(Field::Pattern) } else { Some(s) }).collect();
            if patterns.len() != values.len() {
                return None;
            }
            let results: Vec<Option<bool>> = patterns.iter().zip(values).zip(types).map(|((p, v), t)| matches_sample(ctx, *p, v, *t)).collect();
            if results.contains(&Some(false)) { Some(false) } else { results.iter().all(Option::is_some).then_some(true) }
        }
        _ => None,
    }
}

fn certain_pattern<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(pattern)) =
        (node.expr(), node.child(Field::Pattern).map(|p| if p.is(Kind::ParenthesizedPattern) { p.first_named().unwrap_or(p) } else { p }))
    else {
        return;
    };
    let ty = ctx.model.ty(e);
    if !ty.is_known() || ty.has_error() {
        return;
    }
    if let Some(c) = ctx.model.constant(e).filter(|c| **c != Const::Null) {
        match matches_sample(ctx, pattern, &Sample::Known(c.clone()), ty) {
            Some(true) if pattern.is(Kind::ConstantPattern) => ctx.report("CS8520", node, "The constant is the one it is compared with"),
            Some(true) if !pattern.is_any(&[Kind::VarPattern, Kind::DiscardPattern, Kind::TypePattern, Kind::DeclarationPattern]) => {
                ctx.report("CS8793", node, "The constant always matches this pattern");
            }
            Some(false) => ctx.report("CS8519", node, "The constant never matches this pattern"),
            _ => {}
        }
        return;
    }
    if !pattern.is_any(&[Kind::AndPattern, Kind::OrPattern, Kind::NegatedPattern]) {
        return;
    }
    let mut all = samples(ty, &mentioned(ctx, &[pattern]), false);
    if !ty.is_value_type() {
        all.push(Sample::Any);
    }
    if !all.is_empty() && all.iter().all(|s| matches_sample(ctx, pattern, s, ty) == Some(true)) {
        ctx.report("CS8794", node, format!("Every `{}` matches this pattern", ty.display()));
    }
}

fn exhaustive<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let (Some(e), Some(keyword)) = (node.expr(), node.children().find(|c| c.text() == "switch")) else { return };
    let ty = ctx.model.ty(e);
    let arms: Vec<(Node<'a>, bool)> =
        node.find_all(Kind::SwitchExpressionArm).filter_map(|a| a.child(Field::Pattern).map(|p| (p, a.has(Kind::WhenClause)))).collect();
    if !ty.is_known() || ty.has_error() || arms.is_empty() {
        return;
    }
    let patterns: Vec<Node<'a>> = arms.iter().map(|(p, _)| *p).collect();
    let nullable = ctx.model.nullable_at(node).warnings;
    let constants = mentioned(ctx, &patterns);
    // A pattern that looks for `null` shows that it may arrive after all.
    let mut all = samples(ty, &constants, !constants.contains(&Const::Null));
    if !nullable {
        all.retain(|s| *s != Sample::Null);
    }
    let missed = |conditional: bool| -> Option<Vec<&Sample>> {
        let mut left = Vec::new();
        for s in &all {
            let results: Vec<Option<bool>> = arms.iter().filter(|(_, when)| conditional || !when).map(|(p, _)| matches_sample(ctx, *p, s, ty)).collect();
            if results.contains(&Some(true)) {
                continue;
            }
            if results.contains(&None) {
                return None;
            }
            left.push(s);
        }
        Some(left)
    };
    let (Some(never), Some(maybe)) = (missed(true), missed(false)) else { return };
    fn has(s: &Sample, wanted: &dyn Fn(&Sample) -> bool) -> bool {
        wanted(s) || matches!(s, Sample::Tuple(parts) if parts.iter().any(|p| has(p, wanted)))
    }
    let null = |s: &Sample| has(s, &|x| *x == Sample::Null);
    let unnamed = |s: &Sample| has(s, &|x| matches!(x, Sample::Unnamed(_)));
    if never.iter().any(|s| !null(s) && !unnamed(s)) {
        ctx.report("CS8509", keyword, "Some values match none of the arms");
    } else if never.iter().any(|s| unnamed(s) && !null(s)) {
        ctx.report("CS8524", keyword, "Enum values without a name match none of the arms");
    } else if !never.is_empty() {
        ctx.report("CS8655", keyword, "`null` matches none of the arms");
    } else if maybe.iter().any(|s| !null(s) && !unnamed(s)) {
        ctx.report("CS8846", keyword, "Some values only match arms whose `when` may refuse them");
    } else if maybe.iter().any(|s| null(s)) {
        ctx.report("CS8847", keyword, "`null` only matches arms whose `when` may refuse it");
    }
}

fn alignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(e) = node.expr() else { return };
    if ctx.model.constant(e).and_then(Const::as_int).is_some_and(|n| n.unsigned_abs() > 32767) {
        ctx.report("CS8094", e, "This alignment produces a very long string");
    }
}

fn tuple_names<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let TyKind::Tuple(..) = ctx.model.converted(node).kind else { return };
    let target = ctx.model.converted(node);
    let names = tuple_element_names(target);
    let ignored: Vec<Node<'a>> = node
        .args()
        .chain(node.find_all(Kind::Argument))
        .enumerate()
        .filter_map(|(i, a)| a.name().map(|n| (i, n)))
        .filter(|(i, n)| names.get(*i).is_some_and(|t| t.is_none_or(|t| t != n.text())))
        .map(|(_, n)| n)
        .collect();
    for n in ignored {
        ctx.report("CS8123", n, format!("The target type decides the names, so `{}` is lost", n.text()));
    }
}

fn tuple_element_names<'a>(ty: Ty<'a>) -> Vec<Option<&'a str>> {
    match ty.kind {
        TyKind::Tuple(elements, names) => (0..elements.len()).map(|i| names.get(i).copied().flatten()).collect(),
        _ => vec![],
    }
}

fn goto_case<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(value) = node.expr().filter(|_| node.has(Kind::KwCase)) else { return };
    let governing = node.ancestor(Kind::SwitchStatement).and_then(|s| s.condition().or_else(|| s.expr()));
    let (Some(target), Some(c)) = (governing.map(|g| ctx.model.ty(g).strip_nullable()), ctx.model.constant(value)) else { return };
    let from = ctx.model.ty(value);
    if from.is_integral() && target.is_integral() && !from.same(target) && ctx.project.implicit(from, Some(c), target).is_none() {
        ctx.report("CS0469", node, format!("This value does not convert to `{}` by itself", target.display()));
    }
}

fn enumerator_cancellation<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.name().is_some_and(|n| matches!(n.text().rsplit('.').next(), Some("EnumeratorCancellation" | "EnumeratorCancellationAttribute"))) {
        return;
    }
    let Some(parameter) = node.ancestor(Kind::Parameter) else { return };
    let Some(owner) = parameter.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::LocalFunctionStatement)) else { return };
    let token = parameter.ty().is_some_and(|t| ctx.model.ty(t).is_named("System.Threading", "CancellationToken", 0));
    let stream = owner.ty().is_some_and(|t| ctx.model.ty(t).is_named("System.Collections.Generic", "IAsyncEnumerable", 1));
    let iterator = owner.has_modifier("async") && owner.body().is_some_and(|b| b.walk_same_function().any(|n| n.is(Kind::YieldStatement)));
    if !(token && stream && iterator) {
        ctx.report("CS8424", node, "This only has an effect on the token of an async iterator that returns `IAsyncEnumerable`");
    }
}

fn converted_lock<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let is_lock = |t: Ty<'a>| t.is_named("System.Threading", "Lock", 0);
    let mut found: Vec<Node<'a>> = ctx
        .model
        .nodes()
        .filter(|(n, i)| is_lock(i.ty) && n.kind().is_expression() && !ctx.model.is_type_name(*n) && !n.parent().is_some_and(|p| p.name() == Some(*n)))
        .filter(|(n, _)| {
            let converted = ctx.model.converted(*n);
            let cast = n.outer_paren().parent().filter(|p| p.is_any(&[Kind::CastExpression, Kind::AsExpression]));
            let target = cast.map_or(converted, |c| ctx.model.ty(c));
            let compared = n.parent().is_some_and(|p| p.is_any(&[Kind::BinaryExpression, Kind::Interpolation]));
            target.is_known() && !target.has_error() && !target.is_type_param() && !is_lock(target) && !compared
        })
        .map(|(n, _)| n)
        .collect();
    found.sort_by_key(|n| n.id());
    for n in found {
        ctx.report("CS9216", n, "Locking a `Lock` through another type uses a monitor instead");
    }
}

fn dynamic_conditional<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !node.args().any(|a| a.expr().is_some_and(|e| ctx.model.ty(e).is_dynamic())) {
        return;
    }
    let Some(callee) = node.expr() else { return };
    let (name, owner) = match callee.kind() {
        Kind::Identifier => (callee, ctx.model.enclosing_type(node).map(|t| t.self_ty())),
        Kind::MemberAccessExpression => {
            let Some(name) = callee.name() else { return };
            (name, callee.expr().map(|e| if let Sym::Type(t) = ctx.model.sym(e) { t.self_ty() } else { ctx.model.ty(e) }))
        }
        _ => return,
    };
    let Some(owner) = owner.filter(|t| t.is_known() && !t.is_dynamic()) else { return };
    let count = node.args().count();
    let applicable = |m: MemberRef<'a>| {
        m.is_method()
            && m.params.iter().filter(|p| !p.is_optional() && !p.is_params()).count() <= count
            && (count <= m.params.len() || m.params.last().is_some_and(Param::is_params))
    };
    if ctx.project.lookup(owner, name.text()).iter().any(|f| applicable(f.member) && f.member.attribute("ConditionalAttribute").is_some()) {
        ctx.report("CS1974", node, format!("This fails at run time if `{}` is left out of the build", name.text()));
    }
}

/// The garbage collector has to know about values of the type.
fn null_value_type<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !matches!(node.op(), "==" | "!=") {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let other = if left.is(Kind::NullLiteral) {
        right
    } else if right.is(Kind::NullLiteral) {
        left
    } else {
        return;
    };
    let ty = ctx.model.ty(other);
    if ty.is_known() && !ty.has_error() && ty.is_value_type() && ty.nullable_underlying().is_none() && !ty.is_type_param() {
        ctx.report("CS1720", node, format!("`{}` can never be `null`", ty.display()));
    }
}

fn is_managed<'a>(ty: Ty<'a>, depth: u32) -> bool {
    if ty.is_pointer() || matches!(ty.kind, TyKind::FnPointer(_)) || !ty.is_known() || ty.is_void() {
        return false;
    }
    if let TyKind::Param(p) = ty.kind {
        return !p.constraints().unmanaged;
    }
    if let Some(elements) = ty.tuple_elements() {
        return elements.iter().any(|e| is_managed(*e, depth + 1));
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
            .any(|m| is_managed(m.ty, depth + 1))
}

fn pointers<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let managed = |ty: Ty<'a>| (is_managed(ty, 0)).then(|| format!("`{}` holds references the garbage collector may move", ty.display()));
    match node.kind() {
        Kind::PointerType | Kind::SizeofExpression => {
            if let Some(message) = node.ty().or_else(|| node.first_named()).and_then(|t| managed(ctx.model.ty(t))) {
                let parameter = node.parent().filter(|p| p.is(Kind::Parameter)).and_then(Node::name);
                ctx.report("CS8500", parameter.unwrap_or(node), message);
            }
        }
        Kind::FixedStatement => {
            let pointee = node.find(Kind::VariableDeclaration).and_then(Node::ty).map(|t| ctx.model.ty(t));
            let element = pointee.and_then(|p| if let TyKind::Pointer(e) = p.kind { Some(e) } else { None });
            if let Some(message) = element.and_then(managed) {
                let declarators: Vec<Node<'a>> = node.find(Kind::VariableDeclaration).into_iter().flat_map(|d| d.find_all(Kind::VariableDeclarator)).collect();
                for v in declarators.into_iter().filter_map(|d| d.child(Field::Value)) {
                    ctx.report("CS8500", v, message.clone());
                }
            }
        }
        _ if node.op() == "&" => {
            let Some(e) = node.expr().map(Node::unparen) else { return };
            if let Some(message) = managed(ctx.model.ty(e)) {
                ctx.report("CS8500", node, message);
            }
            let function = node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration());
            let local = ctx.model.local(e).is_some_and(|l| l.function() == function);
            if local && function.is_some_and(|f| f.has_modifier("async")) && !node.parent().is_some_and(|p| p.parent_kind() == Kind::FixedStatement) {
                ctx.report("CS9123", e, "An async method may move its variables, which leaves this pointer dangling");
            }
        }
        _ => {}
    }
}

fn primary_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let parameters: Vec<Node<'a>> = node.params().collect();
    let base = node.find(Kind::BaseList).and_then(|b| b.find(Kind::PrimaryConstructorBaseType));
    for p in parameters {
        let (Some(local), Some(name)) = (ctx.model.declared(p), p.name()) else { continue };
        let mut uses: Vec<Node<'a>> =
            ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && *n != name).map(|(n, _)| n).collect();
        // Inside members an inherited member of that name comes first.
        let inherited = ctx
            .model
            .type_at(node)
            .and_then(|t| ctx.project.base_of(t.self_ty()))
            .is_some_and(|b| ctx.project.lookup(b, local.name).first().is_some_and(|f| f.member.access != cslint_lint::semantic::symbol::Access::Private));
        if inherited {
            let (inside, outside): (Vec<Node<'a>>, Vec<Node<'a>>) = uses.into_iter().partition(|u| {
                !u.ancestors()
                    .take_while(|a| *a != node)
                    .any(|a| a.is_any(&[Kind::BaseList, Kind::FieldDeclaration]) || a.child(Field::Value).is_some_and(|v| v.contains(*u)))
            });
            // The binder may already have chosen the inherited member.
            let bound_to_member: Vec<Node<'a>> = ctx
                .model
                .nodes()
                .filter(|(n, _)| {
                    n.is(Kind::Identifier)
                        && n.text() == local.name
                        && node.contains(*n)
                        && ctx.model.local(*n).is_none()
                        && ctx.model.member(*n).is_some()
                        && !n.parent().is_some_and(|p| p.name() == Some(*n))
                        && !n
                            .ancestors()
                            .take_while(|a| *a != node)
                            .any(|a| a.is_any(&[Kind::BaseList, Kind::FieldDeclaration]) || a.child(Field::Value).is_some_and(|v| v.contains(*n)))
                })
                .map(|(n, _)| n)
                .collect();
            for u in inside.into_iter().chain(bound_to_member) {
                ctx.report("CS9179", u, format!("This is the inherited `{}`, not the parameter", local.name));
            }
            uses = outside;
        }
        if uses.is_empty() {
            // Another part of a partial type may read it.
            if !node.has_modifier("partial") {
                ctx.report("CS9113", name, format!("Nothing reads `{}`", local.name));
            }
            continue;
        }
        let captured = uses.iter().any(|u| {
            let member = u.ancestors().find(|a| a.kind().is_member_declaration() || a.is(Kind::FieldDeclaration) || *a == node);
            member.is_some_and(|m| {
                m != node && !m.is(Kind::FieldDeclaration) && !(m.is(Kind::PropertyDeclaration) && m.child(Field::Value).is_some_and(|v| v.contains(*u)))
                    || u.ancestors().take_while(|a| *a != m).any(|a| a.kind().is_lambda()) && m != node
            })
        });
        let passed = base.into_iter().flat_map(Node::args).filter_map(Node::expr).find(|e| uses.contains(&e.unparen()));
        if let Some(argument) = passed.filter(|_| captured) {
            ctx.report("CS9107", argument, format!("`{}` is stored here and passed to the base class, which may store it too", local.name));
        }
    }
}

fn ignored_default<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let explicit = node.is_any(&[Kind::OperatorDeclaration, Kind::ConversionOperatorDeclaration])
        || ctx.model.member_at(node).is_some_and(|m| m.explicit_interface.is_some())
        // Without an argument there is no indexing.
        || node.is(Kind::IndexerDeclaration) && node.params().count() == 1;
    if explicit {
        for name in node.params().filter(|p| p.children().any(|c| c.is(Kind::Eq))).filter_map(Node::name).collect::<Vec<_>>() {
            ctx.report("CS1066", name, format!("No caller can leave out `{}`, so its default is never used", name.text()));
        }
    }
}

fn extern_constructor<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if let Some(name) = node.name().filter(|_| node.has_modifier("extern")) {
        ctx.report("CS0824", name, "The compiler cannot check an external constructor");
    }
}

fn record_equality<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let declared = |m: &&MemberRef<'a>| m.decl.is_some_and(|d| d.is(Kind::MethodDeclaration));
    let equals = t.members().named("Equals").iter().filter(declared).find(|m| m.params.len() == 1 && m.params[0].ty.def() == Some(t));
    let hashes = t.members().named("GetHashCode").iter().filter(declared).any(|m| m.params.is_empty());
    if let Some(name) = equals.filter(|_| !hashes).and_then(|m| m.decl).filter(|d| node.contains(*d)).and_then(Node::name) {
        ctx.report("CS8851", name, format!("`{}` decides equality but not the hash code", t.name));
    }
}

fn defensive_copy<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.enclosing_type(node).filter(|t| t.is_struct()) else { return };
    if t.flags.has(Flags::READONLY) || node.has_modifier("static") {
        return;
    }
    let bodies: Vec<Node<'a>> = if node.has_modifier("readonly") {
        vec![node]
    } else {
        node.child(Field::Accessors).into_iter().flat_map(|l| l.find_all(Kind::AccessorDeclaration)).filter(|a| a.has_modifier("readonly")).collect()
    };
    let changing = |m: MemberRef<'a>, read: bool| {
        let own = m.container == t && !m.is_static() && !m.flags.has(Flags::READONLY);
        let getter = m.getter.as_ref().is_some_and(|g| !g.readonly && g.decl.is_none_or(|d| !d.has_modifier("readonly")));
        let modified = m.decl.is_some_and(|d| d.has_modifier("readonly"));
        own && !modified && (m.kind == MemberKind::Method || m.is_property() && read && getter && !m.flags.has(Flags::AUTO))
    };
    let mut found = Vec::new();
    for n in bodies.into_iter().flat_map(|b| b.walk()).filter(|n| n.is(Kind::Identifier)) {
        let access = n.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n));
        if access.is_some_and(|a| a.expr().is_none_or(|e| !e.is(Kind::This))) {
            continue;
        }
        let whole = access.unwrap_or(n);
        let member = if whole.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(whole)) {
            whole.parent().and_then(|p| ctx.model.call(p))
        } else {
            ctx.model.member(n).filter(|m| m.is_property())
        };
        if let Some(m) = member.filter(|m| changing(m, access_of(whole) != Use::Write)) {
            found.push((whole, m.name));
        }
    }
    for (at, name) in found {
        ctx.report("CS8656", at, format!("`{name}` may change the struct, so it runs on a copy"));
    }
}

fn reference_arguments<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(call) = node.parent().and_then(Node::parent) else { return };
    let (Some(m), Some(e)) = (ctx.model.call(call), node.expr()) else { return };
    let Some(index) = call.args().position(|a| a == node) else { return };
    let skipped = ctx.model.receiver_parameters(call, m);
    let parameter = match node.name() {
        Some(name) => m.params.iter().find(|p| p.name == name.text()),
        None => m.param_for(index + skipped),
    };
    let Some(parameter) = parameter else { return };
    let declared = parameter.decl.map(|d| (d.has_modifier("in"), d.has_modifier("ref") && d.has_modifier("readonly")));
    let (by_in, by_ref_readonly) = declared.unwrap_or((parameter.flags.has(Flags::IN), false));
    let inner = e.unparen();
    let member = ctx.model.member(inner);
    let variable = ctx.model.local(inner).is_some_and(|l| !matches!(l.kind, LocalKind::Const | LocalKind::Range))
        || member.is_some_and(|m| m.is_field() && !m.is_const())
        || inner.is(Kind::ElementAccessExpression) && inner.expr().is_some_and(|x| ctx.model.ty(x).element().is_some());
    if by_in && node.has_modifier("ref") && variable {
        let edits = node.modifiers().find(|x| x.text() == "ref").map(|x| replace(x, "in")).into_iter().collect();
        ctx.report_fix("CS9191", e, "`in` says that the method does not write to it", Safety::Safe, edits);
    }
    if !by_ref_readonly || node.modifiers().next().is_some() {
        return;
    }
    let read_only = ctx.model.local(inner).is_some_and(|l| l.flags.has(Flags::IN) || l.decl.has_modifier("in") || l.decl.has_modifier("readonly"))
        || member.is_some_and(|m| m.is_field() && m.flags.has(Flags::READONLY));
    if !variable {
        ctx.report("CS9193", e, "The method expects a variable here");
    } else if read_only {
        ctx.report_fix("CS9195", e, "Pass it with `in`", Safety::Safe, vec![Edit { range: e.start()..e.start(), text: "in ".into() }]);
    } else {
        ctx.report_fix("CS9192", e, "Pass it with `in` or `ref`", Safety::Safe, vec![Edit { range: e.start()..e.start(), text: "in ".into() }]);
    }
}

fn lambda_parameters<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let own: Vec<Node<'a>> = node.params().collect();
    if !own.iter().any(|p| p.has(Kind::Eq) || p.has_modifier("params")) {
        return;
    }
    let target = ctx.model.converted(node);
    let Some(invoke) = target.def().filter(|d| d.is_delegate()).and_then(|d| d.invoke()) else { return };
    let inferred = node.outer_paren().parent().filter(|p| p.is(Kind::VariableDeclarator)).and_then(Node::parent).and_then(Node::ty);
    if inferred.is_some_and(|t| t.is(Kind::ImplicitType)) {
        return;
    }
    for (p, expected) in own.into_iter().zip(invoke.params) {
        let Some(name) = p.name() else { continue };
        let value = p.child(Field::Value).or_else(|| p.children().skip_while(|c| !c.is(Kind::Eq)).nth(1));
        if value.is_some_and(|v| ctx.model.constant(v) != expected.default.as_ref() || expected.default.is_none()) {
            ctx.report("CS9099", name, "Callers go through the delegate and use its default instead");
        }
        if p.has_modifier("params") && !expected.is_params() {
            ctx.report("CS9100", name, "Callers go through the delegate, which has no `params`");
        }
    }
}

fn field_keyword<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.text() != "field" || !ctx.model.local(node).is_some_and(|l| l.kind == LocalKind::BackingField) {
        return;
    }
    if ctx.model.enclosing_type(node).is_some_and(|t| !ctx.project.lookup(t.self_ty(), "field").is_empty()) {
        ctx.report("CS9258", node, "This is the property's own backing field, not the member `field`");
    }
}

fn inline_array<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if ctx.model.type_at(node).is_none_or(|t| t.attribute("InlineArrayAttribute").is_none()) {
        return;
    }
    let members: Vec<Node<'a>> =
        node.children().flat_map(|c| if c.is_any(&[Kind::IndexerDeclaration, Kind::MethodDeclaration]) { vec![c] } else { c.named().collect() }).collect();
    for m in members {
        let types: Vec<Ty<'a>> = m.params().filter_map(Node::ty).map(|t| ctx.model.ty(t)).collect();
        if m.is(Kind::IndexerDeclaration) {
            let replaced = types.len() == 1 && (types[0].is(Special::Int32) || types[0].is(Special::Index) || types[0].is(Special::Range));
            if let Some(this) = m.children().find(|c| c.is(Kind::This)).filter(|_| replaced) {
                ctx.report("CS9181", this, "Inline arrays have their own element access, which wins over this indexer");
            }
        } else if m.is(Kind::MethodDeclaration) && types.len() == 2 && types.iter().all(|t| t.is(Special::Int32)) {
            if let Some(name) = m.name().filter(|n| n.text() == "Slice") {
                ctx.report("CS9182", name, "Inline arrays have their own slicing, which wins over this method");
            }
        }
    }
}

/// `[target: Attribute]` with a target that does not exist here.
fn attribute_target<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(first) = node.first_leaf().next_leaf().filter(|t| t.next_leaf().is_some_and(|c| c.text() == ":")) else { return };
    let Some(owner) = node.parent() else { return };
    let accessors = owner.child(Field::Accessors);
    let auto = accessors.is_some_and(|l| l.find_all(Kind::AccessorDeclaration).any(|a| a.body().is_none() && !a.has(Kind::ArrowExpressionClause)));
    let backed = auto || owner.walk().any(|n| n.is(Kind::Identifier) && ctx.model.local(n).is_some_and(|l| l.kind == LocalKind::BackingField));
    let primary = owner.params().next().is_some() || owner.child(Field::Parameters).is_some();
    let target = first.text();
    if target == "module" && ctx.project.info.lang_version.0 == 10 {
        ctx.report("CS1645", first, "The `module` target is not part of the standardized ISO C# language specification");
    }
    if target == "field" && owner.is(Kind::PropertyDeclaration) && auto && !ctx.project.info.lang_version.at_least(73) {
        ctx.report("CS8371", first, "Field-targeted attributes on auto-properties need C# 7.3 or later");
    }
    let valid: &[&str] = match owner.kind() {
        Kind::ClassDeclaration | Kind::StructDeclaration | Kind::RecordDeclaration if primary => &["type", "method"],
        Kind::ClassDeclaration | Kind::StructDeclaration | Kind::RecordDeclaration | Kind::InterfaceDeclaration | Kind::EnumDeclaration => &["type"],
        Kind::DelegateDeclaration => &["type", "return"],
        Kind::MethodDeclaration | Kind::OperatorDeclaration | Kind::ConversionOperatorDeclaration | Kind::LocalFunctionStatement => &["method", "return"],
        Kind::ConstructorDeclaration | Kind::DestructorDeclaration => &["method"],
        Kind::PropertyDeclaration if backed => &["property", "field"],
        Kind::PropertyDeclaration | Kind::IndexerDeclaration => &["property"],
        Kind::EventFieldDeclaration => &["event", "field", "method"],
        Kind::EventDeclaration => &["event"],
        Kind::FieldDeclaration | Kind::EnumMemberDeclaration => &["field"],
        Kind::AccessorDeclaration if owner.name().is_some_and(|n| n.is(Kind::KwGet)) => &["method", "return"],
        Kind::AccessorDeclaration => &["method", "param", "return"],
        Kind::TypeParameter => &["typevar"],
        _ => return,
    };
    if valid.contains(&target) {
        return;
    }
    let known = ["assembly", "module", "field", "event", "method", "param", "property", "return", "type", "typevar"].contains(&target);
    let list = valid.iter().map(|v| format!("`{v}`")).collect::<Vec<_>>().join(" or ");
    let id = if known { "CS0657" } else { "CS0658" };
    ctx.report_fix(
        id,
        first,
        format!("Only {list} works here, so these attributes are ignored"),
        Safety::Suggestion,
        vec![delete(node.start()..node.next_leaf().map_or(node.end(), Node::start))],
    );
}

fn source_namespaces<'a>(ctx: &Ctx<'a, '_>) -> rustc_hash::FxHashSet<String> {
    let mut out = rustc_hash::FxHashSet::default();
    for file in &ctx.project.files {
        for scope in ctx.project.scopes_of(file) {
            if scope.node.is_any(&[Kind::NamespaceDeclaration, Kind::FileScopedNamespaceDeclaration]) {
                out.insert(scope.name.to_string());
            }
        }
    }
    out
}

fn has_metadata_namespace<'a>(ctx: &Ctx<'a, '_>, full: &str) -> bool {
    let Some(map) = ctx.project.namespaces.get() else { return false };
    if !map.contains_key(full) {
        return false;
    }
    map.iter().any(|(ns, namespace)| {
        (*ns == full || ns.strip_prefix(full).is_some_and(|rest| rest.starts_with('.'))) && namespace.types.values().flatten().any(|t| !t.is_source())
    })
}

/// A namespace or type declared here that shares its full name with a library symbol.
fn conflicting_names<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let mut source_ns: Option<rustc_hash::FxHashSet<String>> = None;
    let mut found: Vec<(&'static str, Node<'a>, String)> = Vec::new();
    for (n, info) in ctx.model.nodes() {
        let Sym::Type(t) = info.sym else { continue };
        if t.container.is_some() || !n.is_any(&[Kind::Identifier, Kind::GenericName]) {
            continue;
        }
        let matches_name = if n.is(Kind::Identifier) { n.text() == t.name } else { n.text().strip_prefix(t.name).is_some_and(|rest| rest.starts_with('<')) };
        if !matches_name {
            continue;
        }
        let full = if t.namespace.is_empty() { t.name.to_string() } else { format!("{}.{}", t.namespace, t.name) };
        if !t.is_source() {
            let namespaces = source_ns.get_or_insert_with(|| source_namespaces(ctx));
            if namespaces.contains(&full) {
                found.push(("CS0435", n, full));
            }
        } else {
            if t.decls.get().is_some_and(|decls| decls.iter().any(|d| d.name() == Some(n))) {
                continue;
            }
            if has_metadata_namespace(ctx, &full) {
                found.push(("CS0437", n, full));
            }
        }
    }
    found.sort_by_key(|(id, n, _)| (*id, n.id()));
    let mut seen = rustc_hash::FxHashSet::default();
    for (id, n, full) in found {
        if !seen.insert((id, n.range().start, n.range().end)) {
            continue;
        }
        let message = match id {
            "CS0435" => format!("A namespace here and a library type share the name `{full}`; this uses the namespace declared here"),
            _ => format!("A type here and a library namespace share the name `{full}`; this uses the type declared here"),
        };
        ctx.report(id, n, message);
    }
}

/// `extern alias X;` without any `X::` use.
fn unused_extern_aliases<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    let aliases: Vec<(Node<'a>, &str)> = root.walk().filter(|n| n.is(Kind::ExternAlias)).filter_map(|n| n.name().map(|name| (n, name.text()))).collect();
    for (node, alias) in aliases {
        let used = root.walk().any(|n| n.is(Kind::AliasQualifiedName) && n.child(Field::Alias).is_some_and(|a| a.text() == alias))
            || ctx.file.comments.iter().any(|c| ctx.file.slice(c.start..c.end).contains(&format!("{alias}::")));
        if !used {
            ctx.report("CS8020", node, format!("Nothing uses the alias `{alias}`"));
        }
    }
}

/// `#include` of a documentation file that is not well-formed XML.
fn include_xml<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    if !ctx.project.info.documentation {
        return;
    }
    let mut found = Vec::new();
    for c in ctx.file.comments.iter().filter(|c| c.doc) {
        let text = ctx.file.slice(c.start..c.end);
        let mut at = 0;
        while let Some(rel) = text[at..].find("<include") {
            let start = at + rel;
            let Some(end_rel) = text[start..].find('>') else { break };
            let end = start + end_rel + 1;
            let tag = &text[start..end];
            let attr = |key: &str| {
                tag.split_once(key)
                    .and_then(|(_, v)| v.trim_start().strip_prefix('='))
                    .and_then(|v| v.trim_start().get(1..)?.split(['"', '\'']).next())
                    .map(str::to_string)
            };
            if let (Some(file), Some(_path)) = (attr("file"), attr("path")) {
                let resolved = ctx.file.path.parent().map_or_else(|| std::path::PathBuf::from(&file), |d| d.join(&file));
                if let Ok(content) = std::fs::read_to_string(&resolved) {
                    if !xml_well_formed(&content) {
                        found.push((c.start + start as u32, c.start + end as u32));
                    }
                }
            }
            at = end;
        }
    }
    for (start, end) in found {
        ctx.report("CS1592", start..end, "The included documentation file is not well-formed XML");
    }
}

/// Whether `text` is a well-formed XML document with one root element.
fn xml_well_formed(text: &str) -> bool {
    let bytes = text.trim_start_matches('\u{feff}').as_bytes();
    let mut i = 0;
    let mut stack: Vec<&str> = Vec::new();
    let mut root = false;
    let skip_until = |i: &mut usize, marker: &str| -> bool {
        if let Some(pos) = text[*i..].find(marker) {
            *i += pos + marker.len();
            true
        } else {
            false
        }
    };
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b != b'<' {
            if stack.is_empty() {
                return false;
            }
            i += 1;
            continue;
        }
        if text[i..].starts_with("<!--") {
            i += 4;
            if !skip_until(&mut i, "-->") {
                return false;
            }
        } else if text[i..].starts_with("<![CDATA[") {
            i += 9;
            if !skip_until(&mut i, "]]>") {
                return false;
            }
        } else if text[i..].starts_with("<?") {
            i += 2;
            if !skip_until(&mut i, "?>") {
                return false;
            }
        } else if text[i..].starts_with("</") {
            i += 2;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                i += 1;
            }
            let name = &text[start..i];
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if name.is_empty() || i >= bytes.len() || bytes[i] != b'>' || stack.pop() != Some(name) {
                return false;
            }
            i += 1;
        } else {
            i += 1;
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'>' | b'/') {
                i += 1;
            }
            let name = &text[start..i];
            if name.is_empty() || name.starts_with('!') {
                return false;
            }
            let mut closed = false;
            loop {
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i >= bytes.len() {
                    return false;
                }
                if bytes[i] == b'>' {
                    i += 1;
                    break;
                }
                if bytes[i] == b'/' {
                    i += 1;
                    if i >= bytes.len() || bytes[i] != b'>' {
                        return false;
                    }
                    i += 1;
                    closed = true;
                    break;
                }
                let attr_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'=' | b'>' | b'/') {
                    i += 1;
                }
                if i == attr_start {
                    return false;
                }
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i >= bytes.len() || bytes[i] != b'=' {
                    return false;
                }
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i >= bytes.len() || !matches!(bytes[i], b'"' | b'\'') {
                    return false;
                }
                let quote = bytes[i];
                i += 1;
                while i < bytes.len() && bytes[i] != quote {
                    i += 1;
                }
                if i >= bytes.len() {
                    return false;
                }
                i += 1;
            }
            if stack.is_empty() {
                if root {
                    return false;
                }
                root = true;
            }
            if !closed {
                stack.push(name);
            }
        }
    }
    root && stack.is_empty()
}

/// A base type implements an interface with different nullability.
fn base_interface_nullability<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let Some(t) = ctx.model.type_at(node) else { return };
    let Some(base) = ctx.project.base_of(t.self_ty()).filter(|b| !b.is_interface() && !b.is_object()) else { return };
    let base_ifaces = ctx.project.all_interfaces(base);
    if base_ifaces.is_empty() {
        return;
    }
    let base_members: Vec<MemberRef<'a>> = ctx.project.base_chain(base).filter_map(Ty::def).flat_map(|d| d.members().all.iter().copied()).collect();
    let Some(list) = node.find(Kind::BaseList) else { return };
    for entry in list.named() {
        let listed = ctx.model.ty(entry);
        let Some(def) = listed.def().filter(|d| d.is_interface()) else { continue };
        if !listed.is_known() || listed.has_error() {
            continue;
        }
        if base_ifaces.iter().any(|i| i.def() == Some(def) && !annotations_differ(*i, listed)) {
            continue;
        }
        let Some(base_iface) = base_ifaces.iter().find(|i| i.def() == Some(def) && annotations_differ(**i, listed)) else { continue };
        let mismatched = def.members().all.iter().any(|m| {
            let explicit =
                base_members.iter().any(|x| x.name == m.name && x.explicit_interface.is_some_and(|i| i.def() == Some(def) && annotations_differ(i, listed)));
            let public = base_members.iter().any(|x| {
                x.name == m.name && x.explicit_interface.is_none() && x.access == Access::Public && x.kind == m.kind && x.params.len() == m.params.len()
            });
            explicit || !public
        });
        if mismatched {
            let _ = base_iface;
            ctx.report("CS8644", entry, format!("`{}` implements `{}` through its base with different nullability", t.name, listed.display()));
        }
    }
}

fn by_reference<'a>(l: LocalRef<'a>) -> bool {
    l.flags.any(Flags::REF | Flags::OUT | Flags::IN)
}

fn unscoped_parameter<'a>(l: LocalRef<'a>) -> bool {
    by_reference(l)
        && !l.decl.has_modifier("scoped")
        && !l.decl.find_all(Kind::AttributeList).flat_map(|a| a.find_all(Kind::Attribute)).any(|a| attribute_is(a, "UnscopedRef"))
}

/// The parameter at the root of an expression such as `p` or `p.field`.
fn root_parameter<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>) -> Option<LocalRef<'a>> {
    let mut e = e.unparen();
    loop {
        if let Some(l) = ctx.model.local(e) {
            return l.is_parameter().then_some(l);
        }
        if e.is(Kind::MemberAccessExpression) {
            e = e.expr()?.unparen();
        } else {
            return None;
        }
    }
}

/// Passing a return-only ref parameter through another ref parameter in a call.
fn ref_argument_return<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" || !in_unsafe(node) {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(target) = ctx.model.local(left.unparen()).filter(|l| l.is_parameter() && l.flags.has(Flags::REF) && !l.flags.has(Flags::OUT)) else { return };
    let _ = target;
    let call = right.unparen();
    if !call.is(Kind::InvocationExpression) {
        return;
    }
    let Some(m) = ctx.model.call(call) else { return };
    for (i, arg) in call.args().enumerate() {
        if !arg.has_modifier("ref") {
            continue;
        }
        let Some(value) = arg.expr() else { continue };
        let inner = value.unparen();
        let member = inner.is(Kind::MemberAccessExpression);
        let Some(parameter) = root_parameter(ctx, inner) else { continue };
        if !unscoped_parameter(parameter) {
            continue;
        }
        let callee = match arg.name() {
            Some(name) => m.params.iter().find(|p| p.name == name.text()),
            None => m.params.get(i),
        };
        let scoped = callee.is_some_and(|p| p.decl.is_some_and(|d| d.has_modifier("scoped")) || p.flags.has(Flags::SCOPED));
        if !scoped {
            if member {
                let mut receiver = inner;
                while receiver.is(Kind::MemberAccessExpression) {
                    let Some(next) = receiver.expr() else { break };
                    receiver = next.unparen();
                }
                ctx.report(
                    "CS9095",
                    receiver,
                    format!(
                        "This returns by reference a member of `{}` through a ref parameter; it can only safely be returned in a return statement",
                        parameter.name
                    ),
                );
            } else {
                ctx.report("CS9094", value, format!("`{}` can only be returned in a `return` statement, not through a `ref` parameter", parameter.name));
            }
        }
    }
}

fn referenced<'a>(e: Node<'a>) -> Option<Node<'a>> {
    let e = e.unparen();
    if e.is(Kind::RefExpression) { e.expr().or_else(|| e.first_named()).map(Node::unparen) } else { None }
}

/// Whether the value of a ref-like expression cannot leave the current method.
fn narrow_value<'a>(ctx: &Ctx<'a, '_>, e: Node<'a>, depth: u8) -> Option<bool> {
    if depth > 8 {
        return None;
    }
    let e = e.unparen();
    if e.is(Kind::StackallocExpression) || e.is(Kind::DefaultExpression) || e.text() == "default" {
        return Some(true);
    }
    if let Some(inner) = referenced(e) {
        return narrow_value(ctx, inner, depth + 1);
    }
    if e.is(Kind::ObjectCreationExpression) || e.is(Kind::ImplicitObjectCreationExpression) {
        return Some(true);
    }
    if let Some(l) = ctx.model.local(e) {
        if l.is_parameter() {
            if by_reference(l) {
                return Some(l.decl.has_modifier("scoped"));
            }
            return Some(l.decl.has_modifier("scoped"));
        }
        if l.kind == LocalKind::Local {
            if l.flags.has(Flags::REF) {
                return l.decl.child(Field::Value).and_then(referenced).and_then(|v| narrow_value(ctx, v, depth + 1));
            }
            return Some(l.decl.child(Field::Value).is_none_or(|v| narrow_value(ctx, v, depth + 1).unwrap_or(true)));
        }
    }
    None
}

/// Ref-assigning a wider value escape scope to a narrower ref local.
fn ref_assign_escape<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if node.op() != "=" || !in_unsafe(node) {
        return;
    }
    let (Some(left), Some(right)) = (node.left(), node.right()) else { return };
    let Some(value) = referenced(right) else { return };
    let left = left.unparen();
    let Some(l) = ctx.model.local(left).filter(|l| l.kind == LocalKind::Local && l.flags.has(Flags::REF)) else { return };
    if !ctx.model.ty(left).def().is_some_and(|d| d.flags.has(Flags::REF_LIKE)) {
        return;
    }
    if narrow_value(ctx, left, 0) == Some(true) && narrow_value(ctx, value, 0) == Some(false) {
        ctx.report("CS9097", node, format!("This ref-assigns `{}` to `{}` but the right side can escape farther", value.text(), l.name));
    }
}

/// Collection expression of a span type that has to allocate an array.
fn collection_span<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let target = ctx.model.converted(node);
    let readonly = target.is_named("System", "ReadOnlySpan", 1);
    if !readonly && !target.is_named("System", "Span", 1) {
        return;
    }
    if node.has(Kind::SpreadElement) || node.named().next().is_none() {
        return;
    }
    if ctx.project.find_type("System.Runtime.CompilerServices", "InlineArrayAttribute", 0).is_some() {
        return;
    }
    let element = target.args().first().copied().unwrap_or_else(|| Ty::error(ctx.project.world));
    let primitive = matches!(
        element.strip_nullable().special(),
        Special::Boolean
            | Special::Char
            | Special::SByte
            | Special::Byte
            | Special::Int16
            | Special::UInt16
            | Special::Int32
            | Special::UInt32
            | Special::Int64
            | Special::UInt64
            | Special::Single
            | Special::Double
    );
    if readonly && primitive && node.named().all(|e| ctx.model.constant(e).is_some()) {
        return;
    }
    ctx.report("CS9208", node, "This collection expression may allocate an array on the heap");
}

pub(crate) fn supports_updated_escape_rules<'a>(ctx: &Ctx<'a, '_>) -> bool {
    if ctx.project.info.lang_version.at_least(11) {
        return true;
    }
    let tfm = &ctx.project.info.target_framework;
    tfm.strip_prefix("net").filter(|v| v.contains('.')).and_then(|v| v.split(['.', '-']).next()).and_then(|v| v.parse::<u32>().ok()).is_some_and(|v| v >= 7)
}

fn unscoped_ref<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !attribute_is(node, "UnscopedRef") || supports_updated_escape_rules(ctx) {
        return;
    }
    if let Some(name) = node.name() {
        ctx.report("CS9269", name, "`[UnscopedRef]` only changes the rules in C# 11 and on .NET 7 or later");
    }
}

fn intercepts_location<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !attribute_is(node, "InterceptsLocation") {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter(|a| a.name().is_none()).filter_map(Node::expr).collect();
    if args.len() == 3
        && ctx.model.constant(args[0]).and_then(Const::as_str).is_some()
        && args[1..].iter().all(|a| ctx.model.constant(*a).and_then(Const::as_int).is_some())
    {
        ctx.report("CS9270", node, "This old form of `[InterceptsLocation]` is not supported; use `InterceptableLocation`");
    }
}

fn interceptor_signature<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !attribute_is(node, "InterceptsLocation") {
        return;
    }
    let args: Vec<Node<'a>> = node.args().filter(|a| a.name().is_none()).filter_map(Node::expr).collect();
    if args.len() != 2 || ctx.model.constant(args[0]).and_then(Const::as_int) != Some(1) {
        return;
    }
    let Some(data) = ctx.model.constant(args[1]).and_then(Const::as_str) else { return };
    let Some((position, file_name)) = decode_interceptable(data) else { return };
    let Some(interceptor) = ctx.model.enclosing_member(node) else { return };
    if interceptor.kind != MemberKind::Method {
        return;
    }
    let Some((file, invocation)) = find_intercepted(ctx.project, ctx.file, &file_name, position) else { return };
    let target = if std::ptr::eq(file, ctx.file) { ctx.model.call(invocation) } else { cslint_lint::semantic::bind::bind(ctx.project, file).call(invocation) };
    let Some(target) = target else { return };
    if target.kind != MemberKind::Method || std::ptr::eq(target, interceptor) {
        return;
    }
    let Some((strict, params)) = compare_interceptor(target, interceptor) else { return };
    let at = node.name().unwrap_or(node);
    if !strict {
        ctx.report("CS9154", at, format!("The interceptor `{}` does not exactly match `{}`", interceptor.display(), target.display()));
        return;
    }
    if !ctx.model.nullable_at(node).warnings {
        return;
    }
    if nullability_loses(ctx.project, interceptor.ty, target.ty) {
        ctx.report("CS9158", at, "The interceptor's return type does not match the intercepted method's nullability");
        return;
    }
    for (expected, actual, name) in params {
        if nullability_loses(ctx.project, expected, actual) {
            ctx.report("CS9159", at, format!("Parameter `{name}` of the interceptor does not match the intercepted method's nullability"));
            return;
        }
    }
}

fn nullability_loses<'a>(project: &'a cslint_lint::semantic::world::Project<'a>, from: Ty<'a>, to: Ty<'a>) -> bool {
    cslint_rules_base::nullable_types::loses(from, to) || cslint_rules_base::nullable_types::disagree(project, from, to)
}

/// Decodes an `InterceptableLocation` version 1 payload into a UTF-16 position and display file name.
fn decode_interceptable(data: &str) -> Option<(usize, String)> {
    let bytes = decode_base64(data)?;
    if bytes.len() < 20 {
        return None;
    }
    let position = i32::from_le_bytes(bytes[16..20].try_into().ok()?);
    if position < 0 {
        return None;
    }
    let file_name = std::str::from_utf8(&bytes[20..]).ok()?;
    (!file_name.is_empty()).then(|| (position as usize, file_name.to_string()))
}

fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    let mut padding = 0usize;
    for byte in text.bytes() {
        if byte == b'=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return None;
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    (padding <= 2 && bits < 6).then_some(out)
}

/// Finds the intercepted invocation and the file that holds it.
fn find_intercepted<'a>(
    project: &'a cslint_lint::semantic::world::Project<'a>,
    current: &'a cslint_lint::syntax::SourceFile,
    file_name: &str,
    position: usize,
) -> Option<(&'a cslint_lint::syntax::SourceFile, Node<'a>)> {
    let matches_name =
        |file: &cslint_lint::syntax::SourceFile| file.path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(file_name));
    let file = if matches_name(current) {
        current
    } else {
        let mut found = project.files.iter().copied().filter(|f| matches_name(f));
        let file = found.next()?;
        if found.next().is_some() {
            return None;
        }
        file
    };
    let byte = utf16_to_byte(&file.text, position)?;
    file.root().walk().filter(|n| n.is(Kind::InvocationExpression)).find(|inv| invocation_name_start(*inv) == Some(byte)).map(|inv| (file, inv))
}

fn utf16_to_byte(text: &str, position: usize) -> Option<u32> {
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units == position {
            return Some(byte as u32);
        }
        units += ch.len_utf16();
        if units > position {
            return None;
        }
    }
    (units == position).then_some(text.len() as u32)
}

fn invocation_name_start<'a>(invocation: Node<'a>) -> Option<u32> {
    let expr = invocation.expr()?;
    let name = match expr.kind() {
        Kind::Identifier | Kind::GenericName => expr,
        Kind::MemberAccessExpression | Kind::MemberBindingExpression => expr.name()?,
        _ => return None,
    };
    Some(name.range().start)
}

/// Return and parameter types of an interceptor compared with the intercepted method.
type InterceptorParam<'a> = (Ty<'a>, Ty<'a>, &'a str);

/// Compares an interceptor with the intercepted method.
/// `Some((strict, params))` when the signatures are runtime-equivalent; `strict` is false when they
/// differ only in ways the runtime cannot tell apart (the warning case).
fn compare_interceptor<'a>(target: MemberRef<'a>, interceptor: MemberRef<'a>) -> Option<(bool, Vec<InterceptorParam<'a>>)> {
    if !interceptor.is_static() || target.is_extension() {
        return None;
    }
    let expected: Vec<(Ty<'a>, u8)> = if target.is_static() {
        if interceptor.is_extension() {
            return None;
        }
        target.params.iter().map(|p| (p.ty, ref_kind(p))).collect()
    } else {
        if !interceptor.is_extension() {
            return None;
        }
        let mut params = Vec::with_capacity(target.params.len() + 1);
        params.push((target.container.self_ty(), 0));
        params.extend(target.params.iter().map(|p| (p.ty, ref_kind(p))));
        params
    };
    let actual: Vec<(Ty<'a>, u8, &'a str)> = interceptor.params.iter().map(|p| (p.ty, ref_kind(p), p.name)).collect();
    if expected.len() != actual.len()
        || target.type_params.len() != interceptor.type_params.len()
        || expected.iter().zip(&actual).any(|(e, a)| e.1 != a.1)
        || target.flags.has(Flags::REF_RETURN) != interceptor.flags.has(Flags::REF_RETURN)
    {
        return None;
    }
    let same = |a: Ty<'a>, b: Ty<'a>, strict: bool| type_matches(a, b, target, interceptor, strict);
    if !same(target.ty, interceptor.ty, false) || expected.iter().zip(&actual).any(|(e, a)| !same(e.0, a.0, false)) {
        return None;
    }
    let strict = same(target.ty, interceptor.ty, true) && expected.iter().zip(&actual).all(|(e, a)| same(e.0, a.0, true));
    let params: Vec<(Ty<'a>, Ty<'a>, &'a str)> = expected
        .iter()
        .zip(&actual)
        .enumerate()
        .map(|(i, (e, a))| {
            let name = if !a.2.is_empty() {
                a.2
            } else if i > 0 && target.params.get(i - 1).is_some_and(|p| !p.name.is_empty()) {
                target.params[i - 1].name
            } else {
                ""
            };
            (e.0, a.0, name)
        })
        .collect();
    Some((strict, params))
}

fn ref_kind<'a>(param: &Param<'a>) -> u8 {
    if param.flags.has(Flags::OUT) {
        1
    } else if param.flags.has(Flags::IN) {
        2
    } else if param.flags.has(Flags::REF_READONLY) {
        3
    } else if param.flags.has(Flags::REF) {
        4
    } else {
        0
    }
}

fn type_matches<'a>(a: Ty<'a>, b: Ty<'a>, target: MemberRef<'a>, interceptor: MemberRef<'a>, strict: bool) -> bool {
    use TyKind as K;
    if !strict && is_object_or_dynamic(a) && is_object_or_dynamic(b) {
        return true;
    }
    match (a.kind, b.kind) {
        (K::Named(da, aa), K::Named(db, ab)) => {
            da == db && aa.len() == ab.len() && aa.iter().zip(ab).all(|(x, y)| type_matches(*x, *y, target, interceptor, strict))
        }
        (K::Array(ea, ra), K::Array(eb, rb)) => ra == rb && type_matches(ea, eb, target, interceptor, strict),
        (K::Pointer(ea), K::Pointer(eb)) => type_matches(ea, eb, target, interceptor, strict),
        (K::FnPointer(aa), K::FnPointer(ab)) => aa.len() == ab.len() && aa.iter().zip(ab).all(|(x, y)| type_matches(*x, *y, target, interceptor, strict)),
        (K::Tuple(ea, na), K::Tuple(eb, nb)) => {
            ea.len() == eb.len() && (!strict || na == nb) && ea.iter().zip(eb).all(|(x, y)| type_matches(*x, *y, target, interceptor, strict))
        }
        (K::Param(pa), K::Param(pb)) => param_matches(pa, pb, target, interceptor),
        (K::Dynamic, K::Dynamic) | (K::Null, K::Null) | (K::Default, K::Default) | (K::Typeless, K::Typeless) | (K::Error, K::Error) => true,
        _ => false,
    }
}

fn is_object_or_dynamic<'a>(ty: Ty<'a>) -> bool {
    ty.kind == TyKind::Dynamic || ty.is(Special::Object)
}

fn param_matches<'a>(
    a: cslint_lint::semantic::symbol::TypeParamRef<'a>,
    b: cslint_lint::semantic::symbol::TypeParamRef<'a>,
    target: MemberRef<'a>,
    interceptor: MemberRef<'a>,
) -> bool {
    match (a.of_method, b.of_method) {
        (true, true) => a.ordinal == b.ordinal && target.type_params.len() == interceptor.type_params.len(),
        (false, false) => a.ordinal == b.ordinal && target.container.arity == interceptor.container.arity,
        (false, true) => a.ordinal == b.ordinal && target.container.arity <= interceptor.type_params.len(),
        (true, false) => false,
    }
}

/// Whether a field of a struct loaded from metadata is ignored by the compiler's older analysis.
fn imported_field<'a>(project: &cslint_lint::semantic::world::Project<'a>, m: MemberRef<'a>) -> bool {
    if std::ptr::eq(m.container.assembly, project.assembly) {
        return false;
    }
    let mut ty = m.ty;
    while let Some(e) = ty.element() {
        ty = e;
    }
    !ty.is_value_type() && !ty.is_type_param() && !ty.has_error()
}

fn accessible_in<'a>(m: MemberRef<'a>, assembly: &'a Assembly<'a>) -> bool {
    if m.access == Access::Private {
        return false;
    }
    if matches!(m.access, Access::Internal | Access::ProtectedAndInternal) && !m.container.assembly.grants_internals_to(assembly) {
        return false;
    }
    let mut t = m.container;
    loop {
        if t.access == Access::Private {
            return false;
        }
        if matches!(t.access, Access::Internal | Access::ProtectedAndInternal) && !t.assembly.grants_internals_to(assembly) {
            return false;
        }
        match t.container {
            Some(c) => t = c,
            None => break,
        }
    }
    true
}

fn struct_fields<'a>(def: TypeRef<'a>) -> impl Iterator<Item = MemberRef<'a>> {
    def.members().all.iter().copied().filter(|m| m.is_field() && !m.is_static() && !m.is_const() && !m.flags.has(Flags::FIXED))
}

fn compat_empty<'a>(project: &cslint_lint::semantic::world::Project<'a>, def: TypeRef<'a>, visiting: &mut Vec<TypeRef<'a>>) -> bool {
    if !def.is_struct() || def.special != Special::None || visiting.contains(&def) {
        return false;
    }
    visiting.push(def);
    let empty = struct_fields(def).all(|m| {
        if imported_field(project, m) && !accessible_in(m, project.assembly) {
            return true;
        }
        m.ty.def().is_some_and(|d| compat_empty(project, d, visiting))
    });
    visiting.pop();
    empty
}

fn strict_empty<'a>(def: TypeRef<'a>, visiting: &mut Vec<TypeRef<'a>>) -> bool {
    if !def.is_struct() || def.special != Special::None || visiting.contains(&def) {
        return false;
    }
    visiting.push(def);
    let empty = struct_fields(def).all(|m| m.ty.def().is_some_and(|d| strict_empty(d, visiting)));
    visiting.pop();
    empty
}

/// A struct from an imported assembly whose reference fields are all inaccessible: the old analysis
/// treated it as empty, while the newer one tracks its hidden fields.
fn hidden_struct<'a>(project: &cslint_lint::semantic::world::Project<'a>, ty: Ty<'a>) -> bool {
    let Some(def) = ty.def() else { return false };
    if !def.is_struct() || def.special != Special::None || std::ptr::eq(def.assembly, project.assembly) {
        return false;
    }
    compat_empty(project, def, &mut Vec::new()) && !strict_empty(def, &mut Vec::new())
}

type Set = u64;
const NEVER: Set = u64::MAX;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotKind {
    Field,
    Local { out: bool, decl_start: u32 },
}

#[derive(Clone, Copy)]
struct HiddenSlot<'a> {
    kind: SlotKind,
    name: &'a str,
    hidden: bool,
    property: bool,
}

struct HiddenWalk<'a, 'm> {
    model: &'m Model<'a>,
    project: &'m cslint_lint::semantic::world::Project<'a>,
    slots: Vec<HiddenSlot<'a>>,
    locals: rustc_hash::FxHashMap<LocalRef<'a>, usize>,
    fields: Vec<(MemberRef<'a>, usize)>,
    out_slots: Vec<usize>,
    field_context: bool,
    field_mask: Set,
    captures_this: bool,
    breaks: Set,
    continues: Set,
    pending: Option<Vec<(Node<'a>, Set)>>,
    exits: Vec<Set>,
    seen_this: bool,
    found: Vec<(&'a str, Node<'a>, String)>,
}

fn hidden_struct_assignment<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    let body = if node.is(Kind::ConstructorDeclaration) { node.body().or_else(|| node.find(Kind::ArrowExpressionClause)) } else { node.body() };
    let Some(body) = body else { return };
    if node.has_modifier("extern") {
        return;
    }
    if node.is(Kind::ConstructorDeclaration) && node.has(Kind::ConstructorInitializer) {
        return;
    }
    if body.walk_same_function().any(|n| n.is_any(&[Kind::GotoStatement, Kind::LabeledStatement, Kind::YieldStatement])) {
        return;
    }
    let model = ctx.model;
    let project = ctx.project;
    let owner = model.enclosing_type(node);
    let pre11 = !project.info.lang_version.at_least(11);
    let field_context = node.is(Kind::ConstructorDeclaration) && pre11 && !node.has_modifier("static") && owner.is_some_and(|t| t.is_struct());

    let mut captured: FxHashSet<LocalRef<'a>> = FxHashSet::default();
    let mut captures_this = false;
    for nested in body.walk().filter(|n| n.is_any(&[Kind::LambdaExpression, Kind::AnonymousMethodExpression, Kind::LocalFunctionStatement])) {
        for n in nested.walk() {
            if let Sym::Local(l) = model.sym(n) {
                if n.is(Kind::Identifier) {
                    captured.insert(l);
                }
            }
            if n.is(Kind::This) {
                captures_this = true;
            }
            if field_context {
                if let Some(m) = model.member(n) {
                    if !m.is_static() && owner.is_some_and(|o| std::ptr::eq(m.container, o)) {
                        captures_this = true;
                    }
                }
            }
        }
    }

    let mut slots = Vec::new();
    let mut fields = Vec::new();
    let mut field_mask = 0u64;
    if field_context {
        if let Some(owner) = owner {
            for m in owner.members().all.iter().copied() {
                if m.is_static() || m.is_const() || m.flags.has(Flags::FIXED) {
                    continue;
                }
                let auto = m.is_property() && m.flags.has(Flags::AUTO);
                if !(m.is_field() || auto) {
                    continue;
                }
                if m.decl.is_some_and(|d| d.child(Field::Value).is_some()) {
                    continue;
                }
                if slots.len() >= 62 {
                    return;
                }
                let i = slots.len();
                slots.push(HiddenSlot { kind: SlotKind::Field, name: m.name, hidden: hidden_struct(project, m.ty), property: auto });
                fields.push((m, i));
                field_mask |= 1 << i;
            }
        }
    }

    let mut locals = rustc_hash::FxHashMap::default();
    let mut out_slots = Vec::new();
    for l in model.locals() {
        if l.function() != Some(node) || captured.contains(&l) {
            continue;
        }
        let out = l.decl.is(Kind::Parameter) && (l.kind == LocalKind::Out || l.kind == LocalKind::Parameter && l.flags.has(Flags::OUT));
        if !out && l.kind != LocalKind::Local && l.kind != LocalKind::Out {
            continue;
        }
        if !l.ty.is_value_type() || l.ty.has_error() {
            continue;
        }
        if slots.len() >= 62 {
            return;
        }
        let i = slots.len();
        slots.push(HiddenSlot {
            kind: SlotKind::Local { out, decl_start: l.decl.start() },
            name: l.name,
            hidden: hidden_struct(project, l.ty),
            property: false,
        });
        locals.insert(l, i);
        if out {
            out_slots.push(i);
        }
    }
    if slots.is_empty() {
        return;
    }

    let mut walk = HiddenWalk {
        model,
        project,
        slots,
        locals,
        fields,
        out_slots,
        field_context,
        field_mask,
        captures_this,
        breaks: NEVER,
        continues: NEVER,
        pending: None,
        exits: Vec::new(),
        seen_this: false,
        found: Vec::new(),
    };
    let end = match body.kind() {
        Kind::ArrowExpressionClause => walk.each(body, 0),
        _ => walk.statement(body, 0),
    };
    if end != NEVER {
        walk.exits.push(end);
    }
    let at = node.name().or_else(|| node.operator()).or_else(|| node.first_named()).unwrap_or(node);
    for &i in &walk.out_slots {
        if walk.exits.iter().any(|s| s & (1 << i) == 0) {
            walk.found.push(("CS8882", at, walk.slots[i].name.to_string()));
        }
    }
    if walk.field_context {
        for &(_, i) in &walk.fields {
            let slot = walk.slots[i];
            if slot.hidden && walk.exits.iter().any(|s| s & (1 << i) == 0) {
                walk.found.push((if slot.property { "CS8880" } else { "CS8881" }, at, slot.name.to_string()));
            }
        }
    }
    let found = std::mem::take(&mut walk.found);
    for (id, at, name) in found {
        let message = match id {
            "CS8880" => format!("Auto-implemented property `{name}` must be assigned before the constructor returns"),
            "CS8881" => format!("Field `{name}` must be assigned before the constructor returns"),
            "CS8882" => format!("The `out` parameter `{name}` must be assigned before leaving this method"),
            "CS8883" | "CS8884" => format!("`{name}` may be read before its containing struct is assigned"),
            "CS8885" => "The `this` object cannot be used before its fields are assigned".to_string(),
            "CS8886" => format!("Use of unassigned `out` parameter `{name}`"),
            "CS8887" => format!("Use of unassigned local variable `{name}`"),
            "CS9016" => format!("Auto-implemented property `{name}` may still have its default value here"),
            "CS9017" => format!("Field `{name}` may still have its default value here"),
            _ => String::new(),
        };
        ctx.report(id, at, message);
    }
}

impl<'a, 'm> HiddenWalk<'a, 'm> {
    fn slot(&self, node: Node<'a>) -> Option<usize> {
        let node = node.unparen();
        match node.kind() {
            Kind::Identifier | Kind::GenericName if node.field() != Field::Name => {
                if let Sym::Local(l) = self.model.sym(node) {
                    return self.locals.get(&l).copied();
                }
                let m = self.model.member(node)?;
                self.fields.iter().find(|(x, _)| std::ptr::eq(*x, m)).map(|(_, i)| *i)
            }
            Kind::MemberAccessExpression => {
                let e = node.expr()?.unparen();
                if !e.is(Kind::This) {
                    return None;
                }
                let m = self.model.member(node)?;
                self.fields.iter().find(|(x, _)| std::ptr::eq(*x, m)).map(|(_, i)| *i)
            }
            _ => None,
        }
    }

    fn bit(i: usize) -> Set {
        1 << i
    }

    fn read(&mut self, at: Node<'a>, i: usize, set: Set) {
        if set & Self::bit(i) != 0 {
            return;
        }
        let slot = self.slots[i];
        match slot.kind {
            SlotKind::Field => {
                if slot.hidden {
                    let id = if slot.property { "CS9016" } else { "CS9017" };
                    self.found.push((id, at, slot.name.to_string()));
                }
            }
            SlotKind::Local { out, decl_start } => {
                if at.start() < decl_start || !slot.hidden {
                    return;
                }
                self.found.push((if out { "CS8886" } else { "CS8887" }, at, slot.name.to_string()));
            }
        }
    }

    fn use_this(&mut self, at: Node<'a>, set: Set) {
        if !self.field_context || self.captures_this {
            return;
        }
        let unassigned: Vec<usize> = self.fields.iter().map(|(_, i)| *i).filter(|i| set & Self::bit(*i) == 0).collect();
        if unassigned.is_empty() || unassigned.iter().any(|i| !self.slots[*i].hidden) {
            return;
        }
        if !self.seen_this {
            self.seen_this = true;
            self.found.push(("CS8885", at, String::new()));
        }
    }

    fn assign(&mut self, target: Node<'a>, set: Set) -> Set {
        let target = target.unparen();
        if target.is(Kind::TupleExpression) {
            return target.find_all(Kind::Argument).filter_map(Node::expr).fold(set, |s, e| self.assign(e, s));
        }
        if target.is(Kind::This) {
            return set | self.field_mask;
        }
        match self.slot(target) {
            Some(i) => set | Self::bit(i),
            None => set,
        }
    }

    fn each(&mut self, node: Node<'a>, set: Set) -> Set {
        node.named().fold(set, |s, n| self.any(n, s))
    }

    fn any(&mut self, node: Node<'a>, set: Set) -> Set {
        if node.kind().is_statement() || node.is(Kind::Block) { self.statement(node, set) } else { self.expression(node, set) }
    }

    fn optional(&mut self, node: Option<Node<'a>>, set: Set) -> Set {
        node.map_or(set, |n| self.any(n, set))
    }

    fn looped(&mut self, run: impl FnOnce(&mut Self) -> Set) -> Set {
        let outer = (std::mem::replace(&mut self.breaks, NEVER), std::mem::replace(&mut self.continues, NEVER));
        let end = run(self);
        let end = end & self.breaks;
        (self.breaks, self.continues) = outer;
        end
    }

    fn statement(&mut self, node: Node<'a>, set: Set) -> Set {
        match node.kind() {
            Kind::IfStatement => {
                let Some(c) = node.condition() else { return set };
                let (yes, no) = self.condition(c, set);
                let then = self.optional(node.child(Field::Consequence), yes);
                let other = self.optional(node.child(Field::Alternative), no);
                then & other
            }
            Kind::ElseClause => self.each(node, set),
            Kind::WhileStatement => self.looped(|w| {
                let (yes, no) = node.condition().map_or((set, set), |c| w.condition(c, set));
                w.optional(node.body(), yes);
                no
            }),
            Kind::DoStatement => self.looped(|w| {
                let end = w.optional(node.body(), set) & w.continues;
                node.condition().map_or(end, |c| w.condition(c, end).1)
            }),
            Kind::ForStatement => self.looped(|w| {
                let (condition, body) = (node.condition(), node.body());
                let before = condition.or(body).map_or(0, Node::start);
                let start = node.named().take_while(|n| n.end() <= before && Some(*n) != condition).fold(set, |s, n| w.any(n, s));
                let (yes, no) = condition.map_or((start, NEVER), |c| w.condition(c, start));
                let end = w.optional(body, yes) & w.continues;
                let steps =
                    node.named().filter(|n| condition.is_none_or(|c| n.start() >= c.end()) && n.start() >= before && Some(*n) != body && Some(*n) != condition);
                steps.fold(end, |s, n| w.any(n, s));
                no
            }),
            Kind::ForeachStatement => self.looped(|w| {
                let start = w.optional(node.expr(), set);
                w.optional(node.body(), start);
                start
            }),
            Kind::SwitchStatement => {
                let outer = std::mem::replace(&mut self.breaks, NEVER);
                let start = self.optional(node.expr(), set);
                let mut end = NEVER;
                let mut complete = false;
                for section in node.walk_same_function().filter(|n| n.is(Kind::SwitchSection) && n.ancestor(Kind::SwitchStatement) == Some(node)) {
                    complete |= section.children().any(|c| c.text().starts_with("default"));
                    end &= self.each(section, start);
                }
                end &= self.breaks & if complete { NEVER } else { start };
                self.breaks = outer;
                end
            }
            Kind::TryStatement => {
                let finally = node.find(Kind::FinallyClause);
                let outer = if finally.is_some() { self.pending.replace(Vec::new()) } else { None };
                let mut end = node.body().or_else(|| node.find(Kind::Block)).map_or(set, |b| self.statement(b, set));
                for c in node.find_all(Kind::CatchClause) {
                    end &= self.each(c, set);
                }
                let Some(f) = finally else { return end };
                let returns = std::mem::replace(&mut self.pending, outer).unwrap_or_default();
                let after = self.each(f, set);
                for (_, s) in returns {
                    let s = s | after;
                    if s != NEVER {
                        self.exits.push(s);
                    }
                }
                end | after
            }
            Kind::BreakStatement => {
                self.breaks &= set;
                NEVER
            }
            Kind::ContinueStatement => {
                self.continues &= set;
                NEVER
            }
            Kind::ReturnStatement => {
                let end = self.each(node, set);
                if end != NEVER {
                    match &mut self.pending {
                        Some(p) => p.push((node, end)),
                        None => self.exits.push(end),
                    }
                }
                NEVER
            }
            Kind::ThrowStatement => {
                self.each(node, set);
                NEVER
            }
            Kind::LocalFunctionStatement => set,
            _ => self.each(node, set),
        }
    }

    fn condition(&mut self, node: Node<'a>, set: Set) -> (Set, Set) {
        let node = node.unparen();
        if let Some(Const::Bool(b)) = self.model.constant(node) {
            return if *b { (set, NEVER) } else { (NEVER, set) };
        }
        match (node.kind(), node.op()) {
            (Kind::PrefixUnaryExpression, "!") => {
                let (yes, no) = node.expr().map_or((set, set), |e| self.condition(e, set));
                (no, yes)
            }
            (Kind::BinaryExpression, op @ ("&&" | "||")) => {
                let (Some(l), Some(r)) = (node.left(), node.right()) else { return (set, set) };
                let (yes, no) = self.condition(l, set);
                if op == "&&" {
                    let (y, n) = self.condition(r, yes);
                    (y, no & n)
                } else {
                    let (y, n) = self.condition(r, no);
                    (yes & y, n)
                }
            }
            _ => {
                let end = self.expression(node, set);
                (end, end)
            }
        }
    }

    fn expression(&mut self, node: Node<'a>, set: Set) -> Set {
        if node.kind().is_type() && !node.is(Kind::Identifier) || node.kind().is_lambda() {
            return set;
        }
        match node.kind() {
            Kind::VariableDeclarator => {
                let value = node.child(Field::Value);
                let end = self.optional(value, set);
                if value.is_some() {
                    if let Some(l) = self.model.declared(node) {
                        if let Some(i) = self.locals.get(&l).copied() {
                            return end | Self::bit(i);
                        }
                    }
                }
                end
            }
            Kind::AssignmentExpression => {
                let (Some(l), Some(r)) = (node.left().map(Node::unparen), node.right()) else { return set };
                if l.is_any(&[Kind::This, Kind::TupleExpression]) {
                    let end = self.expression(r, set);
                    return self.assign(l, end);
                }
                if let Some(i) = self.slot(l) {
                    if node.op() != "=" {
                        self.read(l, i, set);
                    }
                    let end = self.expression(r, set);
                    return end | Self::bit(i);
                }
                let end = self.expression(l, set);
                self.expression(r, end)
            }
            Kind::PrefixUnaryExpression if node.op() == "&" => node.expr().map_or(set, |e| self.assign(e, set)),
            Kind::PrefixUnaryExpression | Kind::PostfixUnaryExpression if matches!(node.op(), "++" | "--") => {
                if let Some(e) = node.expr() {
                    if let Some(i) = self.slot(e) {
                        self.read(e, i, set);
                        return set | Self::bit(i);
                    }
                    return self.expression(e, set);
                }
                set
            }
            Kind::BinaryExpression if matches!(node.op(), "&&" | "||") => {
                let (yes, no) = self.condition(node, set);
                yes & no
            }
            Kind::BinaryExpression if node.op() == "??" => {
                let start = self.optional(node.left(), set);
                self.optional(node.right(), start);
                start
            }
            Kind::ConditionalExpression => {
                let (yes, no) = node.condition().map_or((set, set), |c| self.condition(c, set));
                let yes = self.optional(node.child(Field::Consequence), yes);
                yes & self.optional(node.child(Field::Alternative), no)
            }
            Kind::ConditionalAccessExpression => {
                let start = self.optional(node.first_named(), set);
                node.named().skip(1).fold(start, |s, n| self.any(n, s));
                start
            }
            Kind::SwitchExpression => {
                let start = self.optional(node.first_named(), set);
                node.find_all(Kind::SwitchExpressionArm).fold(NEVER, |s, a| s & self.each(a, start))
            }
            Kind::ThrowExpression => {
                self.each(node, set);
                NEVER
            }
            Kind::InvocationExpression if node.expr().is_some_and(|e| e.text() == "nameof") => set,
            Kind::Argument if node.has_modifier("out") => {
                let Some(e) = node.expr() else { return set };
                let e = e.unparen();
                if let Some(i) = self.slot(e) {
                    return set | Self::bit(i);
                }
                if let Some(l) = self.model.declared(e) {
                    if let Some(i) = self.locals.get(&l).copied() {
                        return set | Self::bit(i);
                    }
                }
                if let Some(n) = e.name() {
                    if let Sym::Local(l) = self.model.sym(n) {
                        if let Some(i) = self.locals.get(&l).copied() {
                            return set | Self::bit(i);
                        }
                    }
                }
                if let Some(d) = e.find(Kind::VariableDeclarator) {
                    if let Some(l) = self.model.declared(d) {
                        if let Some(i) = self.locals.get(&l).copied() {
                            return set | Self::bit(i);
                        }
                    }
                }
                self.expression(e, set)
            }
            Kind::Argument if node.has_modifier("ref") => {
                let end = self.each(node, set);
                node.expr().filter(|e| self.slot(*e).is_some()).map_or(end, |e| self.assign(e, end))
            }
            Kind::This => {
                self.use_this(node, set);
                set
            }
            Kind::MemberAccessExpression => {
                if let Some(i) = self.slot(node) {
                    self.read(node, i, set);
                    return set;
                }
                let Some(e) = node.expr() else { return set };
                let receiver = self.slot(e.unparen());
                let end = self.expression(e, set);
                if let Some(m) =
                    self.model.member(node).filter(|m| (m.is_field() || m.is_property() && m.flags.has(Flags::AUTO)) && hidden_struct(self.project, m.ty))
                {
                    let read_id = if m.is_property() { "CS8883" } else { "CS8884" };
                    if let Some(i) = receiver {
                        if set & Self::bit(i) == 0 {
                            match self.slots[i].kind {
                                SlotKind::Local { out: false, decl_start } if node.start() >= decl_start => {
                                    self.found.push((read_id, node, m.name.to_string()));
                                }
                                SlotKind::Local { out: true, .. } => {
                                    self.found.push((read_id, node, m.name.to_string()));
                                }
                                SlotKind::Field if self.field_context => {
                                    self.found.push(("CS9017", node, m.name.to_string()));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                end
            }
            Kind::Identifier | Kind::GenericName if node.field() != Field::Name => {
                if let Some(i) = self.slot(node) {
                    self.read(node, i, set);
                    return set;
                }
                if !self.field_context {
                    return set;
                }
                let own = |m: MemberRef<'a>| {
                    !m.is_static()
                        && !matches!(m.kind, MemberKind::Constructor | MemberKind::Field)
                        && m.decl.is_none_or(|d| !d.is(Kind::LocalFunctionStatement))
                };
                let inherited = |m: MemberRef<'a>| {
                    let owner = self.model.enclosing_type(node);
                    owner.is_some_and(|o| std::ptr::eq(m.container, o)) || !m.container.is_source()
                };
                let unused = |m: MemberRef<'a>| m.is_field() || m.flags.has(Flags::AUTO);
                let used = self.model.member(node).filter(|m| own(*m) && inherited(*m) && !unused(*m));
                let Some(m) = used else { return set };
                self.use_this(node, set);
                let owner = self.model.enclosing_type(node);
                if owner.is_some_and(|o| std::ptr::eq(m.container, o)) { NEVER } else { set }
            }
            _ => self.each(node, set),
        }
    }
}

/// `cref` parameters that name a nested type of a generic type without qualifying it.
fn doc_crefs<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    if !ctx.project.info.documentation {
        return;
    }
    let file = ctx.file;
    let mut comments = file.comments.iter().filter(|c| c.doc).peekable();
    let mut leaf = Some(root.first_leaf());
    while let Some(first) = comments.next() {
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
        let Some(owner) = owner else { continue };
        let text = file.slice(first.start..end);
        let mut at = 0;
        while let Some(rel) = text[at..].find("cref=") {
            let key = at + rel;
            let rest = &text[key + 5..];
            let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                at = key + 5;
                continue;
            };
            let start = key + 6;
            let Some(len) = rest[1..].find(quote) else { break };
            cref_parameters(ctx, owner, first.start + start as u32, &text[start..start + len]);
            at = start + len + 1;
        }
    }
}

fn cref_parameters<'a>(ctx: &mut Ctx<'a, '_>, owner: Node<'a>, at: u32, text: &str) {
    let Some(open) = text.find('(') else { return };
    let Some(close) = text.rfind(')').filter(|c| *c > open) else { return };
    let before = &text[..open];
    let (path, member) = match before.rsplit_once('.') {
        Some((path, member)) => (Some(path), member),
        None => (None, before),
    };
    let scope = ctx.model.type_at(owner).or_else(|| ctx.model.enclosing_type(owner));
    let env = ctx.project.env(owner, scope);
    let owner_ty = match path {
        Some(path) => resolve_cref_type(ctx, env, path).and_then(Ty::def),
        None => scope,
    };
    let Some(owner_ty) = owner_ty else { return };
    let member = member.split('{').next().unwrap_or(member);
    let candidates: Vec<MemberRef<'a>> = owner_ty.members().named(member).iter().copied().filter(|m| m.is_method()).collect();
    if candidates.is_empty() {
        return;
    }
    let inner = &text[open + 1..close];
    let mut ranges = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in inner.char_indices() {
        match c {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                ranges.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
    }
    if !inner.trim().is_empty() {
        ranges.push((start, inner.len()));
    }
    let explicit_generic = path.is_some_and(|p| p.contains('{'));
    let mut nested = None;
    let mut types = Vec::new();
    for (s, e) in &ranges {
        let raw = inner[*s..*e].trim();
        if raw.is_empty() {
            return;
        }
        let offset = inner[*s..*e].find(raw).unwrap_or(0);
        let base = open + 1 + s + offset;
        types.push(resolve_cref_type(ctx, env, raw));
        if nested.is_none() && contains_unqualified_nested(ctx, env, raw) {
            nested = Some(base..base + raw.len());
        }
    }
    let Some(range) = nested else { return };
    let resolves = candidates.iter().any(|m| {
        m.params.len() == types.len()
            && m.params.iter().zip(&types).all(|(p, t)| {
                let expected = Found { member: m, owner: owner_ty.self_ty() }.map(p.ty);
                t.is_some_and(|t| t.bare(ctx.project.world).same(expected.bare(ctx.project.world)))
            })
    });
    if !resolves || explicit_generic {
        let start = at + range.start as u32;
        ctx.report("CS8018", start..start + range.len() as u32, "Within `cref`, a nested type of a generic type needs its outer type");
    }
}

fn resolve_cref_type<'a>(ctx: &Ctx<'a, '_>, env: cslint_lint::semantic::world::Env<'a, '_>, text: &str) -> Option<Ty<'a>> {
    let mut text = text.trim();
    loop {
        if let Some(rest) = text.strip_suffix("[]") {
            text = rest.trim();
        } else if let Some(rest) = text.strip_suffix('?') {
            text = rest.trim();
        } else if let Some(rest) = text.strip_suffix('*') {
            text = rest.trim();
        } else {
            break;
        }
    }
    let text = text.strip_prefix("global::").unwrap_or(text);
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '.' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    fn parse(s: &str) -> (&str, usize) {
        match s.split_once('{') {
            Some((name, rest)) => {
                let body = rest.trim_end_matches('}').trim();
                (name.trim(), if body.is_empty() { 0 } else { body.split(',').count() })
            }
            None => (s.trim(), 0),
        }
    }
    let (name, arity) = parse(parts[0]);
    let mut ty = match env.simple(ctx.file, name, arity) {
        Some(cslint_lint::semantic::world::Named::Type(t)) => t,
        Some(cslint_lint::semantic::world::Named::Param(p)) => return Some(Ty::param(ctx.project.world, p)),
        _ => return None,
    };
    for part in &parts[1..] {
        let (name, arity) = parse(part);
        ty = ty.nested().iter().copied().find(|t| t.name == name && t.arity == arity)?;
    }
    Some(ty.self_ty())
}

fn contains_unqualified_nested<'a>(ctx: &Ctx<'a, '_>, env: cslint_lint::semantic::world::Env<'a, '_>, text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut qualified = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'.' {
            qualified = true;
            i += 1;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' || b == b'@' {
            let start = i;
            if b == b'@' {
                i += 1;
            }
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let name = text[start..i].trim_start_matches('@');
            if !qualified && !matches!(name, "ref" | "out" | "in" | "params" | "scoped") {
                let rest = text[i..].trim_start();
                let arity = rest.strip_prefix('{').map_or(0, |after| {
                    let body = after.split('}').next().unwrap_or("").trim();
                    if body.is_empty() { 0 } else { body.split(',').count() }
                });
                if let Some(cslint_lint::semantic::world::Named::Type(t)) = env.simple(ctx.file, name, arity) {
                    if std::iter::successors(Some(t), |t| t.container).skip(1).any(|t| t.arity > 0) {
                        return true;
                    }
                }
            }
            qualified = false;
        } else {
            qualified = false;
            i += 1;
        }
    }
    false
}

/// Local names that the Windows PDB cannot store.
fn long_local_names<'a>(ctx: &mut Ctx<'a, '_>, _: Node<'a>) {
    let properties = &ctx.project.info.properties;
    let debug_type = properties.get("debugtype").map_or("", String::as_str).to_ascii_lowercase();
    if !matches!(debug_type.as_str(), "full" | "pdbonly") {
        return;
    }
    if matches!(properties.get("debugsymbols").map(String::as_str).map(str::to_ascii_lowercase).as_deref(), Some("false" | "0" | "no" | "off")) {
        return;
    }
    let locals: Vec<_> = ctx
        .model
        .locals()
        .filter(|l| std::ptr::eq(l.decl.file(), ctx.file))
        .filter(|l| {
            matches!(
                l.kind,
                LocalKind::Local
                    | LocalKind::Const
                    | LocalKind::Foreach
                    | LocalKind::Using
                    | LocalKind::Catch
                    | LocalKind::Pattern
                    | LocalKind::Out
                    | LocalKind::Range
                    | LocalKind::Deconstruction
                    | LocalKind::Fixed
            )
        })
        .filter(|l| l.name.len() > 2046)
        .collect();
    for l in locals {
        ctx.report("CS8029", l.decl, "This local name is too long for the debug information");
    }
}

// ---- assembly references and added modules ----

const KNOWN_ASSEMBLY_ATTRIBUTES: &[&str] = &[
    "AssemblyTitle",
    "AssemblyDescription",
    "AssemblyConfiguration",
    "AssemblyCulture",
    "AssemblyVersion",
    "AssemblyCompany",
    "AssemblyProduct",
    "AssemblyInformationalVersion",
    "AssemblyCopyright",
    "AssemblyTrademark",
    "AssemblyKeyFile",
    "AssemblyKeyName",
    "AssemblyAlgorithmId",
    "AssemblyFlags",
    "AssemblyDelaySign",
    "AssemblyFileVersion",
    "SatelliteContractVersion",
    "AssemblySignatureKey",
];

fn simple_attribute_name(name: &str) -> &str {
    let last = name.rsplit(['.', ':']).next().unwrap_or(name);
    last.strip_suffix("Attribute").unwrap_or(last)
}

fn const_text(value: &Const) -> String {
    match value {
        Const::Null => "null".into(),
        Const::Bool(b) => format!("bool:{b}"),
        Const::Int(v) => format!("int:{v}"),
        Const::Float(v) => format!("float:{v}"),
        Const::Decimal(v) => format!("decimal:{v}"),
        Const::Str(v) => format!("str:{v}"),
    }
}

fn attr_value_text<'a>(value: &AttrValue<'a>) -> String {
    match value {
        AttrValue::Const(c) => const_text(c),
        AttrValue::Array(items) => format!("[{}]", items.iter().map(attr_value_text).collect::<Vec<_>>().join(",")),
        AttrValue::Type(t) => format!("type:{}", t.def().map_or("?", |d| d.name)),
    }
}

/// Assembly attributes in source: simple name and normalized arguments.
fn source_assembly_attributes<'a>(ctx: &Ctx<'a, '_>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for attr in ctx.project.files.iter().flat_map(|f| assembly_attributes(f)) {
        let Some(name) = attr.name() else { continue };
        let simple = simple_attribute_name(name.text()).to_string();
        let args: Vec<String> = attr
            .args()
            .filter_map(|a| a.expr())
            .map(|e| {
                if std::ptr::eq(e.file(), ctx.file) {
                    ctx.model.constant(e).map_or_else(|| e.text().trim().to_string(), const_text)
                } else {
                    e.text().trim().to_string()
                }
            })
            .collect();
        out.push((simple, args.join(",")));
    }
    out
}

fn module_attribute_name<'a>(attr: &cslint_lint::semantic::symbol::Attr<'a>) -> String {
    attr.ty.def().map_or_else(String::new, |d| simple_attribute_name(d.name).to_string())
}

fn added_modules<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !first_file(ctx) || ctx.project.info.add_modules.is_empty() {
        return;
    }
    let at = node.first_leaf();
    let source = source_assembly_attributes(ctx);
    let assembly_compliant = source.iter().any(|(name, args)| name == "CLSCompliant" && args == "bool:true");
    for path in &ctx.project.info.add_modules {
        let Some(module) = cslint_lint::semantic::world::load_module(path, ctx.project.world) else { continue };
        let module_name = module.module_name().or_else(|| path.file_name().and_then(|n| n.to_str())).unwrap_or("").to_string();
        let attrs = module.attributes();
        if assembly_compliant && !attrs.iter().any(|a| module_attribute_name(a) == "CLSCompliant") {
            ctx.report("CS3013", at, format!("Added module `{module_name}` must be marked with `CLSCompliant` to match the assembly"));
        }
        for attr in attrs {
            let name = module_attribute_name(attr);
            if !KNOWN_ASSEMBLY_ATTRIBUTES.contains(&name.as_str()) {
                continue;
            }
            let module_args = attr.args.iter().map(attr_value_text).collect::<Vec<_>>().join(",");
            if let Some((_, source_args)) = source.iter().find(|(n, _)| *n == name) {
                if *source_args != module_args {
                    ctx.report("CS7090", at, format!("Attribute `{name}Attribute` from module `{module_name}` is ignored in favor of the source attribute"));
                }
            }
        }
    }
}

const PREDEFINED_TYPES: &[(&str, &str, usize)] = &[
    ("System", "Object", 0),
    ("System", "Void", 0),
    ("System", "Boolean", 0),
    ("System", "Char", 0),
    ("System", "SByte", 0),
    ("System", "Byte", 0),
    ("System", "Int16", 0),
    ("System", "UInt16", 0),
    ("System", "Int32", 0),
    ("System", "UInt32", 0),
    ("System", "Int64", 0),
    ("System", "UInt64", 0),
    ("System", "Decimal", 0),
    ("System", "Single", 0),
    ("System", "Double", 0),
    ("System", "String", 0),
    ("System", "IntPtr", 0),
    ("System", "UIntPtr", 0),
    ("System", "ValueType", 0),
    ("System", "Enum", 0),
    ("System", "Delegate", 0),
    ("System", "MulticastDelegate", 0),
    ("System", "Array", 0),
    ("System", "Nullable", 1),
    ("System", "Exception", 0),
    ("System", "Attribute", 0),
    ("System", "Type", 0),
    ("System", "Math", 0),
    ("System", "Convert", 0),
    ("System", "Guid", 0),
    ("System", "AttributeUsageAttribute", 0),
    ("System", "ParamArrayAttribute", 0),
    ("System", "NonSerializedAttribute", 0),
    ("System", "STAThreadAttribute", 0),
    ("System", "CLSCompliantAttribute", 0),
    ("System", "FlagsAttribute", 0),
    ("System", "IEquatable", 1),
    ("System", "Action", 0),
    ("System", "Action", 1),
    ("System", "Func", 1),
    ("System", "Func", 2),
    ("System.Collections", "IList", 0),
    ("System.Collections", "ICollection", 0),
    ("System.Collections.Generic", "List", 1),
    ("System.Collections.Generic", "EqualityComparer", 1),
    ("System.Collections.Generic", "IEnumerable", 1),
    ("System.Linq", "Enumerable", 0),
    ("System.Runtime.CompilerServices", "ExtensionAttribute", 0),
    ("System.Runtime.CompilerServices", "CompilerGeneratedAttribute", 0),
    ("System.Runtime.CompilerServices", "InternalsVisibleToAttribute", 0),
    ("System.Runtime.CompilerServices", "DynamicAttribute", 0),
    ("System.Runtime.InteropServices", "GuidAttribute", 0),
    ("System.Runtime.InteropServices", "ComVisibleAttribute", 0),
    ("System.Runtime.InteropServices", "StructLayoutAttribute", 0),
];

fn global_reference_assemblies<'a>(ctx: &Ctx<'a, '_>) -> Vec<&'a Assembly<'a>> {
    let info = &ctx.project.info;
    let mut out: Vec<&'a Assembly<'a>> = Vec::new();
    for path in &info.references {
        if info.aliased_references.contains(path) {
            continue;
        }
        let Some(a) = ctx.project.world.assembly_at(path) else { continue };
        if !out.iter().any(|x| std::ptr::eq(*x, a)) {
            out.push(a);
        }
    }
    out
}

fn assembly_defines(a: &Assembly, ns: &str, name: &str, arity: usize) -> bool {
    a.types.get().is_some_and(|types| {
        types.iter().any(|t| t.container.is_none() && t.access == Access::Public && t.namespace == ns && t.name == name && t.arity == arity)
    })
}

fn duplicate_predefined<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !first_file(ctx) {
        return;
    }
    let assemblies = global_reference_assemblies(ctx);
    for (ns, name, arity) in PREDEFINED_TYPES {
        let found: Vec<&'a Assembly<'a>> = assemblies.iter().copied().filter(|a| assembly_defines(a, ns, name, *arity)).collect();
        if found.len() > 1 {
            ctx.report(
                "CS1685",
                node.first_leaf(),
                format!("Predefined type `{ns}.{name}` is defined in multiple assemblies in the global alias; using the definition from `{}`", found[0].name),
            );
        }
    }
}

/// Every identifier-like word in the sources of the project.
fn source_words<'a>(ctx: &Ctx<'a, '_>) -> FxHashSet<&'a str> {
    ctx.project.files.iter().flat_map(|f| f.text.split(|c: char| !c.is_alphanumeric() && c != '_')).collect()
}

fn assembly_used_in_source(words: &FxHashSet<&str>, a: &Assembly) -> bool {
    a.types.get().is_some_and(|types| types.iter().any(|t| t.access == Access::Public && t.container.is_none() && words.contains(t.name)))
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5a827999),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let temp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn strong_keys_match<'a>(definition: &'a Assembly<'a>, reference: &AssemblyReference) -> bool {
    let key = definition.public_key();
    if key.is_empty() || reference.key.is_empty() {
        return false;
    }
    if reference.key == key {
        return true;
    }
    reference.key.len() == 8 && reference.key.iter().copied().eq(sha1(key)[12..20].iter().rev().copied())
}

fn unified_references<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !first_file(ctx) {
        return;
    }
    let info = &ctx.project.info;
    let definitions: Vec<&'a Assembly<'a>> = info.references.iter().filter_map(|p| ctx.project.world.assembly_at(p)).collect();
    let words = source_words(ctx);
    let mut reported: Vec<(&'static str, String, String)> = Vec::new();
    for path in &info.references {
        let Some(dependent) = ctx.project.world.assembly_at(path) else { continue };
        if !assembly_used_in_source(&words, dependent) {
            continue;
        }
        for reference in dependent.references() {
            if reference.version == (0, 0, 0, 0) {
                continue;
            }
            let candidate = definitions
                .iter()
                .copied()
                .filter(|d| d.name.eq_ignore_ascii_case(&reference.name) && d.version > reference.version && strong_keys_match(d, &reference))
                .min_by_key(|d| d.version);
            let Some(definition) = candidate else { continue };
            let id = if definition.version.0 == reference.version.0 && definition.version.1 == reference.version.1 { "CS1702" } else { "CS1701" };
            let key = (id, dependent.name.clone(), reference.name.clone());
            if reported.iter().any(|(i, d, r)| *i == key.0 && *d == key.1 && *r == key.2) {
                continue;
            }
            reported.push(key);
            ctx.report(
                id,
                node.first_leaf(),
                format!(
                    "Assembly reference `{}` used by `{}` is assumed to match `{}`; runtime policy may be needed",
                    reference.name, dependent.name, definition.name
                ),
            );
        }
    }
}

fn indirect_embedded<'a>(ctx: &mut Ctx<'a, '_>, node: Node<'a>) {
    if !first_file(ctx) {
        return;
    }
    let info = &ctx.project.info;
    if info.embed_interop_references.is_empty() {
        return;
    }
    let words = source_words(ctx);
    let linked: Vec<&'a Assembly<'a>> = info
        .references
        .iter()
        .filter(|p| info.embed_interop_references.contains(*p))
        .filter_map(|p| ctx.project.world.assembly_at(p))
        .filter(|a| a.attributes().iter().any(|x| x.is("ImportedFromTypeLibAttribute") || x.is("PrimaryInteropAssemblyAttribute")))
        .filter(|a| assembly_used_in_source(&words, a))
        .collect();
    if linked.is_empty() {
        return;
    }
    for path in &info.references {
        if info.embed_interop_references.contains(path) {
            continue;
        }
        let Some(other) = ctx.project.world.assembly_at(path) else { continue };
        if !assembly_used_in_source(&words, other) {
            continue;
        }
        for interop in &linked {
            if other.references().iter().any(|r| r.name.eq_ignore_ascii_case(&interop.name)) {
                ctx.report(
                    "CS1762",
                    node.first_leaf(),
                    format!(
                        "A reference to embedded interop assembly `{}` was created indirectly through `{}`; consider changing `EmbedInteropTypes`",
                        interop.name, other.name
                    ),
                );
            }
        }
    }
}
