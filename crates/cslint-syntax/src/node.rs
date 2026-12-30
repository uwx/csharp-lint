use super::{Field, Kind, NodeData, SourceFile};
use std::hash::{Hash, Hasher};
use std::ops::Range;

/// A cheap handle to a syntax node or token.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    file: &'a SourceFile,
    id: u32,
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && std::ptr::eq(self.file, other.file)
    }
}
impl Eq for Node<'_> {}
impl Hash for Node<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}#{} `{}`", self.kind(), self.id, self.text())
    }
}

impl<'a> Node<'a> {
    pub(super) fn new(file: &'a SourceFile, id: u32) -> Self {
        Self { file, id }
    }

    fn data(self) -> &'a NodeData {
        &self.file.nodes[self.id as usize]
    }

    pub fn file(self) -> &'a SourceFile {
        self.file
    }

    pub fn id(self) -> u32 {
        self.id
    }

    pub fn kind(self) -> Kind {
        self.data().kind
    }

    /// The field this node fills in its parent.
    pub fn field(self) -> Field {
        self.data().field
    }

    pub fn is(self, kind: Kind) -> bool {
        self.kind() == kind
    }

    pub fn is_any(self, kinds: &[Kind]) -> bool {
        kinds.contains(&self.kind())
    }

    pub fn is_named(self) -> bool {
        !self.kind().is_token()
    }

    /// Whether this subtree contains a syntax error.
    pub fn has_error(self) -> bool {
        self.file.errors.iter().any(|e| e.offset >= self.start() && e.offset <= self.end())
    }

    pub fn start(self) -> u32 {
        self.data().start
    }

    pub fn end(self) -> u32 {
        self.data().end
    }

    pub fn range(self) -> Range<u32> {
        self.data().start..self.data().end
    }

    pub fn text(self) -> &'a str {
        self.file.text.get(self.start() as usize..self.end() as usize).unwrap_or("")
    }

    pub fn parent(self) -> Option<Node<'a>> {
        (self.id != 0).then(|| Self::new(self.file, self.data().parent))
    }

    pub fn parent_kind(self) -> Kind {
        self.parent().map_or(Kind::Error, Node::kind)
    }

    /// All children, tokens included.
    pub fn children(self) -> Children<'a> {
        Children { file: self.file, next: self.id + 1, end: self.data().subtree_end }
    }

    /// Named children (tokens such as punctuation and keywords are skipped).
    pub fn named(self) -> impl Iterator<Item = Node<'a>> {
        self.children().filter(|n| n.is_named())
    }

    pub fn child(self, field: Field) -> Option<Node<'a>> {
        self.children().find(|n| n.field() == field)
    }

    /// First direct child of the given kind.
    pub fn find(self, kind: Kind) -> Option<Node<'a>> {
        self.children().find(|n| n.kind() == kind)
    }

    pub fn find_all(self, kind: Kind) -> impl Iterator<Item = Node<'a>> {
        self.children().filter(move |n| n.kind() == kind)
    }

    pub fn has(self, kind: Kind) -> bool {
        self.find(kind).is_some()
    }

    pub fn first_named(self) -> Option<Node<'a>> {
        self.named().next()
    }

    pub fn last_named(self) -> Option<Node<'a>> {
        self.named().last()
    }

    pub fn nth_named(self, index: usize) -> Option<Node<'a>> {
        self.named().nth(index)
    }

    pub fn first_child(self) -> Option<Node<'a>> {
        self.children().next()
    }

    pub fn last_child(self) -> Option<Node<'a>> {
        self.children().last()
    }

    pub fn is_leaf(self) -> bool {
        self.data().subtree_end == self.id + 1
    }

    pub fn next_sibling(self) -> Option<Node<'a>> {
        let parent = self.parent()?;
        let next = self.data().subtree_end;
        (next < parent.data().subtree_end).then(|| Self::new(self.file, next))
    }

    pub fn prev_sibling(self) -> Option<Node<'a>> {
        self.parent()?.children().take_while(|n| n.id < self.id).last()
    }

    pub fn next_named(self) -> Option<Node<'a>> {
        std::iter::successors(self.next_sibling(), |n| n.next_sibling()).find(|n| n.is_named())
    }

    pub fn prev_named(self) -> Option<Node<'a>> {
        self.parent()?.named().take_while(|n| n.id < self.id).last()
    }

    /// Ancestors from the parent to the compilation unit.
    pub fn ancestors(self) -> impl Iterator<Item = Node<'a>> {
        std::iter::successors(self.parent(), |n| n.parent())
    }

    pub fn ancestor(self, kind: Kind) -> Option<Node<'a>> {
        self.ancestors().find(|n| n.kind() == kind)
    }

    pub fn ancestor_any(self, kinds: &[Kind]) -> Option<Node<'a>> {
        self.ancestors().find(|n| kinds.contains(&n.kind()))
    }

    /// Every node below this one in source order.
    pub fn descendants(self) -> impl DoubleEndedIterator<Item = Node<'a>> + Clone {
        let file = self.file;
        (self.id + 1..self.data().subtree_end).map(move |id| Self::new(file, id))
    }

    /// This node followed by its descendants.
    pub fn walk(self) -> impl DoubleEndedIterator<Item = Node<'a>> + Clone {
        let file = self.file;
        (self.id..self.data().subtree_end).map(move |id| Self::new(file, id))
    }

    /// Descendants that belong to the same function: nested lambdas, local functions and type
    /// declarations are reported but not entered.
    pub fn walk_same_function(self) -> SameFunction<'a> {
        SameFunction { file: self.file, next: self.id + 1, end: self.data().subtree_end }
    }

    pub fn contains(self, other: Node) -> bool {
        std::ptr::eq(self.file, other.file) && other.id >= self.id && other.id < self.data().subtree_end
    }

    pub fn subtree_end(self) -> u32 {
        self.data().subtree_end
    }

    pub fn leaves(self) -> impl Iterator<Item = Node<'a>> {
        self.walk().filter(|n| n.is_leaf() && n.start() < n.end())
    }

    pub fn first_leaf(self) -> Node<'a> {
        self.leaves().next().unwrap_or(self)
    }

    pub fn last_leaf(self) -> Node<'a> {
        self.descendants().rev().find(|n| n.is_leaf() && n.start() < n.end()).unwrap_or(self)
    }

    /// The token before this node in the file.
    pub fn prev_leaf(self) -> Option<Node<'a>> {
        (0..self.id).rev().map(|id| Self::new(self.file, id)).find(|n| n.is_leaf() && n.start() < n.end())
    }

    /// The token after this node in the file.
    pub fn next_leaf(self) -> Option<Node<'a>> {
        (self.data().subtree_end..self.file.nodes.len() as u32).map(|id| Self::new(self.file, id)).find(|n| n.is_leaf() && n.start() < n.end())
    }

    /// Token-for-token equality ignoring trivia.
    pub fn same_code(self, other: Node) -> bool {
        self == other || self.leaves().map(Node::text).eq(other.leaves().map(Node::text))
    }

    pub fn has_comments(self) -> bool {
        self.file.has_trivia(self.range())
    }

    pub fn is_single_line(self) -> bool {
        !self.text().contains('\n')
    }

    pub fn line(self) -> u32 {
        self.file.line_col(self.start()).0
    }

    pub fn end_line(self) -> u32 {
        self.file.line_col(self.end()).0
    }

    /// Strips redundant parentheses.
    pub fn unparen(self) -> Node<'a> {
        let mut node = self;
        while node.kind() == Kind::ParenthesizedExpression {
            match node.child(Field::Expression) {
                Some(inner) => node = inner,
                None => break,
            }
        }
        node
    }

    /// The outermost parenthesized expression that only wraps this node.
    pub fn outer_paren(self) -> Node<'a> {
        let mut node = self;
        while let Some(p) = node.parent().filter(|p| p.is(Kind::ParenthesizedExpression)) {
            node = p;
        }
        node
    }

    /// The operator token of a binary, assignment or unary expression.
    pub fn operator(self) -> Option<Node<'a>> {
        self.child(Field::Operator)
    }

    pub fn op(self) -> &'a str {
        self.operator().map_or("", Node::text)
    }

    pub fn left(self) -> Option<Node<'a>> {
        self.child(Field::Left)
    }

    pub fn right(self) -> Option<Node<'a>> {
        self.child(Field::Right)
    }

    /// Declared name of a declaration-like node.
    pub fn name(self) -> Option<Node<'a>> {
        self.child(Field::Name)
    }

    /// The operand of a wrapper such as a cast, `return`, argument, `await` or arrow clause.
    pub fn expr(self) -> Option<Node<'a>> {
        self.child(Field::Expression)
    }

    pub fn ty(self) -> Option<Node<'a>> {
        self.child(Field::Type)
    }

    pub fn condition(self) -> Option<Node<'a>> {
        self.child(Field::Condition)
    }

    /// Arguments of an invocation, creation, element access or attribute.
    pub fn args(self) -> impl Iterator<Item = Node<'a>> {
        self.child(Field::Arguments).into_iter().flat_map(|a| a.named().filter(|n| matches!(n.kind(), Kind::Argument | Kind::AttributeArgument)))
    }

    /// Parameters of a declaration or lambda.
    pub fn params(self) -> impl Iterator<Item = Node<'a>> {
        self.child(Field::Parameters).into_iter().flat_map(|p| p.walk().take(1).filter(|p| p.is(Kind::Parameter)).chain(p.find_all(Kind::Parameter)))
    }

    pub fn body(self) -> Option<Node<'a>> {
        self.child(Field::Body)
    }

    pub fn has_modifier(self, modifier: &str) -> bool {
        self.modifiers().any(|m| m.text() == modifier)
    }

    pub fn modifiers(self) -> impl Iterator<Item = Node<'a>> {
        self.find_all(Kind::Modifier)
    }
}

pub struct Children<'a> {
    file: &'a SourceFile,
    next: u32,
    end: u32,
}

impl<'a> Iterator for Children<'a> {
    type Item = Node<'a>;
    fn next(&mut self) -> Option<Node<'a>> {
        if self.next >= self.end {
            return None;
        }
        let node = Node::new(self.file, self.next);
        self.next = node.data().subtree_end;
        Some(node)
    }
}

pub struct SameFunction<'a> {
    file: &'a SourceFile,
    next: u32,
    end: u32,
}

impl<'a> Iterator for SameFunction<'a> {
    type Item = Node<'a>;
    fn next(&mut self) -> Option<Node<'a>> {
        if self.next >= self.end {
            return None;
        }
        let node = Node::new(self.file, self.next);
        self.next = if node.kind().is_function_boundary() { node.data().subtree_end } else { self.next + 1 };
        Some(node)
    }
}

impl Kind {
    pub fn is_function_boundary(self) -> bool {
        matches!(self, Kind::LambdaExpression | Kind::AnonymousMethodExpression | Kind::LocalFunctionStatement) || self.is_type_declaration()
    }

    pub fn is_type_declaration(self) -> bool {
        matches!(
            self,
            Kind::ClassDeclaration
                | Kind::StructDeclaration
                | Kind::RecordDeclaration
                | Kind::InterfaceDeclaration
                | Kind::EnumDeclaration
                | Kind::DelegateDeclaration
                | Kind::ExtensionDeclaration
                | Kind::UnionDeclaration
        )
    }

    pub fn is_member_declaration(self) -> bool {
        matches!(
            self,
            Kind::MethodDeclaration
                | Kind::PropertyDeclaration
                | Kind::FieldDeclaration
                | Kind::EventDeclaration
                | Kind::EventFieldDeclaration
                | Kind::IndexerDeclaration
                | Kind::OperatorDeclaration
                | Kind::ConversionOperatorDeclaration
                | Kind::ConstructorDeclaration
                | Kind::DestructorDeclaration
                | Kind::EnumMemberDeclaration
        )
    }

    pub fn is_loop(self) -> bool {
        matches!(self, Kind::ForStatement | Kind::ForeachStatement | Kind::WhileStatement | Kind::DoStatement)
    }

    pub fn is_statement(self) -> bool {
        self >= Kind::Block
            && self <= Kind::UnsafeStatement
            && !matches!(
                self,
                Kind::ElseClause
                    | Kind::SwitchSection
                    | Kind::CaseLabel
                    | Kind::DefaultLabel
                    | Kind::CatchClause
                    | Kind::CatchDeclaration
                    | Kind::CatchFilterClause
                    | Kind::FinallyClause
            )
    }

    pub fn is_literal(self) -> bool {
        self >= Kind::IntegerLiteral && self <= Kind::NullLiteral
    }

    pub fn is_string_literal(self) -> bool {
        matches!(self, Kind::StringLiteral | Kind::VerbatimStringLiteral | Kind::RawStringLiteral)
    }

    pub fn is_type(self) -> bool {
        (self >= Kind::Identifier && self <= Kind::ScopedType)
            && !matches!(self, Kind::TypeArgumentList | Kind::ArrayRankSpecifier | Kind::TupleElement | Kind::FunctionPointerParameter)
    }

    pub fn is_expression(self) -> bool {
        self.is_literal()
            || matches!(self, Kind::Identifier | Kind::GenericName | Kind::InterpolatedStringExpression)
            || (self >= Kind::This && self <= Kind::FieldExpression)
                && !matches!(
                    self,
                    Kind::AnonymousObjectMember
                        | Kind::SpreadElement
                        | Kind::WithElement
                        | Kind::SwitchExpressionArm
                        | Kind::FromClause
                        | Kind::LetClause
                        | Kind::WhereClause
                        | Kind::JoinClause
                        | Kind::JoinIntoClause
                        | Kind::OrderByClause
                        | Kind::Ordering
                        | Kind::SelectClause
                        | Kind::GroupClause
                        | Kind::QueryContinuation
                )
    }

    pub fn is_pattern(self) -> bool {
        self >= Kind::ConstantPattern
            && self <= Kind::ParenthesizedPattern
            && !matches!(self, Kind::PositionalPatternClause | Kind::PropertyPatternClause | Kind::Subpattern)
    }

    /// Lambda or anonymous method.
    pub fn is_lambda(self) -> bool {
        matches!(self, Kind::LambdaExpression | Kind::AnonymousMethodExpression)
    }
}
