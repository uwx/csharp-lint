//! Constant values: literal decoding and folding.

use super::symbol::*;
use super::ty::Ty;
use super::world::{Env, Named, Project, identifier};
use crate::syntax::{Field, Kind, Node};
use std::cell::RefCell;

/// Value of a string literal token; `None` for UTF-8 literals.
pub fn string_value(node: Node) -> Option<String> {
    let text = node.text();
    if text.ends_with("u8") || text.ends_with("U8") {
        return None;
    }
    match node.kind() {
        Kind::StringLiteral => unescape(text.get(1..text.len().checked_sub(1)?)?),
        Kind::VerbatimStringLiteral => Some(text.get(2..text.len().checked_sub(1)?)?.replace("\"\"", "\"")),
        Kind::RawStringLiteral => {
            let quotes = text.bytes().take_while(|b| *b == b'"').count();
            let inner = text.get(quotes..text.len().checked_sub(quotes)?)?;
            if !inner.contains('\n') {
                return Some(inner.to_string());
            }
            // The first and last lines hold the delimiters; the last one's indentation is removed everywhere.
            let mut lines: Vec<&str> = inner.split('\n').collect();
            let indent = lines.pop()?;
            lines.remove(0);
            let lines: Vec<&str> = lines.iter().map(|l| l.strip_prefix(indent).unwrap_or(l.trim_start())).collect();
            Some(lines.join("\n").trim_end_matches('\r').to_string())
        }
        _ => None,
    }
}

/// Decodes C# escapes.
pub fn unescape(text: &str) -> Option<String> {
    if !text.contains('\\') {
        return Some(text.to_string());
    }
    let mut out = String::new();
    let mut high: Option<u16> = None;
    let mut chars = text.chars().peekable();
    let mut push_unit = |out: &mut String, unit: u32| {
        if (0xd800..0xdc00).contains(&unit) {
            high = Some(unit as u16);
        } else if let (Some(h), true) = (high, (0xdc00..0xe000).contains(&unit)) {
            out.push(char::decode_utf16([h, unit as u16]).next().and_then(Result::ok).unwrap_or('\u{fffd}'));
            high = None;
        } else {
            out.push(char::from_u32(unit).unwrap_or('\u{fffd}'));
        }
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let c = chars.next()?;
        let (max, min) = match c {
            'u' => (4, 4),
            'U' => (8, 8),
            'x' => (4, 1),
            _ => {
                out.push(match c {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '0' => '\0',
                    'a' => '\u{7}',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'v' => '\u{b}',
                    'e' => '\u{1b}',
                    '\\' | '\'' | '"' => c,
                    _ => return None,
                });
                continue;
            }
        };
        let mut value = 0;
        let mut count = 0;
        while count < max {
            let Some(d) = chars.peek().and_then(|c| c.to_digit(16)) else { break };
            value = value * 16 + d;
            chars.next();
            count += 1;
        }
        if count < min {
            return None;
        }
        push_unit(&mut out, value);
    }
    Some(out)
}

/// Value and type of a numeric or character literal.
pub fn number_value(node: Node) -> Option<(Const, Special)> {
    let text: String = node.text().chars().filter(|c| *c != '_').collect();
    let lower = text.to_ascii_lowercase();
    match node.kind() {
        Kind::CharacterLiteral => {
            let inner = unescape(text.get(1..text.len().checked_sub(1)?)?)?;
            let mut units = inner.encode_utf16();
            Some((Const::Int(i128::from(units.next()?)), Special::Char))
        }
        Kind::RealLiteral => {
            let digits = lower.trim_end_matches(['f', 'd', 'm']);
            Some(match lower.as_bytes().last()? {
                b'f' => (Const::Float(f64::from(digits.parse::<f32>().ok()?)), Special::Single),
                b'm' => (Const::Decimal(digits.to_string()), Special::Decimal),
                _ => (Const::Float(digits.parse().ok()?), Special::Double),
            })
        }
        Kind::IntegerLiteral => {
            let digits = lower.trim_end_matches(['u', 'l']);
            let suffix = &lower[digits.len()..];
            let value = if let Some(h) = digits.strip_prefix("0x") {
                i128::from_str_radix(h, 16).ok()?
            } else if let Some(b) = digits.strip_prefix("0b") {
                i128::from_str_radix(b, 2).ok()?
            } else {
                digits.parse().ok()?
            };
            let (unsigned, long) = (suffix.contains('u'), suffix.contains('l'));
            let candidates = [Special::Int32, Special::UInt32, Special::Int64, Special::UInt64];
            let ty = candidates.into_iter().find(|s| {
                (!unsigned || matches!(s, Special::UInt32 | Special::UInt64))
                    && (!long || matches!(s, Special::Int64 | Special::UInt64))
                    && s.range().is_some_and(|(lo, hi)| value >= lo && value <= hi)
            })?;
            Some((Const::Int(value), ty))
        }
        _ => None,
    }
}

/// Wraps an integer into the range of an integral type.
pub fn wrap(value: i128, ty: Special) -> i128 {
    match ty.range() {
        Some((lo, hi)) => {
            let size = hi - lo + 1;
            (value - lo).rem_euclid(size) + lo
        }
        None => value,
    }
}

/// Converts a constant to a primitive type.
pub fn convert(value: &Const, to: Special) -> Option<Const> {
    Some(match (value, to) {
        (Const::Int(v), s) if s.is_integral() => Const::Int(wrap(*v, s)),
        (Const::Int(v), Special::Single) => Const::Float(f64::from(*v as f32)),
        (Const::Int(v), Special::Double) => Const::Float(*v as f64),
        (Const::Int(v), Special::Decimal) => Const::Decimal(v.to_string()),
        (Const::Float(v), Special::Single) => Const::Float(f64::from(*v as f32)),
        (Const::Float(v), Special::Double) => Const::Float(*v),
        (Const::Float(v), s) if s.is_integral() => Const::Int(wrap(*v as i128, s)),
        (Const::Decimal(_), Special::Decimal) | (Const::Str(_), Special::String) | (Const::Bool(_), Special::Boolean) => value.clone(),
        (Const::Null, _) => Const::Null,
        _ => return None,
    })
}

/// Folds a shift, which only looks at the lowest bits of the count.
pub fn shift(op: &str, value: &Const, count: &Const, ty: Special) -> Option<Const> {
    let (Const::Int(value), Const::Int(count)) = (value, count) else { return None };
    let (bits, unsigned) = match ty {
        Special::Int64 => (64, Special::UInt64),
        Special::UInt64 => (64, ty),
        Special::UInt32 => (32, ty),
        _ => (32, Special::UInt32),
    };
    let count = u32::try_from(count & (bits - 1)).ok()?;
    Some(Const::Int(match op {
        "<<" => value << count,
        ">>" => value >> count,
        _ => wrap(*value, unsigned) >> count,
    }))
}

/// Folds a binary operator. Integers are not wrapped; callers narrow to the result type.
pub fn fold(op: &str, left: &Const, right: &Const) -> Option<Const> {
    use Const::{Bool, Decimal, Float, Int, Null, Str};
    if let (Decimal(a), Decimal(b)) = (left, right) {
        let (x, y): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
        return Some(match op {
            "==" => Bool(x == y),
            "!=" => Bool(x != y),
            "<" => Bool(x < y),
            ">" => Bool(x > y),
            "<=" => Bool(x <= y),
            ">=" => Bool(x >= y),
            _ => return None,
        });
    }
    let float = |c: &Const| match c {
        Int(v) => Some(*v as f64),
        Float(v) => Some(*v),
        _ => None,
    };
    Some(match (left, right) {
        (Int(a), Int(b)) => match op {
            "+" => Int(a.checked_add(*b)?),
            "-" => Int(a.checked_sub(*b)?),
            "*" => Int(a.checked_mul(*b)?),
            "/" => Int(a.checked_div(*b)?),
            "%" => Int(a.checked_rem(*b)?),
            "&" => Int(a & b),
            "|" => Int(a | b),
            "^" => Int(a ^ b),
            "<<" => Int(a.checked_shl(u32::try_from(b & 63).ok()?)?),
            ">>" => Int(a >> u32::try_from(b & 63).ok()?),
            "==" => Bool(a == b),
            "!=" => Bool(a != b),
            "<" => Bool(a < b),
            ">" => Bool(a > b),
            "<=" => Bool(a <= b),
            ">=" => Bool(a >= b),
            _ => return None,
        },
        (Bool(a), Bool(b)) => Bool(match op {
            "&&" | "&" => a & b,
            "||" | "|" => a | b,
            "^" | "!=" => a != b,
            "==" => a == b,
            _ => return None,
        }),
        (Str(a), Str(b)) => match op {
            "+" => Str(format!("{a}{b}")),
            "==" => Bool(a == b),
            "!=" => Bool(a != b),
            _ => return None,
        },
        (Str(a), Null) | (Null, Str(a)) if op == "+" => Str(a.clone()),
        (Null, Null) => match op {
            "==" => Bool(true),
            "!=" => Bool(false),
            _ => return None,
        },
        (Null, _) | (_, Null) => match op {
            "==" => Bool(false),
            "!=" => Bool(true),
            _ => return None,
        },
        _ => {
            let (a, b) = (float(left)?, float(right)?);
            match op {
                "+" => Float(a + b),
                "-" => Float(a - b),
                "*" => Float(a * b),
                "/" => Float(a / b),
                "%" => Float(a % b),
                "==" => Bool(a == b),
                "!=" => Bool(a != b),
                "<" => Bool(a < b),
                ">" => Bool(a > b),
                "<=" => Bool(a <= b),
                ">=" => Bool(a >= b),
                _ => return None,
            }
        }
    })
}

/// Evaluates a constant expression syntactically, resolving names through `env`.
/// Used for declarations; the binder folds expressions inside bodies itself.
pub fn evaluate(env: &Env, node: Node) -> Option<Const> {
    let node = node.unparen();
    match node.kind() {
        Kind::NullLiteral => Some(Const::Null),
        Kind::BooleanLiteral => Some(Const::Bool(node.text() == "true")),
        k if k.is_string_literal() => string_value(node).map(Const::Str),
        k if k.is_literal() => number_value(node).map(|v| v.0),
        Kind::PrefixUnaryExpression => {
            let v = evaluate(env, node.expr()?)?;
            Some(match (node.op(), v) {
                ("-", Const::Int(v)) => Const::Int(-v),
                ("-", Const::Float(v)) => Const::Float(-v),
                ("-", Const::Decimal(d)) => Const::Decimal(d.strip_prefix('-').map_or_else(|| format!("-{d}"), str::to_string)),
                ("+", v) => v,
                ("~", Const::Int(v)) => Const::Int(!v),
                ("!", Const::Bool(b)) => Const::Bool(!b),
                _ => return None,
            })
        }
        Kind::BinaryExpression => fold(node.op(), &evaluate(env, node.left()?)?, &evaluate(env, node.right()?)?),
        Kind::ConditionalExpression => {
            let c = evaluate(env, node.condition()?)?.as_bool()?;
            evaluate(env, node.child(if c { Field::Consequence } else { Field::Alternative })?)
        }
        Kind::CastExpression => {
            let v = evaluate(env, node.expr()?)?;
            let ty = env.ty(node.ty()?);
            let special = if ty.is_enum() { ty.def()?.enum_underlying() } else { ty.special() };
            convert(&v, special)
        }
        Kind::CheckedExpression => evaluate(env, node.expr()?),
        Kind::DefaultExpression => {
            let ty = env.ty(node.ty()?);
            Some(if ty.is_integral() || ty.is_enum() {
                Const::Int(0)
            } else if ty.is_bool() {
                Const::Bool(false)
            } else if ty.is_reference_type() || ty.nullable_underlying().is_some() {
                Const::Null
            } else {
                return None;
            })
        }
        Kind::InvocationExpression if node.expr()?.text() == "nameof" => {
            let arg = node.args().next()?.expr()?;
            let last = if arg.is_any(&[Kind::MemberAccessExpression, Kind::AliasQualifiedName]) { arg.name()? } else { arg };
            let last = if last.is(Kind::GenericName) { last.name()? } else { last };
            Some(Const::Str(identifier(last).to_string()))
        }
        Kind::Identifier => {
            let mut current = env.enclosing;
            while let Some(t) = current {
                if let Some(m) = find_constant(t, identifier(node)) {
                    return m.constant().cloned();
                }
                current = t.container;
            }
            None
        }
        Kind::MemberAccessExpression => {
            let name = identifier(node.name()?);
            let receiver = node.expr()?;
            let ty = if receiver.is(Kind::PredefinedType) {
                env.ty(receiver).def()?
            } else {
                match env.name(receiver)? {
                    Named::Type(t) => t,
                    Named::Alias(t) => t.def()?,
                    _ => return None,
                }
            };
            find_constant(ty, name)?.constant().cloned()
        }
        _ => None,
    }
}

fn find_constant(ty: TypeRef, name: &str) -> Option<MemberRef> {
    let mut current = Some(ty);
    let mut depth = 0;
    while let Some(t) = current.filter(|_| depth < 32) {
        if let Some(m) = t.members().named(name).iter().find(|m| m.is_const()) {
            return Some(m);
        }
        current = t.base().and_then(Ty::def);
        depth += 1;
    }
    None
}

pub fn attribute_value(env: &Env, node: Node) -> AttrValue {
    match node.kind() {
        Kind::TypeofExpression => AttrValue::Type(node.ty().map_or_else(Ty::error, |t| env.ty(t))),
        Kind::ArrayCreationExpression | Kind::ImplicitArrayCreationExpression => {
            AttrValue::Array(node.child(Field::Initializer).into_iter().flat_map(Node::named).map(|e| attribute_value(env, e)).collect())
        }
        Kind::CollectionExpression => AttrValue::Array(node.named().map(|e| attribute_value(env, e)).collect()),
        _ => evaluate(env, node).map_or_else(|| AttrValue::Type(Ty::error()), AttrValue::Const),
    }
}

thread_local! {
    /// Members being evaluated, to cut reference cycles.
    static ACTIVE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    /// Project whose constants this thread is evaluating.
    static CURRENT: RefCell<Option<&'static Project>> = const { RefCell::new(None) };
}

/// Evaluates all constants of a project; members are visited on demand through [`source_constant`].
pub(super) fn evaluate_all(project: &'static Project, types: &[TypeRef]) {
    CURRENT.with_borrow_mut(|p| *p = Some(project));
    for t in types {
        for m in &t.members().all {
            if m.is_const() {
                source_constant(project, m);
            }
        }
    }
    CURRENT.with_borrow_mut(|p| *p = None);
}

/// Called when a source constant is read before `evaluate_all` reached it.
pub(super) fn on_demand(member: MemberRef) {
    if let Some(project) = CURRENT.with_borrow(|p| *p) {
        source_constant(project, member);
    }
}

fn source_constant(project: &'static Project, member: MemberRef) {
    if member.constant.get().is_some() {
        return;
    }
    let key = std::ptr::from_ref(member).addr();
    if ACTIVE.with_borrow(|a| a.contains(&key)) {
        return;
    }
    ACTIVE.with_borrow_mut(|a| a.push(key));
    let value = member.decl.and_then(|decl| {
        let env = project.env(decl, Some(member.container));
        if let Some(v) = decl.child(Field::Value) {
            let value = evaluate(&env, v)?;
            let special = if member.ty.is_enum() { member.ty.def()?.enum_underlying() } else { member.ty.special() };
            return convert(&value, special).or(Some(value));
        }
        if member.kind != MemberKind::EnumMember {
            return None;
        }
        // Count back to the closest member with a value.
        let all = &member.container.members().all;
        let at = all.iter().position(|m| *m == member)?;
        let mut distance = 0;
        for previous in all[..at].iter().rev() {
            if previous.kind != MemberKind::EnumMember {
                break;
            }
            distance += 1;
            if let Some(v) = previous.constant.get() {
                return Some(Const::Int(v.as_ref()?.as_int()? + distance));
            }
            if previous.decl?.child(Field::Value).is_some() {
                return Some(Const::Int(previous.constant()?.as_int()? + distance));
            }
        }
        Some(Const::Int(distance))
    });
    ACTIVE.with_borrow_mut(|a| a.pop());
    let _ = member.constant.set(value);
}
