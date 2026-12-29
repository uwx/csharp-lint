using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.Loader;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CodeActions;
using Microsoft.CodeAnalysis.CodeFixes;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.Diagnostics;
using Microsoft.CodeAnalysis.Text;
using RoslynDiagnostic = Microsoft.CodeAnalysis.Diagnostic;

namespace Cslint.RoslynBridge;

public sealed class Request
{
    public List<ProjectRequest> Projects { get; set; } = new();
}

public sealed class ProjectRequest
{
    public string Name { get; set; } = "";
    public string AssemblyName { get; set; } = "";
    public string LanguageVersion { get; set; } = "preview";
    public string Nullable { get; set; } = "disable";
    public bool AllowUnsafe { get; set; }
    public bool Analyze { get; set; }
    public bool Fix { get; set; }
    public List<string> Defines { get; set; } = new();
    public List<string> Sources { get; set; } = new();
    public List<string> References { get; set; } = new();
    public List<int> Dependencies { get; set; } = new();
    public List<string> GlobalUsings { get; set; } = new();
    public List<string> Analyzers { get; set; } = new();
    public Dictionary<string, Dictionary<string, string>> Severities { get; set; } = new();
}

public sealed class TextEdit
{
    public int Start { get; set; }
    public int End { get; set; }
    public string NewText { get; set; } = "";
}

public sealed class Fix
{
    public List<TextEdit> Edits { get; set; } = new();
}

public sealed class Diagnostic
{
    public string Project { get; set; } = "";
    public string Id { get; set; } = "";
    public string Severity { get; set; } = "";
    public string Message { get; set; } = "";
    public string File { get; set; } = "";
    public int Line { get; set; }
    public int Column { get; set; }
    public int EndLine { get; set; }
    public int EndColumn { get; set; }
    public Fix? Fix { get; set; }
}

public sealed class Response
{
    public List<Diagnostic> Diagnostics { get; set; } = new();
    public List<string> Warnings { get; set; } = new();
}

internal sealed class AnalyzerLoader : IAnalyzerAssemblyLoader
{
    private readonly Dictionary<string, AssemblyLoadContext> _contexts = new(StringComparer.OrdinalIgnoreCase);
    private readonly Dictionary<string, Assembly> _assemblies = new(StringComparer.OrdinalIgnoreCase);

    public void AddDependencyLocation(string fullPath)
    {
    }

    public Assembly LoadFromPath(string fullPath)
    {
        if (_assemblies.TryGetValue(fullPath, out var loaded))
        {
            return loaded;
        }
        var path = Path.GetFullPath(fullPath);
        var dir = Path.GetDirectoryName(path) ?? ".";
        if (!_contexts.TryGetValue(dir, out var context))
        {
            context = new AnalyzerLoadContext(dir);
            _contexts[dir] = context;
        }
        var assembly = context.LoadFromAssemblyPath(path);
        _assemblies[fullPath] = assembly;
        return assembly;
    }
}

internal sealed class AnalyzerLoadContext : AssemblyLoadContext
{
    private readonly string _dir;

    public AnalyzerLoadContext(string dir)
        : base(isCollectible: false)
    {
        _dir = dir;
    }

    protected override Assembly? Load(AssemblyName name)
    {
        if (name.Name is null)
        {
            return null;
        }
        // Roslyn and the runtime libraries must keep their identity from the default context.
        if (name.Name.StartsWith("Microsoft.CodeAnalysis", StringComparison.Ordinal)
            || name.Name == "System.Collections.Immutable"
            || name.Name == "System.Reflection.Metadata")
        {
            return null;
        }
        var candidate = Path.Combine(_dir, name.Name + ".dll");
        return File.Exists(candidate) ? LoadFromAssemblyPath(candidate) : null;
    }
}

internal sealed class SeverityProvider : SyntaxTreeOptionsProvider
{
    private readonly Dictionary<string, Dictionary<string, ReportDiagnostic>> _byFile;

    public SeverityProvider(Dictionary<string, Dictionary<string, string>> byFile)
    {
        _byFile = new Dictionary<string, Dictionary<string, ReportDiagnostic>>(StringComparer.OrdinalIgnoreCase);
        foreach (var entry in byFile)
        {
            var map = new Dictionary<string, ReportDiagnostic>(StringComparer.OrdinalIgnoreCase);
            foreach (var (id, severity) in entry.Value)
            {
                map[id] = ToReport(severity);
            }
            _byFile[entry.Key] = map;
        }
    }

    public override GeneratedKind IsGenerated(SyntaxTree tree, CancellationToken cancellationToken) => GeneratedKind.NotGenerated;

    public override bool TryGetDiagnosticValue(SyntaxTree tree, string diagnosticId, CancellationToken cancellationToken, out ReportDiagnostic severity)
    {
        if (_byFile.TryGetValue(tree.FilePath, out var map) && map.TryGetValue(diagnosticId, out severity))
        {
            return true;
        }
        severity = ReportDiagnostic.Default;
        return false;
    }

    public override bool TryGetGlobalDiagnosticValue(string diagnosticId, CancellationToken cancellationToken, out ReportDiagnostic severity)
    {
        severity = ReportDiagnostic.Default;
        return false;
    }

    private static ReportDiagnostic ToReport(string severity) => severity switch
    {
        "off" => ReportDiagnostic.Suppress,
        "hint" => ReportDiagnostic.Hidden,
        "suggestion" => ReportDiagnostic.Info,
        "warning" => ReportDiagnostic.Warn,
        "error" => ReportDiagnostic.Error,
        _ => ReportDiagnostic.Default,
    };
}

public static class Program
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        WriteIndented = false,
    };

    public static async Task<int> Main(string[] args)
    {
        if (args.Length < 2)
        {
            Console.Error.WriteLine("usage: Cslint.RoslynBridge <request.json> <response.json>");
            return 2;
        }
        var response = new Response();
        try
        {
            var request = JsonSerializer.Deserialize<Request>(File.ReadAllText(args[0]), JsonOptions) ?? new Request();
            await Run(request, response).ConfigureAwait(false);
        }
        catch (Exception ex)
        {
            response.Warnings.Add($"bridge failure: {ex.GetType().Name}: {ex.Message}");
            try
            {
                File.WriteAllText(args[1], JsonSerializer.Serialize(response, JsonOptions));
            }
            catch
            {
            }
            return 1;
        }
        File.WriteAllText(args[1], JsonSerializer.Serialize(response, JsonOptions));
        return 0;
    }

    private static async Task Run(Request request, Response response)
    {
        var references = new List<MetadataReference?>();
        foreach (var project in request.Projects)
        {
            try
            {
                references.Add(await AnalyzeProject(project, references, response).ConfigureAwait(false));
            }
            catch (Exception ex)
            {
                response.Warnings.Add($"{project.Name}: {ex.GetType().Name}: {ex.Message}");
                references.Add(null);
            }
        }
    }

    private static List<CodeFixProvider> LoadFixers(List<string> analyzerPaths, AnalyzerLoader loader, string projectName, Response response)
    {
        var fixers = new List<CodeFixProvider>();
        foreach (var path in analyzerPaths)
        {
            if (!File.Exists(path))
            {
                continue;
            }
            try
            {
                var assembly = loader.LoadFromPath(path);
                Type[] types;
                try
                {
                    types = assembly.GetTypes();
                }
                catch (ReflectionTypeLoadException ex)
                {
                    types = ex.Types.Where(t => t is not null).ToArray()!;
                }
                foreach (var type in types)
                {
                    if (type is null || type.IsAbstract || !typeof(CodeFixProvider).IsAssignableFrom(type))
                    {
                        continue;
                    }
                    var export = type.GetCustomAttribute<ExportCodeFixProviderAttribute>();
                    if (export is not null && export.Languages is { Length: > 0 } && !export.Languages.Contains(LanguageNames.CSharp))
                    {
                        continue;
                    }
                    if (Activator.CreateInstance(type) is CodeFixProvider fixer)
                    {
                        fixers.Add(fixer);
                    }
                }
            }
            catch (Exception ex)
            {
                response.Warnings.Add($"{projectName}: fixers {path}: {ex.GetType().Name}: {ex.Message}");
            }
        }
        return fixers;
    }

    private static Solution BuildFixSolution(ProjectRequest project, List<SyntaxTree> trees, List<MetadataReference> refs, CSharpParseOptions parseOptions, CSharpCompilationOptions options)
    {
        var workspace = new AdhocWorkspace();
        var projectId = ProjectId.CreateNewId();
        var name = string.IsNullOrEmpty(project.AssemblyName) ? project.Name : project.AssemblyName;
        var solution = workspace.CurrentSolution.AddProject(ProjectInfo.Create(
            projectId,
            VersionStamp.Create(),
            project.Name,
            name,
            LanguageNames.CSharp,
            compilationOptions: options,
            parseOptions: parseOptions,
            metadataReferences: refs));
        foreach (var tree in trees)
        {
            var path = tree.FilePath;
            if (string.IsNullOrEmpty(path))
            {
                continue;
            }
            var id = DocumentId.CreateNewId(projectId);
            solution = solution.AddDocument(id, Path.GetFileName(path), tree.GetRoot(), null, path, false, PreservationMode.PreserveIdentity);
        }
        return solution;
    }

    private static IEnumerable<CodeAction> ExpandActions(CodeAction action)
    {
        if (action.NestedActions.Length > 0)
        {
            foreach (var nested in action.NestedActions)
            {
                foreach (var expanded in ExpandActions(nested))
                {
                    yield return expanded;
                }
            }
            yield break;
        }
        yield return action;
    }

    private static async Task<bool> OnlyDocumentChanged(Solution original, Solution changed, DocumentId target, CancellationToken cancellationToken)
    {
        if (!original.ProjectIds.ToHashSet().SetEquals(changed.ProjectIds))
        {
            return false;
        }
        if (changed.GetDocument(target) is null)
        {
            return false;
        }
        foreach (var projectId in original.ProjectIds)
        {
            var oldProject = original.GetProject(projectId)!;
            var newProject = changed.GetProject(projectId);
            if (newProject is null || !oldProject.DocumentIds.ToHashSet().SetEquals(newProject.DocumentIds))
            {
                return false;
            }
            foreach (var documentId in oldProject.DocumentIds)
            {
                if (documentId == target)
                {
                    continue;
                }
                var oldDoc = original.GetDocument(documentId);
                var newDoc = changed.GetDocument(documentId);
                if (oldDoc is null || newDoc is null)
                {
                    return false;
                }
                var oldText = await oldDoc.GetTextAsync(cancellationToken).ConfigureAwait(false);
                var newText = await newDoc.GetTextAsync(cancellationToken).ConfigureAwait(false);
                if (!oldText.ContentEquals(newText))
                {
                    return false;
                }
            }
        }
        return true;
    }

    private static async Task<Fix?> FindFix(
        Document document,
        RoslynDiagnostic diagnostic,
        List<CodeFixProvider> providers,
        CancellationToken cancellationToken)
    {
        var actions = new List<CodeAction>();
        foreach (var fixer in providers)
        {
            if (!fixer.FixableDiagnosticIds.Contains(diagnostic.Id))
            {
                continue;
            }
            var context = new CodeFixContext(document, diagnostic, (action, _) => actions.Add(action), cancellationToken);
            try
            {
                await fixer.RegisterCodeFixesAsync(context).ConfigureAwait(false);
            }
            catch
            {
                // A broken provider must not hide diagnostics from other providers.
            }
        }
        var original = document.Project.Solution;
        var oldText = await document.GetTextAsync(cancellationToken).ConfigureAwait(false);
        foreach (var action in actions.SelectMany(ExpandActions))
        {
            ImmutableArray<CodeActionOperation> operations;
            try
            {
                operations = await action.GetOperationsAsync(cancellationToken).ConfigureAwait(false);
            }
            catch
            {
                continue;
            }
            foreach (var operation in operations)
            {
                if (operation is not ApplyChangesOperation applied)
                {
                    continue;
                }
                if (!await OnlyDocumentChanged(original, applied.ChangedSolution, document.Id, cancellationToken).ConfigureAwait(false))
                {
                    continue;
                }
                var newDocument = applied.ChangedSolution.GetDocument(document.Id);
                if (newDocument is null)
                {
                    continue;
                }
                var newText = await newDocument.GetTextAsync(cancellationToken).ConfigureAwait(false);
                var changes = newText.GetTextChanges(oldText);
                if (changes.Count == 0)
                {
                    continue;
                }
                return new Fix
                {
                    Edits = changes.Select(change => new TextEdit
                    {
                        Start = change.Span.Start,
                        End = change.Span.End,
                        NewText = change.NewText ?? "",
                    }).ToList(),
                };
            }
        }
        return null;
    }

    private static async Task<MetadataReference?> AnalyzeProject(ProjectRequest project, List<MetadataReference?> previous, Response response)
    {
        var refs = new List<MetadataReference>();
        foreach (var dependency in project.Dependencies)
        {
            if (dependency >= 0 && dependency < previous.Count && previous[dependency] is { } reference)
            {
                refs.Add(reference);
            }
        }
        foreach (var path in project.References)
        {
            try
            {
                if (File.Exists(path))
                {
                    refs.Add(MetadataReference.CreateFromFile(path));
                }
            }
            catch (Exception ex)
            {
                response.Warnings.Add($"{project.Name}: reference {path}: {ex.Message}");
            }
        }

        var parseOptions = new CSharpParseOptions(ParseLanguage(project.LanguageVersion), preprocessorSymbols: project.Defines);
        var trees = new List<SyntaxTree>();
        foreach (var path in project.Sources)
        {
            try
            {
                if (File.Exists(path))
                {
                    trees.Add(CSharpSyntaxTree.ParseText(SourceText.From(File.ReadAllText(path)), parseOptions, path));
                }
            }
            catch (Exception ex)
            {
                response.Warnings.Add($"{project.Name}: source {path}: {ex.Message}");
            }
        }
        if (project.GlobalUsings.Count > 0)
        {
            var text = string.Join("\n", project.GlobalUsings.Select(u => $"global using {u.TrimEnd(';')};")) + "\n";
            var dir = project.Sources.Count > 0 ? Path.GetDirectoryName(project.Sources[0]) ?? "" : "";
            trees.Add(CSharpSyntaxTree.ParseText(SourceText.From(text), parseOptions, Path.Combine(dir, "__CslintGlobalUsings.g.cs")));
        }

        var options = new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary)
            .WithNullableContextOptions(ParseNullable(project.Nullable))
            .WithAllowUnsafe(project.AllowUnsafe)
            .WithOptimizationLevel(OptimizationLevel.Debug)
            .WithConcurrentBuild(true)
            .WithSyntaxTreeOptionsProvider(new SeverityProvider(project.Severities));
        var compilation = CSharpCompilation.Create(
            string.IsNullOrEmpty(project.AssemblyName) ? project.Name : project.AssemblyName,
            trees,
            refs,
            options);

        if (project.Analyze && project.Analyzers.Count > 0)
        {
            var analyzers = ImmutableArray.CreateBuilder<DiagnosticAnalyzer>();
            var loader = new AnalyzerLoader();
            foreach (var path in project.Analyzers)
            {
                if (!File.Exists(path))
                {
                    continue;
                }
                try
                {
                    var file = new AnalyzerFileReference(path, loader);
                    analyzers.AddRange(file.GetAnalyzers(LanguageNames.CSharp));
                }
                catch (Exception ex)
                {
                    response.Warnings.Add($"{project.Name}: analyzer {path}: {ex.Message}");
                }
            }
            if (analyzers.Count > 0)
            {
                var fixers = project.Fix ? LoadFixers(project.Analyzers, loader, project.Name, response) : new List<CodeFixProvider>();
                Solution? fixSolution = null;
                var withAnalyzers = compilation.WithAnalyzers(
                    analyzers.ToImmutable(),
                    new CompilationWithAnalyzersOptions(
                        options: null,
                        onAnalyzerException: (ex, analyzer, _) =>
                            response.Warnings.Add($"{project.Name}: analyzer {analyzer.GetType().FullName}: {ex.GetType().Name}: {ex.Message}"),
                        concurrentAnalysis: true,
                        logAnalyzerExecutionTime: false,
                        reportSuppressedDiagnostics: false));
                var diagnostics = await withAnalyzers.GetAnalyzerDiagnosticsAsync().ConfigureAwait(false);
                foreach (var diagnostic in diagnostics)
                {
                    if (diagnostic.IsSuppressed)
                    {
                        continue;
                    }
                    var location = diagnostic.Location;
                    string file;
                    int line;
                    int column;
                    int endLine;
                    int endColumn;
                    if (location.IsInSource)
                    {
                        var span = location.GetLineSpan();
                        file = span.Path ?? "";
                        line = span.StartLinePosition.Line + 1;
                        column = span.StartLinePosition.Character + 1;
                        endLine = span.EndLinePosition.Line + 1;
                        endColumn = span.EndLinePosition.Character + 1;
                    }
                    else
                    {
                        file = project.Sources.FirstOrDefault() ?? "";
                        line = endLine = 1;
                        column = endColumn = 1;
                    }
                    Fix? fix = null;
                    if (fixers.Count > 0 && location.IsInSource)
                    {
                        fixSolution ??= BuildFixSolution(project, trees, refs, parseOptions, options);
                        var document = fixSolution.GetDocumentIdsWithFilePath(file).Select(id => fixSolution.GetDocument(id)).FirstOrDefault(d => d is not null);
                        if (document is not null)
                        {
                            fix = await FindFix(document, diagnostic, fixers, CancellationToken.None).ConfigureAwait(false);
                        }
                    }
                    response.Diagnostics.Add(new Diagnostic
                    {
                        Project = project.Name,
                        Id = diagnostic.Id,
                        Severity = diagnostic.Severity.ToString().ToLowerInvariant(),
                        Message = diagnostic.GetMessage(CultureInfo.InvariantCulture),
                        File = file,
                        Line = line,
                        Column = column,
                        EndLine = endLine,
                        EndColumn = endColumn,
                        Fix = fix,
                    });
                }
            }
        }
        return compilation.ToMetadataReference();
    }

    private static LanguageVersion ParseLanguage(string text)
    {
        if (LanguageVersionFacts.TryParse(text, out var version))
        {
            return version;
        }
        return LanguageVersion.Preview;
    }

    private static NullableContextOptions ParseNullable(string text) => text.ToLowerInvariant() switch
    {
        "enable" => NullableContextOptions.Enable,
        "warnings" => NullableContextOptions.Warnings,
        "annotations" => NullableContextOptions.Annotations,
        _ => NullableContextOptions.Disable,
    };
}
