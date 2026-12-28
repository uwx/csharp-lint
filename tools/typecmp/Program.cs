// Compares bound types with Roslyn's. Usage: typecmp <types-output> <references-file> [defines]
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

var rows = File.ReadLines(args[0]).Select(l => l.Split('\t')).GroupBy(p => p[0]).ToDictionary(g => g.Key, g => g.GroupBy(p => (int.Parse(p[2]), int.Parse(p[3]))).ToDictionary(x => x.Key, x => x.First()));
var options = new CSharpParseOptions(LanguageVersion.Preview, preprocessorSymbols: args.Length > 2 ? args[2].Split(';') : []);
var trees = rows.Keys.Select(p => CSharpSyntaxTree.ParseText(File.ReadAllText(p), options, p)).ToList();
var usings = File.ReadLines(args[1]).Where(l => l.StartsWith("using ")).Select(l => "global using " + l[6..] + ";");
trees.Add(CSharpSyntaxTree.ParseText(string.Join("\n", usings), options));
var refs = File.ReadLines(args[1]).Where(File.Exists).DistinctBy(Path.GetFileName).Select(p => (MetadataReference)MetadataReference.CreateFromFile(p)).ToList();
// Referenced projects compile in dependency order, each seeing the ones before it.
var libraryOptions = new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true);
string? name = null;
var sources = new List<string>();
var globals = new List<string>();
void Flush()
{
    if (name == null) return;
    var parsed = sources.Select(p => CSharpSyntaxTree.ParseText(File.ReadAllText(p), options, p)).Append(CSharpSyntaxTree.ParseText(string.Join("\n", globals.Select(u => $"global using {u};")), options));
    refs.Add(CSharpCompilation.Create(name, parsed, refs, libraryOptions).ToMetadataReference());
    sources.Clear(); globals.Clear();
}
foreach (var line in File.ReadLines(args[1]))
{
    if (line.StartsWith("project ")) { Flush(); name = line[8..]; }
    else if (line.StartsWith("source ")) sources.Add(line[7..]);
    else if (line.StartsWith("pusing ")) globals.Add(line[7..]);
}
Flush();
var compilation = CSharpCompilation.Create("x", trees, refs, new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
var format = SymbolDisplayFormat.MinimallyQualifiedFormat.WithMiscellaneousOptions(SymbolDisplayMiscellaneousOptions.UseSpecialTypes);
int total = 0, same = 0, unknown = 0, symTotal = 0, symSame = 0;
var bad = new Dictionary<string, (int, List<string>)>();
void Miss(string key, string example) { if (!bad.TryGetValue(key, out var v)) v = (0, []); if (v.Item2.Count < 3) v.Item2.Add(example); bad[key] = (v.Item1 + 1, v.Item2); }
foreach (var tree in trees.Take(trees.Count - 1))
{
    var model = compilation.GetSemanticModel(tree);
    var mine = rows[tree.FilePath];
    foreach (var e in tree.GetRoot().DescendantNodes().OfType<ExpressionSyntax>())
    {
        if (!mine.TryGetValue((e.SpanStart, e.Span.End), out var row)) continue;
        if (e.IsKind(SyntaxKind.DefaultLiteralExpression)) continue; // reported through its target type
        var type = model.GetTypeInfo(e).Type;
        if (type is null or IErrorTypeSymbol || type.IsAnonymousType || type.ToString()!.Contains("<anonymous")) continue;
        total++;
        var text = type.ToDisplayString(format).Replace("?[", "[");
        if (type is INamedTypeSymbol { IsTupleType: true } || text.Contains('(')) text = "tuple";
        var ours = row[4].Contains('(') ? "tuple" : row[4];
        var where = $"{Path.GetFileName(tree.FilePath)}:{tree.GetLineSpan(e.Span).StartLinePosition.Line + 1}: {e.ToString().ReplaceLineEndings(" ")}";
        where = where[..Math.Min(130, where.Length)];
        if (Last(text) == Last(ours)) same++;
        else { if (ours == "?") unknown++; Miss($"{e.Kind()} {(ours == "?" ? "unknown" : "wrong")}", $"{where} => {ours} vs {text}"); }
        if (e is InvocationExpressionSyntax && model.GetSymbolInfo(e).Symbol is IMethodSymbol m)
        {
            symTotal++;
            var s = $"{m.Name}/{(m.ReducedFrom ?? m).Parameters.Length}";
            if (s == row[5]) symSame++; else Miss("SYMBOL", $"{where} => {row[5]} vs {s}");
        }
    }
}
Console.WriteLine($"types {same}/{total} ({100.0 * same / total:F3}%), {unknown} unknown, {total - same - unknown} wrong; invocations {symSame}/{symTotal}");
foreach (var (k, v) in bad.OrderByDescending(p => p.Value.Item1).Take(22)) { Console.WriteLine($"{v.Item1,6} {k}"); foreach (var x in v.Item2) Console.WriteLine("         " + x); }
// Drops qualifiers, including constructed generic ones, but keeps type arguments.
static string Last(string s)
{
    var output = new System.Text.StringBuilder();
    var starts = new Stack<int>([0]);
    foreach (var c in s)
    {
        if (c == '.') { output.Length = starts.Peek(); continue; }
        output.Append(c);
        if (c is '<') starts.Push(output.Length);
        else if (c is '>' && starts.Count > 1) starts.Pop();
        else if (c is ',' or ' ') { starts.Pop(); starts.Push(output.Length); }
    }
    return output.ToString();
}
