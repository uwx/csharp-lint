// Lists the C# inspections of an installed ReSharper CLI from public attribute metadata only
// (no method bodies are read). Usage: rsattrs <resharper-tools-dir> <issues.xml> <out.json>
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using System.Xml.Linq;

var dir = args[0];
var severityOf = new Dictionary<string, string>();       // highlighting type -> inspection id
var languages = new Dictionary<string, SortedSet<string>>(); // inspection id -> languages
var fixes = new Dictionary<string, SortedSet<string>>();  // highlighting type -> quick fix type
foreach (var file in Directory.GetFiles(dir, "JetBrains.*.dll"))
{
    using var stream = File.OpenRead(file);
    using var pe = new PEReader(stream);
    if (!pe.HasMetadata) continue;
    var md = pe.GetMetadataReader();
    foreach (var handle in md.TypeDefinitions)
    {
        var type = md.GetTypeDefinition(handle);
        var typeName = md.GetString(type.Name);
        foreach (var ch in type.GetCustomAttributes())
        {
            var attr = md.GetCustomAttribute(ch);
            var attrName = AttributeName(md, attr);
            if (!attrName.EndsWith("SeverityHighlightingAttribute") && !attrName.StartsWith("QuickFix")) continue;
            CustomAttributeValue<string> value;
            try { value = attr.DecodeValue(new Provider()); } catch { continue; }
            if (attrName.EndsWith("SeverityHighlightingAttribute"))
            {
                if (value.FixedArguments.Length == 0 || value.FixedArguments[0].Value is not string id) continue;
                var langs = value.FixedArguments.Skip(1).Select(a => a.Value as string).FirstOrDefault(v => v != null) ?? "";
                severityOf[typeName] = id;
                if (!languages.TryGetValue(id, out var set)) languages[id] = set = new(StringComparer.Ordinal);
                foreach (var l in langs.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)) set.Add(l);
            }
        }
        // A quick fix takes the highlighting it handles as a constructor argument.
        if (!typeName.EndsWith("Fix")) continue;
        foreach (var mh in type.GetMethods())
        {
            var m = md.GetMethodDefinition(mh);
            if (md.GetString(m.Name) != ".ctor") continue;
            MethodSignature<string> sig;
            try { sig = m.DecodeSignature(new Provider(), 0); } catch { continue; }
            foreach (var p in sig.ParameterTypes)
            {
                if (!fixes.TryGetValue(p, out var set)) fixes[p] = set = new(StringComparer.Ordinal);
                set.Add(typeName);
            }
        }
    }
}

var rules = new List<object>();
var fixable = 0;
foreach (var issue in XDocument.Load(args[1]).Descendants("IssueType"))
{
    var id = (string)issue.Attribute("Id")!;
    if (!languages.TryGetValue(id, out var langs) || !langs.Contains("CSHARP")) continue;
    var fixers = severityOf.Where(p => p.Value == id).SelectMany(p => fixes.GetValueOrDefault(p.Key) ?? []).Distinct().Order(StringComparer.Ordinal).ToArray();
    if (fixers.Length > 0) fixable++;
    rules.Add(new
    {
        id, source = "resharper", severity = ((string)issue.Attribute("Severity")!).ToLowerInvariant(),
        category = (string?)issue.Attribute("CategoryId"), fixable = fixers.Length > 0,
    });
}
File.WriteAllText(args[2], JsonSerializer.Serialize(rules, new JsonSerializerOptions { WriteIndented = true, Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping }));
Console.WriteLine($"{rules.Count} C# inspections, {fixable} with quick fixes");
foreach (var g in rules.GroupBy(r => (string)((dynamic)r).severity)) Console.WriteLine($"{g.Key}: {g.Count()}");
foreach (var g in rules.GroupBy(r => (string)((dynamic)r).category)) Console.WriteLine($"{g.Key}: {g.Count()}");
var all = XDocument.Load(args[1]).Descendants("IssueType").Select(i => (string)i.Attribute("Id")!).ToHashSet();
Console.WriteLine("no language metadata: " + string.Join(' ', all.Where(i => !languages.ContainsKey(i) && !i.StartsWith("Cpp"))));

static string AttributeName(MetadataReader md, CustomAttribute attr)
{
    if (attr.Constructor.Kind == HandleKind.MemberReference)
    {
        var parent = md.GetMemberReference((MemberReferenceHandle)attr.Constructor).Parent;
        return parent.Kind == HandleKind.TypeReference ? md.GetString(md.GetTypeReference((TypeReferenceHandle)parent).Name) : "";
    }
    return md.GetString(md.GetTypeDefinition(md.GetMethodDefinition((MethodDefinitionHandle)attr.Constructor).GetDeclaringType()).Name);
}

sealed class Provider : ICustomAttributeTypeProvider<string>, ISignatureTypeProvider<string, int>
{
    public string GetPrimitiveType(PrimitiveTypeCode c) => c.ToString();
    public string GetSystemType() => "Type";
    public string GetSZArrayType(string e) => e + "[]";
    public string GetTypeFromDefinition(MetadataReader r, TypeDefinitionHandle h, byte k) => r.GetString(r.GetTypeDefinition(h).Name);
    public string GetTypeFromReference(MetadataReader r, TypeReferenceHandle h, byte k) => r.GetString(r.GetTypeReference(h).Name);
    public string GetTypeFromSerializedName(string n) => n;
    public PrimitiveTypeCode GetUnderlyingEnumType(string t) => PrimitiveTypeCode.Int32;
    public bool IsSystemType(string t) => t == "Type";
    public string GetArrayType(string e, ArrayShape s) => e;
    public string GetByReferenceType(string e) => e;
    public string GetFunctionPointerType(MethodSignature<string> s) => "fnptr";
    public string GetGenericInstantiation(string g, System.Collections.Immutable.ImmutableArray<string> a) => g;
    public string GetGenericMethodParameter(int c, int i) => "!!" + i;
    public string GetGenericTypeParameter(int c, int i) => "!" + i;
    public string GetModifiedType(string m, string u, bool r) => u;
    public string GetPinnedType(string e) => e;
    public string GetPointerType(string e) => e;
    public string GetTypeFromSpecification(MetadataReader r, int c, TypeSpecificationHandle h, byte k) => r.GetTypeSpecification(h).DecodeSignature(this, c);
}
