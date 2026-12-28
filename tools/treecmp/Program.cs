// Compares csharp-lint syntax trees with Roslyn's. Usage: treecmp <file-list> <spans-from-example-tree>
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

var ours = File.ReadLines(args[1]).Select(l => l.Split('\t')).GroupBy(p => p[0]).ToDictionary(g => g.Key, g => g.Select(p => (Map(p[1]), int.Parse(p[2]), int.Parse(p[3]))).ToHashSet());
int files = 0, same = 0, skipped = 0;
long nodes = 0;
var missing = new Dictionary<string, (int Count, string Example)>();
foreach (var path in File.ReadLines(args[0]))
{
    if (!ours.TryGetValue(path, out var mine)) continue;
    var text = File.ReadAllText(path);
    var tree = CSharpSyntaxTree.ParseText(text, new CSharpParseOptions(LanguageVersion.Preview));
    if (tree.GetDiagnostics().Any(d => d.Severity == DiagnosticSeverity.Error)) { skipped++; continue; }
    files++;
    var bad = false;
    foreach (var node in tree.GetRoot().DescendantNodes())
    {
        var kind = Name(node);
        if (kind == null || node.Span.IsEmpty) continue;
        nodes++;
        if (mine.Contains((kind, node.SpanStart, node.Span.End))) continue;
        bad = true;
        var line = node.GetLocation().GetLineSpan().StartLinePosition.Line + 1;
        var old = missing.GetValueOrDefault(kind);
        missing[kind] = (old.Count + 1, old.Example ?? $"{path}:{line}: {node.ToString().ReplaceLineEndings(" ")[..Math.Min(110, node.ToString().ReplaceLineEndings(" ").Length)]}");
    }
    if (!bad) same++;
}
Console.WriteLine($"{same}/{files} files identical, {nodes} nodes compared, {skipped} skipped (Roslyn syntax errors)");
foreach (var (k, v) in missing.OrderByDescending(p => p.Value.Count).Take(40)) Console.WriteLine($"{v.Count,6} {k}  {v.Example}");

static string Map(string k) => k switch
{
    "UsingStatement" or "ForStatement" => k,
    "RawStringLiteral" or "VerbatimStringLiteral" or "StringLiteral" => "String",
    "IntegerLiteral" or "RealLiteral" => "Number",
    "ImplicitType" => "Identifier",
    "TypePattern" or "ConstantPattern" => "ConstOrType",
    "This" => "ThisExpression", "Base" => "BaseExpression",
    "MethodDeclaration" => k,
    _ => k,
};

static string? Name(SyntaxNode n) => n switch
{
    IdentifierNameSyntax { Parent: NameColonSyntax or NameEqualsSyntax or TypeParameterConstraintClauseSyntax or AttributeTargetSpecifierSyntax } => null,
    IdentifierNameSyntax => "Identifier",
    GenericNameSyntax => "GenericName", QualifiedNameSyntax => "QualifiedName", PredefinedTypeSyntax => "PredefinedType",
    LiteralExpressionSyntax l => l.Kind() switch
    {
        SyntaxKind.NumericLiteralExpression => "Number", SyntaxKind.StringLiteralExpression or SyntaxKind.Utf8StringLiteralExpression => "String",
        SyntaxKind.CharacterLiteralExpression => "CharacterLiteral", SyntaxKind.NullLiteralExpression => "NullLiteral",
        SyntaxKind.TrueLiteralExpression or SyntaxKind.FalseLiteralExpression => "BooleanLiteral", SyntaxKind.DefaultLiteralExpression => "DefaultExpression", _ => null,
    },
    BinaryExpressionSyntax b => b.Kind() switch { SyntaxKind.IsExpression => "IsExpression", SyntaxKind.AsExpression => "AsExpression", _ => "BinaryExpression" },
    AssignmentExpressionSyntax => "AssignmentExpression", PrefixUnaryExpressionSyntax => "PrefixUnaryExpression", PostfixUnaryExpressionSyntax => "PostfixUnaryExpression",
    MemberAccessExpressionSyntax => "MemberAccessExpression", InvocationExpressionSyntax => "InvocationExpression", ElementAccessExpressionSyntax => "ElementAccessExpression",
    ConditionalAccessExpressionSyntax => "ConditionalAccessExpression", ConditionalExpressionSyntax => "ConditionalExpression", CastExpressionSyntax => "CastExpression",
    ParenthesizedExpressionSyntax => "ParenthesizedExpression", TupleExpressionSyntax => "TupleExpression", LambdaExpressionSyntax => "LambdaExpression",
    AnonymousMethodExpressionSyntax => "AnonymousMethodExpression", ObjectCreationExpressionSyntax => "ObjectCreationExpression",
    ImplicitObjectCreationExpressionSyntax => "ImplicitObjectCreationExpression", ArrayCreationExpressionSyntax => "ArrayCreationExpression",
    InitializerExpressionSyntax { RawKind: not (int)SyntaxKind.ComplexElementInitializerExpression } => "InitializerExpression", AwaitExpressionSyntax => "AwaitExpression",
    IsPatternExpressionSyntax => "IsPatternExpression", SwitchExpressionSyntax => "SwitchExpression", SwitchExpressionArmSyntax => "SwitchExpressionArm",
    QueryExpressionSyntax => "QueryExpression", RangeExpressionSyntax => "RangeExpression", WithExpressionSyntax => "WithExpression", ThrowExpressionSyntax => "ThrowExpression",
    InterpolatedStringExpressionSyntax => "InterpolatedStringExpression", InterpolationSyntax => "Interpolation", CollectionExpressionSyntax => "CollectionExpression",
    ConstantPatternSyntax or TypePatternSyntax => "ConstOrType", DeclarationPatternSyntax => "DeclarationPattern", VarPatternSyntax => "VarPattern", DiscardPatternSyntax => "DiscardPattern",
    RecursivePatternSyntax => "RecursivePattern", RelationalPatternSyntax => "RelationalPattern", ParenthesizedPatternSyntax => "ParenthesizedPattern", ListPatternSyntax => "ListPattern",
    BinaryPatternSyntax b => b.IsKind(SyntaxKind.AndPattern) ? "AndPattern" : "OrPattern", UnaryPatternSyntax => "NegatedPattern",
    DeclarationExpressionSyntax => "DeclarationExpression", ArgumentSyntax => "Argument", ParameterSyntax => "Parameter", NullableTypeSyntax => "NullableType",
    ArrayTypeSyntax => "ArrayType", TupleTypeSyntax => "TupleType", PointerTypeSyntax => "PointerType", AttributeListSyntax => "AttributeList", AttributeSyntax => "Attribute",
    BlockSyntax => "Block", LocalDeclarationStatementSyntax => "LocalDeclarationStatement", LocalFunctionStatementSyntax => "LocalFunctionStatement",
    ForEachStatementSyntax or ForEachVariableStatementSyntax => "ForeachStatement", LabeledStatementSyntax => "LabeledStatement",
    CommonForEachStatementSyntax => null,
    StatementSyntax s => s.Kind() is SyntaxKind.UncheckedStatement ? "CheckedStatement" : s.Kind() is SyntaxKind.GotoCaseStatement or SyntaxKind.GotoDefaultStatement ? "GotoStatement" : s.Kind() is SyntaxKind.YieldBreakStatement or SyntaxKind.YieldReturnStatement ? "YieldStatement" : s.Kind().ToString(),
    VariableDeclarationSyntax => "VariableDeclaration", VariableDeclaratorSyntax => "VariableDeclarator", GlobalStatementSyntax => "GlobalStatement",
    ExtensionBlockDeclarationSyntax => "ExtensionDeclaration", RecordDeclarationSyntax => "RecordDeclaration", UsingDirectiveSyntax => "UsingDirective",
    MemberDeclarationSyntax m => m.Kind().ToString(), AccessorDeclarationSyntax => "AccessorDeclaration",
    _ => null,
};
