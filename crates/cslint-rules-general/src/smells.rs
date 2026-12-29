//! ReSharper inspections of branches, loops, scopes and small rewrites.
use cslint_lint::semantic::bind::{LocalKind, LocalRef, Sym};
use cslint_lint::semantic::symbol::{Access, Const, Flags, MemberKind, MemberRef, Special};
use cslint_lint::semantic::ty::{Ann, Ty};
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::usage::{Access as Use, access_expression, access_of, collection_update};
use cslint_lint::{Check, Ctx, Edit, Safety, delete, insert, replace};
use cslint_rules_base::statements::whole_lines;
use cslint_rules_style::structure::{never_completes, strength};
use rustc_hash::FxHashMap;

const FUNCTIONS: &[Kind] = &[Kind::MethodDeclaration, Kind::LocalFunctionStatement, Kind::LambdaExpression, Kind::AnonymousMethodExpression];

pub const CHECKS: &[Check] = &[
    Check { ids: &["UseVerbatimString"], kinds: &[Kind::StringLiteral, Kind::InterpolatedStringExpression], run: verbatim_string },
    Check { ids: &["UseNameOfInsteadOfToString"], kinds: &[Kind::InvocationExpression], run: name_of_member },
    Check { ids: &["SpecifyACultureInStringConversionExplicitly"], kinds: &[Kind::InvocationExpression], run: cultural_conversion },
    Check { ids: &["ReplaceSubstringWithRangeIndexer"], kinds: &[Kind::InvocationExpression], run: substring },
    Check { ids: &["TryCastAlwaysSucceeds"], kinds: &[Kind::IfStatement], run: certain_cast },
    Check { ids: &["ConvertIfToOrExpression"], kinds: &[Kind::IfStatement], run: if_to_or },
    Check { ids: &["DuplicatedChainedIfBodies"], kinds: &[Kind::IfStatement], run: duplicated_if_bodies },
    Check { ids: &["DuplicatedSwitchSectionBodies"], kinds: &[Kind::SwitchStatement], run: duplicated_sections },
    Check { ids: &["ExtractCommonBranchingCode"], kinds: &[Kind::IfStatement, Kind::SwitchStatement], run: common_code },
    Check { ids: &["HeuristicUnreachableCode"], kinds: &[Kind::IfStatement, Kind::WhileStatement], run: dead_branch },
    Check { ids: &["LoopVariableIsNeverChangedInsideLoop"], kinds: &[Kind::WhileStatement, Kind::DoStatement, Kind::ForStatement], run: frozen_condition },
    Check { ids: &["UseDeconstruction"], kinds: &[Kind::VariableDeclarator], run: deconstruction },
    Check { ids: &["SeparateLocalFunctionsWithJumpStatement"], kinds: &[Kind::LocalFunctionStatement], run: separate_local_functions },
    Check { ids: &["VariableHidesOuterVariable"], kinds: &[Kind::CompilationUnit], run: hidden_variables },
    Check { ids: &["ConvertToUsingDeclaration"], kinds: &[Kind::UsingStatement], run: using_declaration },
    Check {
        ids: &["AsyncMethodWithoutAwait", "AsyncVoidMethodWithoutAwait", "AsyncVoidMethod", "AsyncVoidLambda", "AsyncVoidEventHandlerMethod"],
        kinds: FUNCTIONS,
        run: async_functions,
    },
    Check {
        ids: &["ParameterHidesPrimaryConstructorParameter", "LocalVariableHidesPrimaryConstructorParameter"],
        kinds: &[Kind::ClassDeclaration, Kind::StructDeclaration],
        run: hidden_primary_parameters,
    },
    Check {
        ids: &["EventNeverSubscribedTo.Global", "EventNeverSubscribedTo.Local"],
        kinds: &[Kind::VariableDeclarator, Kind::EventDeclaration],
        run: silent_event,
    },
    Check { ids: &["RedundantOverriddenMember"], kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration], run: forwarding_override },
    Check { ids: &["UseNullableAnnotationInsteadOfAttribute"], kinds: &[Kind::Attribute], run: nullable_attribute },
    Check { ids: &["PublicConstructorInAbstractClass"], kinds: &[Kind::ConstructorDeclaration], run: abstract_constructor },
    Check { ids: &["RedundantNullableFlowAttribute"], kinds: &[Kind::Parameter, Kind::MethodDeclaration], run: flow_attribute },
    Check {
        ids: &["CollectionNeverUpdated.Global", "CollectionNeverUpdated.Local", "CollectionNeverQueried.Global", "CollectionNeverQueried.Local"],
        kinds: &[Kind::VariableDeclarator, Kind::PropertyDeclaration],
        run: never_updated,
    },
    Check {
        ids: &["ContextValueIsProvided"],
        kinds: &[Kind::MemberAccessExpression, Kind::InvocationExpression, Kind::ObjectCreationExpression, Kind::ImplicitObjectCreationExpression],
        run: context_value,
    },
    Check {
        ids: &["InheritdocConsiderUsage"],
        kinds: &[Kind::MethodDeclaration, Kind::PropertyDeclaration, Kind::IndexerDeclaration, Kind::EventDeclaration],
        run: inheritdoc_usage,
    },
    Check {
        ids: &["InternalOrPrivateMemberNotDocumented"],
        kinds: &[
            Kind::ClassDeclaration,
            Kind::StructDeclaration,
            Kind::RecordDeclaration,
            Kind::InterfaceDeclaration,
            Kind::EnumDeclaration,
            Kind::DelegateDeclaration,
            Kind::MethodDeclaration,
            Kind::ConstructorDeclaration,
            Kind::PropertyDeclaration,
            Kind::IndexerDeclaration,
            Kind::EventDeclaration,
            Kind::VariableDeclarator,
            Kind::OperatorDeclaration,
            Kind::ConversionOperatorDeclaration,
        ],
        run: private_member_doc,
    },
];

/// Uses of a local, without its declaration.
fn uses<'a>(ctx: &'a Ctx, local: LocalRef) -> impl Iterator<Item = Node> + 'a {
    ctx.model.nodes().filter(move |(n, i)| i.sym == Sym::Local(local) && n.is(Kind::Identifier) && local.decl.name() != Some(*n)).map(|(n, _)| n)
}

fn function_of(node: Node) -> Option<Node> {
    node.ancestors().find(|a| a.kind().is_function_boundary() || a.kind().is_member_declaration())
}

/// The statements of a branch, with or without braces.
fn statements(body: Node) -> Vec<Node> {
    if body.is(Kind::Block) { body.named().collect() } else { vec![body] }
}

fn verbatim_string(ctx: &mut Ctx, node: Node) {
    let text = node.text();
    let Some(prefix) = ["\"", "$\""].into_iter().find(|p| text.starts_with(p)).filter(|p| !text[p.len() - 1..].starts_with("\"\"\"")) else { return };
    let contents: Vec<Node> = if node.is(Kind::StringLiteral) { vec![node] } else { node.find_all(Kind::StringContent).collect() };
    // Backslashes must be the only thing escaped, and there must be enough of them to win a character.
    let mut escapes = 0;
    for c in &contents {
        let mut chars = c.text().chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if chars.next() != Some('\\') {
                    return;
                }
                escapes += 1;
            }
        }
    }
    if escapes < 2 || text.ends_with("u8") {
        return;
    }
    let edits = if node.is(Kind::StringLiteral) {
        vec![replace(node, format!("@{}", text.replace("\\\\", "\\")))]
    } else {
        let open = Edit { range: node.start()..node.start() + prefix.len() as u32, text: "$@\"".into() };
        std::iter::once(open).chain(contents.iter().filter(|c| c.text().contains('\\')).map(|c| replace(*c, c.text().replace("\\\\", "\\")))).collect()
    };
    ctx.report_fix("UseVerbatimString", node, "A verbatim string needs no escapes here", Safety::Safe, edits);
}

fn name_of_member(ctx: &mut Ctx, node: Node) {
    let Some(callee) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression) && c.name().is_some_and(|n| n.text() == "ToString")) else { return };
    let Some(receiver) = callee.expr().filter(|r| r.is(Kind::MemberAccessExpression) && node.args().next().is_none()) else { return };
    let Some(member) = ctx.model.member(receiver).filter(|m| m.kind == MemberKind::EnumMember) else { return };
    // `ToString` may pick the other name when two members share a value.
    let shared = member.container.members().all.iter().any(|m| *m != member && m.kind == MemberKind::EnumMember && m.constant() == member.constant());
    let edits = if shared || member.constant().is_none() { vec![] } else { vec![replace(node, format!("nameof({})", receiver.text()))] };
    ctx.report_fix("UseNameOfInsteadOfToString", receiver.end()..node.end(), "`nameof` gives the name without a call", Safety::Safe, edits);
}

/// The explicit current culture, which is what the call uses now.
fn conversion_culture(ctx: &Ctx, node: Node, direct: bool, converted: bool) -> Vec<cslint_lint::Edit> {
    if !ctx.project.has_type("System.Globalization.CultureInfo") {
        return vec![];
    }
    let Some(list) = node.find(Kind::ArgumentList) else { return vec![] };
    let (open, close) = (list.first_leaf(), list.last_leaf());
    if open.text() != "(" || close.text() != ")" {
        return vec![];
    }
    let culture = "System.Globalization.CultureInfo.CurrentCulture";
    let args: Vec<Node> = list.named().filter_map(Node::expr).collect();
    let text = if direct && args.is_empty() {
        culture.to_string()
    } else if converted && args.len() == 1 {
        format!("{}, {culture}", args[0].text())
    } else {
        return vec![];
    };
    vec![cslint_lint::Edit { range: open.end()..close.start(), text }]
}

fn cultural_conversion(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.call(node) else { return };
    let cultural = |t: Ty| t.is(Special::Single) || t.is(Special::Double) || t.is(Special::Decimal) || t.is_named("System", "DateTime", 0);
    let direct = m.name == "ToString"
        && m.params.is_empty()
        && node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(Node::expr).is_some_and(|r| cultural(ctx.model.ty(r)));
    let converted = m.is("System", "Convert", "ToString") && m.params.len() == 1 && cultural(m.params[0].ty);
    if direct || converted {
        let edits = conversion_culture(ctx, node, direct, converted);
        let message = "The result depends on the user's culture; pass one explicitly";
        ctx.report_fix("SpecifyACultureInStringConversionExplicitly", node, message, Safety::Safe, edits);
    }
}

fn substring(ctx: &mut Ctx, node: Node) {
    let args: Vec<Node> = node.args().filter_map(Node::expr).collect();
    let Some((source, name)) = node.expr().filter(|c| c.is(Kind::MemberAccessExpression)).and_then(|c| Some((c.expr()?, c.name()?))) else { return };
    let known = ctx.model.call(node).is_some_and(|m| m.is("System", "String", "Substring"));
    if !known || ctx.in_expression_tree(node) || !ctx.project.info.lang_version.at_least(8) || !ctx.project.has_type("System.Range") {
        return;
    }
    let operand = |n: Node| {
        if n.is_any(&[Kind::IntegerLiteral, Kind::Identifier, Kind::MemberAccessExpression]) { n.text().to_string() } else { format!("({})", n.text()) }
    };
    // `s.Length - 2` is `^2`.
    let index = |n: Node| {
        let n = n.unparen();
        let length =
            |l: Node| l.is(Kind::MemberAccessExpression) && l.name().is_some_and(|x| x.text() == "Length") && l.expr().is_some_and(|e| e.same_code(source));
        let from_end = source.is(Kind::Identifier) && n.is(Kind::BinaryExpression) && n.op() == "-" && n.left().is_some_and(length);
        match n.right().filter(|_| from_end) {
            Some(r) => format!("^{}", operand(r)),
            None => operand(n),
        }
    };
    let range = match args[..] {
        [start] => format!("{}..", index(start)),
        [start, length] if start.text() == "0" => format!("..{}", index(length)),
        _ => return,
    };
    // An index is no statement.
    let discarded = cslint_rules_base::netquality::is_discarded(ctx, node);
    let edits = if discarded { vec![] } else { vec![Edit { range: source.end()..node.end(), text: format!("[{range}]") }] };
    ctx.report_fix("ReplaceSubstringWithRangeIndexer", name.start()..node.end(), "A range says the same", Safety::Safe, edits);
}

/// ReSharper only does this where the nullable analysis is off.
fn certain_cast(ctx: &mut Ctx, node: Node) {
    if ctx.model.nullable_at(node).warnings {
        return;
    }
    let Some(body) = node.child(Field::Consequence) else { return };
    let mut tests: Vec<Node> = node.condition().into_iter().collect();
    while let Some(test) = tests.pop().map(Node::unparen) {
        if test.is(Kind::BinaryExpression) && test.op() == "&&" {
            tests.extend(test.left().into_iter().chain(test.right()));
        }
        let (Some(subject), Some(ty)) = (test.expr(), test.ty().or_else(|| test.right())) else { continue };
        let Some(tested) = ctx.model.local(subject).filter(|_| test.is(Kind::IsExpression)) else { continue };
        // After a write the test says nothing about the new value.
        if uses(ctx, tested).any(|n| node.contains(n) && access_of(n) != Use::Read) {
            continue;
        }
        for cast in body.walk().filter(|n| n.is(Kind::AsExpression)) {
            let same = cast.expr().or_else(|| cast.left()).is_some_and(|e| ctx.model.local(e) == Some(tested));
            let Some(target) = cast.ty().or_else(|| cast.right()).filter(|t| same && t.same_code(ty)) else { continue };
            let text = format!("({}){}", target.text(), subject.text());
            // The operand of `x as T` never needs parentheses; the cast binds tighter than `as` did.
            let at = cast.children().find(|c| c.is(Kind::KwAs)).unwrap_or(cast);
            ctx.report_fix("TryCastAlwaysSucceeds", at, "The test above already proves this cast", Safety::Safe, vec![replace(cast, text)]);
        }
    }
}

/// `x = a; if (b) x = true;`
fn if_to_or(ctx: &mut Ctx, node: Node) {
    let (Some(condition), Some(body), None) = (node.condition(), node.child(Field::Consequence), node.child(Field::Alternative)) else { return };
    let [only] = statements(body)[..] else { return };
    let assignment = |s: Node| s.expr().filter(|e| s.is(Kind::ExpressionStatement) && e.is(Kind::AssignmentExpression) && e.op() == "=");
    let Some((target, value)) = assignment(only).and_then(|a| Some((a.left()?, a.right()?))) else { return };
    if value.text() != "true" || !ctx.model.ty(target).is_bool() {
        return;
    }
    let Some(previous) = node.prev_named() else { return };
    let first = if previous.is(Kind::LocalDeclarationStatement) {
        let mut all = previous.find(Kind::VariableDeclaration).into_iter().flat_map(|d| d.find_all(Kind::VariableDeclarator));
        let (Some(d), None) = (all.next(), all.next()) else { return };
        d.child(Field::Value).filter(|_| ctx.model.declared(d).is_some_and(|l| ctx.model.local(target) == Some(l)))
    } else {
        assignment(previous).filter(|a| a.left().is_some_and(|l| l.same_code(target))).and_then(Node::right)
    };
    let Some(first) = first.filter(|_| !condition.walk().any(|n| n.same_code(target))) else { return };
    let operand = |n: Node| if strength(n) < 4 { format!("({})", n.text()) } else { n.text().to_string() };
    // The second operand no longer runs when the first is true.
    let edits = vec![Edit { range: first.start()..node.end(), text: format!("{} || {};", operand(first), operand(condition)) }];
    ctx.report_fix("ConvertIfToOrExpression", node.first_leaf(), "`||` says the same", Safety::Suggestion, edits);
}

/// Tokens and comments of some statements.
fn code(ctx: &Ctx, nodes: &[Node]) -> Vec<&'static str> {
    let mut parts: Vec<&'static str> = nodes.iter().flat_map(|n| n.leaves()).map(Node::text).collect();
    if let (Some(a), Some(b)) = (nodes.first(), nodes.last()) {
        parts.extend(ctx.file.comments_in(a.start()..b.end()).map(|c| ctx.file.slice(c.start..c.end)));
    }
    parts
}

fn duplicated_if_bodies(ctx: &mut Ctx, node: Node) {
    let next = |n: Node| n.child(Field::Alternative).and_then(|e| e.children().find(|c| c.is(Kind::IfStatement)));
    // A branch that leaves makes the `else` redundant, which is reported instead.
    let body = |n: Node| n.child(Field::Consequence).filter(|b| !never_completes(*b) && !statements(*b).is_empty()).map(|b| code(ctx, &[b]));
    let Some(own) = body(node).filter(|b| next(node).and_then(body).as_ref() == Some(b)) else { return };
    let previous = node.parent().filter(|p| p.is(Kind::ElseClause)).and_then(Node::parent);
    if previous.and_then(body) != Some(own) {
        let parts = |n: Node| Some((n.condition()?, n.child(Field::Consequence)?));
        let edits = parts(node).zip(next(node).and_then(parts)).map_or(vec![], |((a, x), (b, y))| cslint_rules_base::edits::either(a, x, b, y));
        ctx.report_fix("DuplicatedChainedIfBodies", node.first_leaf(), "The next branch does the same; join the conditions", Safety::Safe, edits);
    }
}

fn duplicated_sections(ctx: &mut Ctx, node: Node) {
    let sections: Vec<Node> = node.find_all(Kind::SwitchSection).collect();
    let bodies: Vec<Vec<&str>> = sections
        .iter()
        .map(|s| {
            let body: Vec<Node> = s.named().filter(|n| !n.is_any(&[Kind::CaseLabel, Kind::DefaultLabel])).collect();
            let mut parts = code(ctx, &body);
            let labels_end = body.first().map_or(s.end(), |b| b.start());
            parts.extend(ctx.file.comments_in(s.start()..labels_end).map(|c| ctx.file.slice(c.start..c.end)));
            parts
        })
        .collect();
    for i in 0..bodies.len().saturating_sub(1) {
        if !bodies[i].is_empty() && bodies[i] == bodies[i + 1] && (i == 0 || bodies[i - 1] != bodies[i]) {
            let labels: Vec<Node> = sections[i..i + 2].iter().flat_map(|s| s.named()).filter(|n| n.is_any(&[Kind::CaseLabel, Kind::DefaultLabel])).collect();
            // Joined labels cannot declare variables.
            let plain = labels.iter().all(|l| l.walk().all(|n| ctx.model.declared(n).is_none()));
            let last = labels.iter().rfind(|l| sections[i].contains(**l));
            let edits = last.filter(|_| plain).map(|l| delete(l.end()..sections[i].end())).into_iter().collect();
            ctx.report_fix("DuplicatedSwitchSectionBodies", sections[i].first_leaf(), "The next section does the same; join the labels", Safety::Safe, edits);
        }
    }
}

/// Every branch starts or ends with the same statement.
fn common_code(ctx: &mut Ctx, node: Node) {
    let mut conditions: Vec<Node> = Vec::new();
    let mut branches: Vec<Vec<Node>> = Vec::new();
    if node.is(Kind::IfStatement) {
        // The chain is looked at from its first `if`.
        if node.parent_kind() == Kind::ElseClause {
            return;
        }
        let mut at = node;
        loop {
            conditions.extend(at.condition());
            branches.extend(at.child(Field::Consequence).map(statements));
            match at.child(Field::Alternative).and_then(Node::body) {
                Some(next) if next.is(Kind::IfStatement) => at = next,
                Some(last) => {
                    branches.push(statements(last));
                    break;
                }
                // Without an `else` one path does nothing.
                None => return,
            }
        }
    } else {
        if !node.find_all(Kind::SwitchSection).any(|s| s.has(Kind::DefaultLabel)) {
            return;
        }
        conditions.extend(node.expr());
        for section in node.find_all(Kind::SwitchSection) {
            let mut body: Vec<Node> = section.named().filter(|n| n.kind().is_statement()).collect();
            if let [block] = body[..] {
                if block.is(Kind::Block) {
                    body = statements(block);
                }
            }
            body.pop_if(|l| l.is(Kind::BreakStatement));
            branches.push(body);
        }
    }
    let Some((head, rest)) = branches.split_first().filter(|(_, r)| !r.is_empty()) else { return };
    let (Some(first), Some(last)) = (head.first(), head.last()) else { return };
    // Moved up, the statement must not change what the conditions see.
    let disturbs =
        first.walk().filter_map(|n| n.left().filter(|_| n.is(Kind::AssignmentExpression))).any(|l| conditions.iter().any(|c| c.walk().any(|n| n.same_code(l))));
    let starts = !first.is(Kind::LocalDeclarationStatement) && !disturbs && rest.iter().all(|b| b.first().is_some_and(|s| s.same_code(*first)));
    // Moved down, it must not need a variable of the branch.
    let bound = branches.iter().any(|b| {
        b.last().is_some_and(|s| {
            s.walk().filter(|n| n.is(Kind::Identifier)).filter_map(|n| ctx.model.local(n)).any(|l| b.iter().any(|x| x.contains(l.decl)) && !s.contains(l.decl))
        })
    });
    let ends = !last.is(Kind::LocalDeclarationStatement) && !bound && rest.iter().all(|b| b.last().is_some_and(|s| s.same_code(*last)));
    if starts {
        ctx.report("ExtractCommonBranchingCode", *first, "All branches do this");
    }
    if ends && !(starts && first == last) {
        let lasts: Vec<Node> = branches.iter().filter_map(|b| b.last().copied()).collect();
        let own = |s: &Node| s.parent().is_some_and(|p| p.is(Kind::Block) && p.named().count() > 1) && whole_lines(*s) != s.range();
        let declares = last.walk().any(|n| ctx.model.declared(n).is_some());
        let movable = node.is(Kind::IfStatement) && node.parent_kind() == Kind::Block && last.is_single_line() && !declares && lasts.iter().all(own);
        let edits = if movable {
            let line = format!("{}{}{}", ctx.file.newline(), ctx.file.indent_at(node.start()), last.text());
            lasts.iter().map(|s| delete(whole_lines(*s))).chain([cslint_lint::insert(node.end(), line)]).collect()
        } else {
            vec![]
        };
        ctx.report_fix("ExtractCommonBranchingCode", *last, "All branches do this", Safety::Safe, edits);
    }
}

/// The value a `bool` local certainly has at `at`: its initializer, unless something else may have
/// been assigned by then.
fn local_value(ctx: &Ctx, name: Node, at: Node) -> Option<bool> {
    let local = ctx.model.local(name).filter(|l| l.kind == LocalKind::Local && l.decl.is(Kind::VariableDeclarator))?;
    let Const::Bool(value) = ctx.model.constant(local.decl.child(Field::Value)?)? else { return None };
    let loops: Vec<Node> = at.ancestors().filter(|a| a.kind().is_loop() && !a.contains(local.decl)).collect();
    let stable = uses(ctx, local).filter(|n| access_of(*n) != Use::Read).all(|n| {
        let assigned = n.parent().filter(|p| p.is(Kind::AssignmentExpression) && p.op() == "=").and_then(Node::right).and_then(|r| ctx.model.constant(r));
        let same = matches!(assigned, Some(Const::Bool(b)) if b == value);
        let later = n.start() > at.end() && !loops.iter().any(|l| l.contains(n)) && function_of(n) == function_of(local.decl);
        same || later
    });
    (stable && function_of(at) == function_of(local.decl)).then_some(*value)
}

fn known(ctx: &Ctx, node: Node, at: Node) -> Option<bool> {
    let node = node.unparen();
    if let Some(Const::Bool(b)) = ctx.model.constant(node) {
        return Some(*b);
    }
    // With nullable analysis on, ReSharper only trusts constants.
    if ctx.model.nullable_at(at).warnings {
        return None;
    }
    match node.kind() {
        Kind::Identifier => local_value(ctx, node, at),
        Kind::PrefixUnaryExpression if node.op() == "!" => known(ctx, node.expr()?, at).map(|b| !b),
        Kind::BinaryExpression if matches!(node.op(), "&&" | "||") => {
            let (l, r) = (known(ctx, node.left()?, at), known(ctx, node.right()?, at));
            let decides = node.op() == "||";
            if l == Some(decides) || r == Some(decides) { Some(decides) } else { l.and(r) }
        }
        _ => None,
    }
}

fn dead_branch(ctx: &mut Ctx, node: Node) {
    let Some(condition) = node.condition() else { return };
    let Some(value) = known(ctx, condition, node) else { return };
    let body = if node.is(Kind::WhileStatement) {
        node.body().filter(|_| !value)
    } else if value {
        node.child(Field::Alternative).and_then(Node::body)
    } else {
        node.child(Field::Consequence)
    };
    let Some(body) = body else { return };
    let edits = if node.is(Kind::WhileStatement) { vec![delete(whole_lines(node))] } else { cslint_rules_base::edits::settled(ctx, condition, value) };
    ctx.report_fix("HeuristicUnreachableCode", body, "The condition is never met", Safety::Safe, edits);
    if let Some(first) = body.first_named().filter(|_| body.is(Kind::Block)) {
        ctx.report("HeuristicUnreachableCode", first, "The condition is never met");
    }
}

/// A condition over locals that nothing in the loop writes.
fn frozen_condition(ctx: &mut Ctx, node: Node) {
    let (Some(condition), Some(body)) = (node.condition(), node.body()) else { return };
    if never_completes(body) || ctx.model.constant(condition).is_some() {
        return;
    }
    let mut locals: Vec<LocalRef> = Vec::new();
    for n in condition.walk() {
        match n.kind() {
            Kind::Identifier => match ctx.model.local(n) {
                Some(l) if l.kind != LocalKind::Const => locals.push(l),
                _ => return,
            },
            Kind::InvocationExpression
            | Kind::MemberAccessExpression
            | Kind::ConditionalAccessExpression
            | Kind::ElementAccessExpression
            | Kind::AssignmentExpression
            | Kind::AwaitExpression
            | Kind::ObjectCreationExpression
            | Kind::PostfixUnaryExpression => return,
            Kind::PrefixUnaryExpression if matches!(n.op(), "++" | "--" | "*") => return,
            _ => {}
        }
    }
    let function = function_of(node);
    let changes = |l: &LocalRef| {
        uses(ctx, l).any(|n| {
            let inside = node.contains(n) && n.start() > condition.start() || node.is(Kind::DoStatement) && node.contains(n);
            access_of(n) != Use::Read && (inside || function_of(n) != function)
        })
    };
    if !locals.is_empty() && !locals.iter().any(changes) {
        ctx.report("LoopVariableIsNeverChangedInsideLoop", condition, "Nothing in the loop changes this condition");
    }
}

/// The parts of a value are copied into locals one by one.
fn deconstruction(ctx: &mut Ctx, node: Node) {
    let (Some(name), Some(value), Some(local)) = (node.name(), node.child(Field::Value), ctx.model.declared(node)) else { return };
    let ty = ctx.model.ty(value);
    let deconstructible = ty.tuple_elements().is_some() || ty.def().is_some_and(|d| !d.members().named("Deconstruct").is_empty());
    if value.is(Kind::TupleExpression) || !deconstructible {
        return;
    }
    let mut parts: Vec<&str> = Vec::new();
    let mut accesses: FxHashMap<&str, Vec<Node>> = FxHashMap::default();
    let mut copied = false;
    for n in uses(ctx, local) {
        let Some(access) = n.parent().filter(|p| p.is(Kind::MemberAccessExpression) && p.expr() == Some(n)) else { return };
        let Some(part) = access.name().map(Node::text) else { return };
        if access.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(access)) {
            return;
        }
        if !parts.contains(&part) {
            parts.push(part);
        }
        accesses.entry(part).or_default().push(access);
        copied |= access.parent().is_some_and(|p| p.is(Kind::VariableDeclarator) && ctx.model.declared(p).is_some());
    }
    if copied && parts.len() > 1 {
        let edits = (|| {
            let def = ty.def()?;
            let deconstruct = def
                .members()
                .named("Deconstruct")
                .iter()
                .copied()
                .find(|m| m.kind == MemberKind::Method && parts.iter().all(|p| m.params.iter().any(|param| param.name == *p)))?;
            let declaration = node.parent().filter(|p| p.is(Kind::VariableDeclaration))?;
            let statement = declaration.parent().filter(|p| p.is(Kind::LocalDeclarationStatement) && std::ptr::eq(p.file(), ctx.file))?;
            if declaration.find_all(Kind::VariableDeclarator).count() != 1 {
                return None;
            }
            let mut names: FxHashMap<&str, String> = FxHashMap::default();
            for part in &parts {
                let list = &accesses[part];
                let copied_name = list.iter().find_map(|acc| {
                    let decl = acc.parent().filter(|p| p.is(Kind::VariableDeclarator) && ctx.model.declared(*p).is_some())?;
                    decl.name().map(|n| n.text().to_string())
                });
                let var = copied_name.unwrap_or_else(|| {
                    let mut camel = part.to_string();
                    if let Some(first) = camel.get(0..1) {
                        camel.replace_range(0..1, &first.to_lowercase());
                    }
                    cslint_rules_base::edits::fresh_name(list[0], &camel)
                });
                names.insert(part, var);
            }
            let designations: Vec<String> = deconstruct.params.iter().map(|param| names.get(param.name).cloned().unwrap_or_else(|| "_".to_string())).collect();
            let mut edits = Vec::new();
            for part in &parts {
                let var = &names[part];
                let mut removed: Vec<Node> = Vec::new();
                for acc in &accesses[part] {
                    if let Some(decl) = acc.parent().filter(|p| p.is(Kind::VariableDeclarator) && ctx.model.declared(*p).is_some()) {
                        if let Some(decl_stmt) = decl.parent().filter(|d| d.find_all(Kind::VariableDeclarator).count() == 1).and_then(Node::parent) {
                            if decl_stmt.is(Kind::LocalDeclarationStatement) && std::ptr::eq(decl_stmt.file(), ctx.file) && !removed.contains(&decl_stmt) {
                                edits.push(delete(whole_lines(decl_stmt)));
                                removed.push(decl_stmt);
                                continue;
                            }
                        }
                    }
                    edits.push(replace(*acc, var.clone()));
                }
            }
            edits.push(replace(statement, format!("var ({}) = {};", designations.join(", "), value.text())));
            Some(edits)
        })()
        .unwrap_or_default();
        ctx.report_fix("UseDeconstruction", name, "Deconstruct the value instead of copying its parts", Safety::Suggestion, edits);
    }
}

/// Local functions at the end of a function or loop body that control runs into.
fn separate_local_functions(ctx: &mut Ctx, node: Node) {
    let (Some(previous), Some(block)) = (node.prev_named(), node.parent().filter(|b| b.is(Kind::Block))) else { return };
    let is_function = |n: Node| n.is(Kind::LocalFunctionStatement);
    let trailing = std::iter::successors(node.next_named(), |n| n.next_named()).all(is_function);
    let owner = block
        .parent()
        .is_some_and(|p| p.kind().is_loop() || p.kind().is_function_boundary() || p.kind().is_member_declaration() || p.is(Kind::AccessorDeclaration));
    let endless = previous.is(Kind::WhileStatement)
        && previous.condition().is_some_and(|c| matches!(ctx.model.constant(c), Some(Const::Bool(true))))
        && !previous.walk_same_function().any(|n| n.is(Kind::BreakStatement));
    if !is_function(previous) && trailing && owner && !endless && !never_completes(previous) {
        let iterator = block.walk_same_function().any(|n| n.is(Kind::YieldStatement));
        let jump = if block.parent().is_some_and(|p| p.kind().is_loop()) {
            "continue;"
        } else if iterator {
            "yield break;"
        } else {
            "return;"
        };
        ctx.report_fix(
            "SeparateLocalFunctionsWithJumpStatement",
            node.first_leaf(),
            "Mark the end of the code above with a jump statement",
            Safety::Safe,
            vec![insert(node.start(), format!("{jump}{0}{0}{1}", ctx.file.newline(), ctx.file.indent_at(node.start())))],
        );
    }
}

/// Where a local can be named.
fn scope_of(local: LocalRef) -> Option<Node> {
    let decl = local.decl;
    match local.kind {
        LocalKind::Parameter | LocalKind::LambdaParameter => function_of(decl).filter(|f| !f.kind().is_type_declaration()),
        LocalKind::Foreach => decl.ancestor(Kind::ForeachStatement).or(Some(decl).filter(|d| d.is(Kind::ForeachStatement))).and_then(Node::body),
        LocalKind::Catch => decl.ancestor(Kind::CatchClause).or(Some(decl).filter(|d| d.is(Kind::CatchClause))),
        LocalKind::Range => decl.ancestor(Kind::QueryExpression),
        LocalKind::Value | LocalKind::BackingField => None,
        _ => decl.ancestors().find(|a| {
            a.is_any(&[Kind::Block, Kind::SwitchSection, Kind::ForStatement, Kind::UsingStatement, Kind::FixedStatement, Kind::CompilationUnit])
                || a.kind().is_function_boundary()
                || a.kind().is_member_declaration()
        }),
    }
}

fn hidden_variables(ctx: &mut Ctx, _: Node) {
    let mut by_name: FxHashMap<&str, Vec<LocalRef>> = FxHashMap::default();
    for l in ctx.model.locals().filter(|l| l.name != "_") {
        by_name.entry(l.name).or_default().push(l);
    }
    let mut found: Vec<(Node, LocalRef)> = Vec::new();
    for group in by_name.values().filter(|g| g.len() > 1) {
        for inner in group.iter().filter(|l| !matches!(l.kind, LocalKind::Value | LocalKind::BackingField)) {
            let at = inner.decl;
            let hides = group.iter().filter(|o| *o != inner).any(|outer| {
                let Some(scope) = scope_of(outer).filter(|s| s.contains(at)) else { return false };
                // The initializer of a variable runs before the variable exists.
                let declared = outer.decl.ancestors().find(|a| a.is(Kind::LocalDeclarationStatement)).filter(|s| scope.contains(*s));
                let visible = outer.decl.start() < at.start() && !declared.is_some_and(|s| s.contains(at));
                // Static functions cannot see the variable, so nothing is hidden.
                let boundaries: Vec<Node> =
                    at.ancestors().take_while(|a| *a != scope).filter(|a| a.kind().is_function_boundary() || a.is(Kind::QueryExpression)).collect();
                visible && !boundaries.is_empty() && !boundaries.iter().any(|b| b.has_modifier("static"))
            });
            if hides {
                found.push((at.name().unwrap_or(at), *inner));
            }
        }
    }
    for (name, inner) in found {
        let wanted = cslint_rules_base::edits::fresh_variant(name, name.text());
        let edits = cslint_rules_base::naming::renamed(ctx, name, Sym::Local(inner), &wanted);
        ctx.report_fix("VariableHidesOuterVariable", name, format!("`{}` hides a variable of the enclosing function", name.text()), Safety::Safe, edits);
    }
}

fn using_declaration(ctx: &mut Ctx, node: Node) {
    let empty = node.body().is_none_or(|b| b.is(Kind::Block) && b.first_named().is_none());
    let block = node.parent().is_some_and(|p| p.is(Kind::Block));
    // Nothing may run between the end of the statement and the end of the block.
    let last = std::iter::successors(node.next_named(), |n| n.next_named())
        .all(|n| n.is_any(&[Kind::LocalFunctionStatement, Kind::BreakStatement, Kind::ContinueStatement]) || n.is(Kind::ReturnStatement) && n.expr().is_none());
    if !empty && block && last && node.has(Kind::VariableDeclaration) && ctx.project.info.lang_version.at_least(8) {
        ctx.report_fix(
            "ConvertToUsingDeclaration",
            node.find(Kind::KwUsing).unwrap_or(node),
            "A `using` declaration avoids the nesting",
            Safety::Safe,
            cslint_rules_base::edits::using_declaration(ctx, node),
        );
    }
}

fn async_functions(ctx: &mut Ctx, node: Node) {
    let Some(keyword) = node.modifiers().find(|m| m.text() == "async") else { return };
    // The awaits of a nested function belong to it.
    let awaits = |n: Node| {
        n.is(Kind::AwaitExpression)
            || n.is_any(&[Kind::ForeachStatement, Kind::UsingStatement, Kind::LocalDeclarationStatement]) && n.first_leaf().text() == "await"
    };
    let void = if node.kind().is_lambda() || node.is(Kind::AnonymousMethodExpression) {
        ctx.model.converted(node).def().and_then(|d| d.invoke()).is_some_and(|m| m.ty.is_void())
    } else {
        node.ty().is_some_and(|t| ctx.model.ty(t).is_void())
    };
    let awaited: Vec<Node> = node.walk_same_function().filter(|n| awaits(*n)).collect();
    if !awaited.is_empty() {
        // Nobody can catch what such a function throws, unless it does so itself.
        let caught = |n: &Node| {
            n.ancestors()
                .take_while(|a| *a != node)
                .any(|a| a.is(Kind::TryStatement) && a.child(Field::Body).is_some_and(|b| b.contains(*n)) && catches_all(ctx, a))
        };
        if void && !awaited.iter().all(caught) {
            let lambda = node.kind().is_lambda() || node.is(Kind::AnonymousMethodExpression);
            if lambda && node.parent().is_some_and(|p| p.is(Kind::AssignmentExpression) && p.op() == "+=") {
                return;
            }
            let id = if lambda {
                "AsyncVoidLambda"
            } else if handles_event(ctx, node) {
                "AsyncVoidEventHandlerMethod"
            } else {
                "AsyncVoidMethod"
            };
            let message = "An exception in an `async void` function ends the process";
            let edits = if id == "AsyncVoidLambda" {
                let decl = node.parent().filter(|p| p.is(Kind::VariableDeclarator));
                let statement = decl.and_then(Node::parent).and_then(Node::parent).filter(|s| s.is(Kind::LocalDeclarationStatement));
                let single = statement.is_some_and(|s| s.walk().filter(|n| n.is(Kind::VariableDeclarator)).count() == 1);
                let ty = decl.and_then(Node::parent).and_then(Node::ty);
                let action = ty.is_some_and(|t| matches!(t.text(), "Action" | "System.Action"));
                let local = decl.and_then(|d| ctx.model.declared(d));
                let safe = local.is_some_and(|l| {
                    ctx.model.nodes().filter(|(n, i)| i.sym == Sym::Local(l) && n.is(Kind::Identifier) && Some(*n) != decl.and_then(Node::name)).all(
                        |(n, _)| {
                            n.parent().is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(n))
                                && n.parent().and_then(Node::parent).is_some_and(|p| p.is(Kind::ExpressionStatement))
                        },
                    )
                });
                if single && action && safe { vec![replace(ty.unwrap(), "System.Func<System.Threading.Tasks.Task>")] } else { vec![] }
            } else if matches!(id, "AsyncVoidMethod" | "AsyncVoidEventHandlerMethod") && node.is(Kind::MethodDeclaration) && node.ty().is_some() {
                let blocked = node.has_modifier("override")
                    || node.has_modifier("virtual")
                    || node.has_modifier("abstract")
                    || node.has_modifier("extern")
                    || ctx.model.member_at(node).is_none_or(|m| {
                        m.is_override() || m.explicit_interface.is_some() || m.container.is_interface() || !ctx.project.implemented(m).is_empty()
                    });
                let member = ctx.model.member_at(node);
                let group = member.is_some_and(|m| {
                    let invocation = |n: Node| {
                        if n.is(Kind::InvocationExpression) && ctx.model.call(n) == Some(m) {
                            return true;
                        }
                        let parent = n.parent();
                        if parent.is_some_and(|p| p.is(Kind::InvocationExpression) && p.expr() == Some(n)) {
                            return true;
                        }
                        parent
                            .filter(|p| p.is(Kind::MemberAccessExpression) && p.name() == Some(n))
                            .is_some_and(|p| p.parent().is_some_and(|c| c.is(Kind::InvocationExpression) && c.expr() == Some(p)))
                    };
                    ctx.model.nodes().any(|(n, i)| i.sym.member() == Some(m) && !m.decl.is_some_and(|d| d.contains(n)) && !invocation(n))
                });
                if blocked || group {
                    vec![]
                } else {
                    let ty = node.ty().unwrap();
                    vec![replace(ty, cslint_rules_base::edits::type_name(ctx, node, "System.Threading.Tasks", "Task"))]
                }
            } else {
                vec![]
            };
            ctx.report_fix(id, keyword, message, Safety::Suggestion, edits);
        }
        return;
    }
    let id = if void { "AsyncVoidMethodWithoutAwait" } else { "AsyncMethodWithoutAwait" };
    let edits = if void { vec![cslint_rules_base::edits::without_word(keyword)] } else { vec![] };
    ctx.report_fix(id, keyword, "Nothing is awaited, so this runs synchronously", Safety::Suggestion, edits);
}

fn abstract_constructor(ctx: &mut Ctx, node: Node) {
    let Some(keyword) = node.modifiers().find(|m| m.text() == "public") else { return };
    if ctx.model.member_at(node).is_some_and(|m| m.container.is_class() && m.container.is_abstract()) {
        let edits = vec![replace(keyword, "protected")];
        ctx.report_fix("PublicConstructorInAbstractClass", keyword, "Only derived types can call this constructor", Safety::Safe, edits);
    }
}

fn flow_attribute(ctx: &mut Ctx, node: Node) {
    let Some(ty) = node.ty().map(|t| ctx.model.ty(t)).filter(|t| t.is_known() && !t.is_type_param()) else { return };
    let returned = node.is(Kind::MethodDeclaration);
    let nullable = ty.nullable_underlying().is_some() || ty.ann == Ann::Nullable;
    let plain_value = ty.is_value_type() && !nullable;
    // Without annotations the attribute is the only information there is.
    if !plain_value && !nullable && ty.ann != Ann::NotNull {
        return;
    }
    // Together with `NotNull`, `MaybeNull` is a contradiction and not a repetition.
    let promised = node
        .find_all(Kind::AttributeList)
        .flat_map(|l| l.find_all(Kind::Attribute))
        .any(|a| a.name().is_some_and(|n| n.text().rsplit('.').next().is_some_and(|n| n.trim_end_matches("Attribute") == "NotNull")));
    for list in node.find_all(Kind::AttributeList).filter(|l| l.text().trim_start_matches('[').trim_start().starts_with("return") == returned) {
        let attributes: Vec<Node> = list.find_all(Kind::Attribute).collect();
        for &a in &attributes {
            let name = a.name().map(Node::text).unwrap_or_default();
            if name.starts_with("JetBrains.") {
                continue;
            }
            let idle = match name.rsplit('.').next().unwrap_or(name).trim_end_matches("Attribute") {
                "NotNull" | "NotNullWhen" => !nullable,
                "MaybeNull" | "MaybeNullWhen" => (plain_value || nullable) && !promised,
                _ => false,
            };
            if idle {
                let end = list.next_leaf().map_or(list.end(), Node::start);
                let edits = if attributes.len() == 1 { vec![delete(list.start()..end)] } else { vec![] };
                ctx.report_fix("RedundantNullableFlowAttribute", a, "The type already says this", Safety::Safe, edits);
            }
        }
    }
}

fn is_collection(ty: Ty) -> bool {
    const TYPES: &[&str] = &[
        "List",
        "Dictionary",
        "HashSet",
        "Queue",
        "Stack",
        "LinkedList",
        "SortedSet",
        "SortedDictionary",
        "SortedList",
        "ICollection",
        "IList",
        "IDictionary",
        "ISet",
        "ConcurrentBag",
        "ConcurrentQueue",
        "ConcurrentStack",
        "ConcurrentDictionary",
    ];
    ty.def().is_some_and(|d| TYPES.contains(&d.name) && matches!(d.namespace, "System.Collections.Generic" | "System.Collections.Concurrent"))
}

/// A new collection without elements, or none at all.
fn starts_empty(ctx: &Ctx, value: Option<Node>) -> bool {
    let Some(value) = value.map(Node::unparen) else { return true };
    match value.kind() {
        Kind::CollectionExpression => value.first_named().is_none(),
        Kind::ObjectCreationExpression | Kind::ImplicitObjectCreationExpression => {
            let filled = value.find(Kind::InitializerExpression).is_some_and(|i| i.first_named().is_some());
            // A capacity or comparer adds nothing; another collection does.
            let copies =
                |a: Node| ctx.project.implements(ctx.model.ty(a), "System.Collections.Generic", "IEnumerable", 1).is_some() || !ctx.model.ty(a).is_known();
            !filled && !value.args().filter_map(Node::expr).any(copies)
        }
        _ => value.is(Kind::NullLiteral),
    }
}

fn never_updated(ctx: &mut Ctx, node: Node) {
    let Some(name) = node.name() else { return };
    if !starts_empty(ctx, node.child(Field::Value)) {
        return;
    }
    if let Some(m) = ctx.model.member_at(node).filter(|m| is_collection(m.ty)) {
        let (u, f) = (ctx.usage.member(m), ctx.foreign.member(m));
        let (reads, filled) = (u.reads + f.reads, u.filled + f.filled);
        let exposed = m.is_property() && !m.flags.has(Flags::AUTO) || !m.attributes().is_empty() || ctx.usage.may_mean(m.name);
        if !exposed && filled > 0 && reads == filled + u.drained + f.drained && u.writes + f.writes == 0 {
            let id =
                if m.access.min(m.container.effective_access()) == Access::Private { "CollectionNeverQueried.Local" } else { "CollectionNeverQueried.Global" };
            ctx.report(id, name, format!("`{}` is filled but its content is never used", name.text()));
        }
    }
    let suffix = if let Some(m) = ctx.model.member_at(node) {
        let hidden =
            m.is_property() && !m.flags.has(Flags::AUTO) || !m.attributes().is_empty() || ctx.usage.ty(m.container).bound || ctx.foreign.ty(m.container).bound;
        let u = ctx.usage.member(m);
        if hidden || !is_collection(m.ty) || u.updated + ctx.foreign.member(m).updated > 0 || u.reads == 0 {
            return;
        }
        if m.access.min(m.container.effective_access()) == Access::Private { "Local" } else { "Global" }
    } else {
        let Some(local) = ctx.model.declared(node).filter(|l| is_collection(l.ty) && node.child(Field::Value).is_some()) else { return };
        let mut used = false;
        for n in uses(ctx, local) {
            if collection_update(access_expression(n)) {
                return;
            }
            used = true;
        }
        if !used {
            return;
        }
        "Local"
    };
    ctx.report(&format!("CollectionNeverUpdated.{suffix}"), name, format!("Nothing ever adds to `{}`", name.text()));
}

fn catches_all(ctx: &Ctx, statement: Node) -> bool {
    statement.find_all(Kind::CatchClause).any(|c| {
        let ty = c.find(Kind::CatchDeclaration).and_then(Node::ty).map(|t| ctx.model.ty(t));
        c.find(Kind::CatchFilterClause).is_none() && ty.is_none_or(|t| t.is_named("System", "Exception", 0))
    })
}

/// `(object sender, EventArgs e)`
fn handles_event(ctx: &Ctx, node: Node) -> bool {
    let types: Vec<Ty> =
        node.find(Kind::ParameterList).into_iter().flat_map(|l| l.find_all(Kind::Parameter)).filter_map(Node::ty).map(|t| ctx.model.ty(t)).collect();
    matches!(types[..], [sender, args] if sender.is(Special::Object) && ctx.project.base_chain(args).any(|b| b.is_named("System", "EventArgs", 0)))
}

/// Parameters of a primary constructor that members read stay in scope as if they were fields.
fn hidden_primary_parameters(ctx: &mut Ctx, node: Node) {
    let Some(list) = node.find(Kind::ParameterList) else { return };
    let member_of = |n: Node| n.ancestors().take_while(|a| *a != node).filter(|a| a.kind().is_member_declaration()).last();
    let captured: Vec<&'static str> = list
        .find_all(Kind::Parameter)
        .filter_map(|p| ctx.model.declared(p))
        .filter(|p| {
            uses(ctx, p).any(|n| {
                // Initializers run in the constructor and need no capture.
                member_of(n).is_some_and(|m| !m.is(Kind::FieldDeclaration) && !m.child(Field::Value).is_some_and(|v| v.contains(n)))
            })
        })
        .map(|p| p.name)
        .collect();
    if captured.is_empty() {
        return;
    }
    let hiding: Vec<LocalRef> = ctx
        .model
        .locals()
        .filter(|l| captured.contains(&l.name) && !matches!(l.kind, LocalKind::Value | LocalKind::BackingField))
        .filter(|l| node.contains(l.decl) && !list.contains(l.decl))
        .filter(|l| {
            // Nested types and static members cannot see the parameter.
            l.decl.ancestors().find(|a| a.kind().is_type_declaration()) == Some(node)
                && member_of(l.decl).is_some_and(|m| !m.has_modifier("static") && !m.is(Kind::ConstructorDeclaration))
        })
        .collect();
    for l in hiding {
        let parameter = matches!(l.kind, LocalKind::Parameter | LocalKind::LambdaParameter);
        let id = if parameter { "ParameterHidesPrimaryConstructorParameter" } else { "LocalVariableHidesPrimaryConstructorParameter" };
        let at = l.decl.name().unwrap_or(l.decl);
        let wanted = cslint_rules_base::edits::fresh_variant(at, at.text());
        let edits = cslint_rules_base::naming::renamed(ctx, at, Sym::Local(l), &wanted);
        ctx.report_fix(id, at, format!("`{}` hides a parameter of the primary constructor", l.name), Safety::Safe, edits);
    }
}

fn silent_event(ctx: &mut Ctx, node: Node) {
    let (Some(m), Some(name)) = (ctx.model.member_at(node).filter(|m| m.kind == MemberKind::Event), node.name()) else { return };
    let contract = m.is_override() || m.explicit_interface.is_some() || !ctx.project.implemented(m).is_empty();
    let subscribed = |x: MemberRef| ctx.usage.member(x).writes + ctx.foreign.member(x).writes > 0;
    if contract || !m.attributes().is_empty() || subscribed(m) || ctx.usage.implementations(m).iter().any(|x| subscribed(x)) {
        return;
    }
    let id = if m.access.min(m.container.effective_access()) == Access::Private { "EventNeverSubscribedTo.Local" } else { "EventNeverSubscribedTo.Global" };
    ctx.report(id, name, format!("Nothing subscribes to `{}`", name.text()));
}

/// The body of `m` does nothing but use `base`, with the same arguments.
fn forwards(ctx: &Ctx, node: Node, m: MemberRef, base: MemberRef) -> bool {
    let to_base = |e: Node| e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|b| b.is(Kind::Base)) && ctx.model.member(e).is_some_and(|x| x == base);
    if m.is_property() {
        let accessor = |a: Node| {
            let Some(e) = only_expression(a) else { return false };
            if a.name().is_some_and(|n| n.text() == "get") {
                return to_base(e);
            }
            e.is(Kind::AssignmentExpression) && e.op() == "=" && e.left().is_some_and(to_base) && e.right().is_some_and(|r| r.text() == "value")
        };
        match node.child(Field::Accessors) {
            Some(list) => list.find_all(Kind::AccessorDeclaration).all(accessor),
            None => only_expression(node).is_some_and(to_base),
        }
    } else {
        let call = only_expression(node).map(|e| if e.is(Kind::AwaitExpression) { e.expr().unwrap_or(e) } else { e });
        call.filter(|c| c.is(Kind::InvocationExpression)).is_some_and(|c| {
            let args: Vec<Node> = c.args().filter_map(Node::expr).collect();
            let names = node.find(Kind::ParameterList).into_iter().flat_map(|l| l.find_all(Kind::Parameter)).filter_map(Node::name);
            c.expr().is_some_and(|e| to_base(e) || e.is(Kind::MemberAccessExpression) && e.expr().is_some_and(|b| b.is(Kind::Base)) && ctx.model.call(c) == Some(base))
                && args.len() == m.params.len()
                && names.zip(&args).all(|(p, a)| p.text() == a.text())
                // Renamed parameters are a reason to override.
                && m.params.iter().zip(base.params).all(|(own, theirs)| own.name == theirs.name)
        })
    }
}

/// An override that only calls what it overrides.
fn forwarding_override(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.member_at(node).filter(|m| m.is_override() && !m.flags.has(Flags::SEALED) && !m.is_abstract()) else { return };
    let Some(base) = ctx.project.overridden(m).map(|f| f.member).filter(|b| !b.is_abstract()) else { return };
    // The compiler wants `GetHashCode` next to an `Equals` that does something.
    let equality = m.name == "GetHashCode"
        && m.container
            .members()
            .named("Equals")
            .iter()
            .any(|e| e.is_override() && !e.decl.is_some_and(|d| ctx.project.overridden(e).is_some_and(|b| forwards(ctx, d, e, b.member))));
    if equality || node.has(Kind::AttributeList) || !forwards(ctx, node, m, base) {
        return;
    }
    // The documentation belongs to the member.
    let from = node.prev_leaf().map_or(0, Node::end);
    let start = ctx.file.comments_in(from..node.start()).find(|c| c.doc).map_or(node.start(), |c| c.start);
    let commented = ctx.file.comments_in(start..node.end()).next().is_some();
    // Other default values change what callers pass.
    let defaults = m.params.iter().zip(base.params).any(|(own, theirs)| own.default != theirs.default);
    let end = node.next_leaf().map_or(node.end(), |n| ctx.file.comments_in(node.end()..n.start()).next().map_or(n.start(), |c| c.start));
    let edits = if commented || defaults { vec![] } else { vec![delete(node.start()..end)] };
    ctx.report_fix("RedundantOverriddenMember", start..node.end(), format!("`{}` only calls the member it overrides", m.name), Safety::Safe, edits);
}

/// The expression a function consists of.
fn only_expression(function: Node) -> Option<Node> {
    if let Some(arrow) = function.find(Kind::ArrowExpressionClause) {
        return arrow.expr();
    }
    let body = function.body().or_else(|| function.find(Kind::Block))?;
    let only = body.first_named().filter(|s| s.next_named().is_none())?;
    only.expr().filter(|_| only.is_any(&[Kind::ExpressionStatement, Kind::ReturnStatement]))
}

/// `[AllowNull] string` is `string?`, wherever values only go one way.
fn nullable_attribute(ctx: &mut Ctx, node: Node) {
    if !ctx.model.nullable_at(node).annotations {
        return;
    }
    let simple = |n: Node| n.name().map(|x| x.text().rsplit('.').next().unwrap_or_default().trim_end_matches("Attribute"));
    let Some(attribute @ ("AllowNull" | "MaybeNull")) = simple(node) else { return };
    let Some((list, owner)) = node.parent().and_then(|l| Some((l, l.parent()?))) else { return };
    let has = |name: &str| owner.find_all(Kind::AttributeList).flat_map(|l| l.find_all(Kind::Attribute)).any(|a| simple(a) == Some(name));
    let ty = match owner.kind() {
        Kind::FieldDeclaration => owner.find(Kind::VariableDeclaration).and_then(Node::ty),
        _ => owner.ty(),
    };
    let Some(ty) = ty else { return };
    let enough = match owner.kind() {
        Kind::MethodDeclaration => attribute == "MaybeNull",
        Kind::Parameter if owner.has_modifier("out") => attribute == "MaybeNull",
        Kind::Parameter => attribute == "AllowNull" && !owner.has_modifier("ref"),
        Kind::FieldDeclaration => has("AllowNull") && has("MaybeNull"),
        Kind::PropertyDeclaration => {
            let Some(m) = ctx.model.member_at(owner) else { return };
            match (m.getter.is_some(), m.setter.is_some()) {
                (true, false) => attribute == "MaybeNull",
                (false, true) => attribute == "AllowNull",
                _ => has("AllowNull") && has("MaybeNull"),
            }
        }
        _ => false,
    };
    let t = ctx.model.ty(ty);
    if !enough || t.is_value_type() || t.ann == Ann::Nullable || !t.is_known() {
        return;
    }
    // With two attributes both have to go at once.
    let alone = list.find_all(Kind::Attribute).count() == 1 && !(has("AllowNull") && has("MaybeNull"));
    let next = list.next_leaf().map_or(list.end(), Node::start);
    let commented = ctx.file.comments_in(list.start()..next).next().is_some();
    let edits = if alone && !commented { vec![delete(list.start()..next), Edit { range: ty.end()..ty.end(), text: "?".into() }] } else { vec![] };
    ctx.report_fix("UseNullableAnnotationInsteadOfAttribute", node, "`?` says this without an attribute", Safety::Suggestion, edits);
}

/// A value available as a `[ProvidesContext]` member or parameter of the current scope.
struct ContextValue {
    name: &'static str,
    ty: Ty,
    member: Option<MemberRef>,
    local: Option<LocalRef>,
    decl: Option<Node>,
}

fn has_provides_context(node: Node) -> bool {
    node.find_all(Kind::Attribute).any(|a| {
        a.name().is_some_and(|n| {
            let text = n.text();
            let short = text.rsplit('.').next().unwrap_or(text);
            short == "ProvidesContext" || short == "ProvidesContextAttribute"
        })
    })
}

fn context_values(ctx: &Ctx, node: Node) -> Vec<ContextValue> {
    let mut out = Vec::new();
    if let Some(t) = ctx.model.enclosing_type(node) {
        for m in t.members().all.iter().copied() {
            if !matches!(m.kind, MemberKind::Field | MemberKind::Property) || !m.attributes().iter().any(|a| a.is("ProvidesContextAttribute")) {
                continue;
            }
            out.push(ContextValue { name: m.name, ty: m.ty, member: Some(m), local: None, decl: m.decl });
        }
    }
    for a in node.ancestors() {
        if a.kind().is_member_declaration() || a.kind().is_type_declaration() {
            break;
        }
        if !a.is(Kind::ParameterList) {
            continue;
        }
        for p in a.find_all(Kind::Parameter).filter(|p| has_provides_context(*p)) {
            let Some(name) = p.name() else { continue };
            let Some(ty) = p.ty().map(|t| ctx.model.ty(t)) else { continue };
            let local = ctx.model.declared(p).or_else(|| ctx.model.local(name));
            out.push(ContextValue { name: name.text(), ty, member: None, local, decl: Some(p) });
        }
    }
    out
}

fn context_value(ctx: &mut Ctx, node: Node) {
    if node.is(Kind::MemberAccessExpression) && node.expr().is_some_and(|e| ctx.model.ty(e).same(ctx.model.ty(node))) {
        return;
    }
    let ty = ctx.model.ty(node);
    if !ty.is_known() || ty.has_error() {
        return;
    }
    let contexts = context_values(ctx, node);
    let matches: Vec<&ContextValue> = contexts.iter().filter(|c| c.ty.same(ty)).collect();
    let [context] = matches[..] else { return };
    if context.decl.is_some_and(|d| d.contains(node)) {
        return;
    }
    if context.member.is_some_and(|m| ctx.model.member(node) == Some(m)) {
        return;
    }
    if context.local.is_some_and(|l| ctx.model.local(node) == Some(l)) {
        return;
    }
    // An instance context value is not reachable from a static member.
    let in_static = node.ancestors().find(|a| a.kind().is_member_declaration()).is_some_and(|m| m.has_modifier("static"));
    if in_static && context.member.is_some_and(|m| !m.is_static()) {
        return;
    }
    let text = if let Some(m) = context.member.filter(|m| m.is_static()) { format!("{}.{}", m.container.name, context.name) } else { context.name.to_string() };
    ctx.report_fix("ContextValueIsProvided", node, format!("Use the provided context value `{}`", context.name), Safety::Suggestion, vec![replace(node, text)]);
}

/// Consecutive `///` comments directly above a declaration.
fn leading_docs(ctx: &Ctx, node: Node) -> Vec<cslint_lint::syntax::lexer::Comment> {
    let mut comments = Vec::new();
    let mut cursor = node.start();
    for c in ctx.file.comments.iter().rev() {
        if c.end > cursor {
            continue;
        }
        let gap = &ctx.file.text[c.end as usize..cursor as usize];
        if !gap.trim().is_empty() || !c.doc {
            break;
        }
        comments.push(*c);
        cursor = c.start;
    }
    comments.reverse();
    comments
}

fn documented_decl(decl: Node) -> bool {
    let from = decl.prev_leaf().map_or(0, Node::end);
    decl.file().comments_in(from..decl.start()).any(|c| c.doc)
}

fn inheritdoc_usage(ctx: &mut Ctx, node: Node) {
    let Some(m) = ctx.model.member_at(node) else { return };
    let docs = leading_docs(ctx, node);
    if docs.is_empty() {
        return;
    }
    let has_inherit = docs.iter().any(|c| ctx.file.slice(c.start..c.end).contains("<inheritdoc"));
    if has_inherit {
        return;
    }
    let base_documented = ctx.project.overridden(m).and_then(|f| f.member.decl).is_some_and(documented_decl)
        || ctx.project.implemented(m).iter().any(|f| f.member.decl.is_some_and(documented_decl));
    if !base_documented {
        return;
    }
    let at = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()).unwrap_or(node);
    let first = docs[0];
    let indent = ctx.file.indent_at(first.start);
    let text = format!("/// <inheritdoc />{}{indent}", ctx.file.newline());
    ctx.report_fix(
        "InheritdocConsiderUsage",
        at,
        "The base member is documented; `<inheritdoc />` avoids repeating its documentation",
        Safety::Safe,
        vec![insert(first.start, text)],
    );
}

fn private_member_doc(ctx: &mut Ctx, node: Node) {
    if !ctx.enabled("InternalOrPrivateMemberNotDocumented") {
        return;
    }
    let is_type = node.kind().is_type_declaration();
    let (holder, at, name, access, documented) = if is_type {
        let Some(t) = ctx.model.type_at(node) else { return };
        let decls = t.decls.get().map_or(&[][..], Vec::as_slice);
        if decls.first() != Some(&node) {
            return;
        }
        let access = t.effective_access();
        if !matches!(access, Access::Private | Access::ProtectedAndInternal | Access::Internal) {
            return;
        }
        let documented = decls.iter().any(|d| {
            let from = d.prev_leaf().map_or(0, Node::end);
            d.file().comments_in(from..d.start()).any(|c| c.doc)
        });
        let Some(at) = node.name() else { return };
        (node, at, t.name.to_string(), access, documented)
    } else {
        let Some(m) = ctx.model.member_at(node) else { return };
        if m.flags.has(Flags::SYNTHESIZED)
            || m.is_override()
            || m.explicit_interface.is_some()
            || m.kind == MemberKind::Destructor
            || m.attributes().iter().any(|a| a.is("CompilerGeneratedAttribute"))
        {
            return;
        }
        let access = m.access.min(m.container.effective_access());
        if !matches!(access, Access::Private | Access::ProtectedAndInternal | Access::Internal) {
            return;
        }
        let holder = if node.is(Kind::VariableDeclarator) { node.parent().and_then(Node::parent).unwrap_or(node) } else { node };
        let documented = documented_decl(holder);
        let at = node.name().or_else(|| node.find(Kind::This)).or_else(|| node.operator()).unwrap_or(node);
        (holder, at, m.name.to_string(), access, documented)
    };
    if documented {
        return;
    }
    let indent = ctx.file.indent_at(holder.start());
    let line = ctx.file.line_range(holder.line()).start;
    let alone = ctx.file.line_col(holder.start()).1 as usize == indent.len() && ctx.file.slice(line..holder.start()).trim().is_empty();
    let edits = if alone {
        let nl = ctx.file.newline();
        vec![insert(holder.start(), format!("/// <summary>{nl}{indent}/// {nl}{indent}/// </summary>{nl}{indent}"))]
    } else {
        vec![]
    };
    ctx.report_fix("InternalOrPrivateMemberNotDocumented", at, format!("`{name}` is {} but nothing documents it", access.text()), Safety::Safe, edits);
}
