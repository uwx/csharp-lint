// Dumps every C# diagnostic descriptor shipped in the .NET SDK (compiler, code style, NetAnalyzers)
// plus the ids each shipped code fix provider handles. Usage: catalog <sdk-dir> <out.json>
using System.Reflection;
using System.Runtime.Loader;
using System.Text.Json;

var sdk = args[0];
var analyzers = Path.Combine(sdk, "Sdks", "Microsoft.NET.Sdk", "analyzers");
var style = Path.Combine(sdk, "Sdks", "Microsoft.NET.Sdk", "codestyle", "cs");
var probe = new List<string> { Path.Combine(sdk, "Roslyn", "bincore"), analyzers, style };
probe.AddRange(args.Skip(2));
AssemblyLoadContext.Default.Resolving += (ctx, name) =>
    probe.Select(d => Path.Combine(d, name.Name + ".dll")).Where(File.Exists).Select(ctx.LoadFromAssemblyPath).FirstOrDefault();

var rules = new SortedDictionary<string, Dictionary<string, object?>>(StringComparer.Ordinal);
var fixable = new SortedDictionary<string, SortedSet<string>>(StringComparer.Ordinal);

// Compiler diagnostics: ErrorCode enum + ErrorFacts.
var cs = AssemblyLoadContext.Default.LoadFromAssemblyPath(Path.Combine(probe[0], "Microsoft.CodeAnalysis.CSharp.dll"));
var codeType = cs.GetType("Microsoft.CodeAnalysis.CSharp.ErrorCode")!;
var facts = cs.GetType("Microsoft.CodeAnalysis.CSharp.ErrorFacts")!;
const BindingFlags S = BindingFlags.Static | BindingFlags.NonPublic | BindingFlags.Public;
MethodInfo Fact(string n) => facts.GetMethods(S).First(m => m.Name == n && m.GetParameters()[0].ParameterType == codeType);
var getSeverity = Fact("GetSeverity");
var getWarningLevel = Fact("GetWarningLevel");
var getMessage = facts.GetMethods(S).First(m => m.Name == "GetMessage" && m.GetParameters().Length == 2 && m.GetParameters()[0].ParameterType == codeType);
var getTitle = Fact("GetTitle");
foreach (var code in Enum.GetValues(codeType))
{
    var name = code.ToString()!;
    var number = Convert.ToInt32(code);
    if (number <= 0) continue;
    string severity;
    try { severity = getSeverity.Invoke(null, [code])!.ToString()!; } catch { continue; }
    if (severity is not ("Warning" or "Info" or "Hidden")) continue;
    rules[$"CS{number:0000}"] = new()
    {
        ["id"] = $"CS{number:0000}", ["name"] = name, ["source"] = "compiler", ["severity"] = severity.ToLowerInvariant(),
        ["level"] = getWarningLevel.Invoke(null, [code]), ["title"] = getTitle.Invoke(null, [code])!.ToString(),
        ["message"] = getMessage.Invoke(null, [code, System.Globalization.CultureInfo.InvariantCulture]), ["enabled"] = true,
        ["category"] = "Compiler",
    };
}

foreach (var (file, source) in new[]
{
    (Path.Combine(style, "Microsoft.CodeAnalysis.CodeStyle.dll"), "codestyle"),
    (Path.Combine(style, "Microsoft.CodeAnalysis.CSharp.CodeStyle.dll"), "codestyle"),
    (Path.Combine(style, "Microsoft.CodeAnalysis.CodeStyle.Fixes.dll"), "codestyle"),
    (Path.Combine(style, "Microsoft.CodeAnalysis.CSharp.CodeStyle.Fixes.dll"), "codestyle"),
    (Path.Combine(analyzers, "Microsoft.CodeAnalysis.NetAnalyzers.dll"), "netanalyzers"),
    (Path.Combine(analyzers, "Microsoft.CodeAnalysis.CSharp.NetAnalyzers.dll"), "netanalyzers"),
})
{
    var asm = AssemblyLoadContext.Default.LoadFromAssemblyPath(file);
    Type[] types;
    try { types = asm.GetTypes(); }
    catch (ReflectionTypeLoadException e)
    {
        types = e.Types.OfType<Type>().ToArray();
        Console.Error.WriteLine($"{Path.GetFileName(file)}: {e.LoaderExceptions.Select(x => x?.Message).Distinct().Count()} load errors: {e.LoaderExceptions[0]?.Message}");
    }
    foreach (var type in types.Where(t => !t.IsAbstract))
    {
        bool Is(string b) { for (var t = type.BaseType; t != null; t = t.BaseType) if (t.FullName == b) return true; return false; }
        var analyzer = Is("Microsoft.CodeAnalysis.Diagnostics.DiagnosticAnalyzer");
        var fixer = Is("Microsoft.CodeAnalysis.CodeFixes.CodeFixProvider");
        if (!analyzer && !fixer) continue;
        object instance;
        try { instance = Activator.CreateInstance(type, true)!; }
        catch (Exception e) { Console.Error.WriteLine($"skip {type.Name}: {e.Message}"); continue; }
        if (fixer)
        {
            foreach (var id in (System.Collections.IEnumerable)type.GetProperty("FixableDiagnosticIds")!.GetValue(instance)!)
            {
                if (!fixable.TryGetValue((string)id, out var set)) fixable[(string)id] = set = new(StringComparer.Ordinal);
                set.Add(type.Name);
            }
            continue;
        }
        foreach (dynamic d in (System.Collections.IEnumerable)type.GetProperty("SupportedDiagnostics")!.GetValue(instance)!)
        {
            string id = d.Id;
            if (rules.TryGetValue(id, out var existing)) { ((SortedSet<string>)existing["analyzers"]!).Add(type.Name); continue; }
            rules[id] = new()
            {
                ["id"] = id, ["source"] = source, ["severity"] = ((object)d.DefaultSeverity).ToString()!.ToLowerInvariant(),
                ["enabled"] = (bool)d.IsEnabledByDefault, ["category"] = (string)d.Category, ["title"] = ((object)d.Title).ToString(),
                ["message"] = ((object)d.MessageFormat).ToString(), ["help"] = (string)d.HelpLinkUri,
                ["analyzers"] = new SortedSet<string>(StringComparer.Ordinal) { type.Name },
            };
        }
    }
}
foreach (var (id, set) in fixable) if (rules.TryGetValue(id, out var r)) r["fixers"] = set;
// Only facts are kept: rule text in csharp-lint is written independently.
foreach (var r in rules.Values)
{
    r["fixable"] = r.ContainsKey("fixers");
    foreach (var key in (string[])["title", "message", "help", "analyzers", "name"]) r.Remove(key);
}
File.WriteAllText(args[1], JsonSerializer.Serialize(rules.Values, new JsonSerializerOptions { WriteIndented = true, Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping }));
Console.WriteLine($"{rules.Count} rules; {rules.Values.Count(r => r.ContainsKey("fixers"))} fixable; compiler ids with fixers: {string.Join(' ', fixable.Keys.Where(k => k.StartsWith("CS")))}");
foreach (var g in rules.Values.GroupBy(r => (r["source"], r["severity"], r["enabled"]))) Console.WriteLine($"{g.Key}: {g.Count()}");
