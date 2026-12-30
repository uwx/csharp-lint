// rules: CanSimplifyDictionaryTryGetValueWithGetValueOrDefault
using System.Collections.Concurrent;
using System.Collections.Generic;
namespace F;
public class A
{
    private readonly ConcurrentDictionary<int, string> _c = new();
    private readonly Dictionary<int, string> _d = new();
    private readonly IReadOnlyDictionary<int, string> _r = new Dictionary<int, string>();
    private readonly IDictionary<int, string> _i = new Dictionary<int, string>();
    public string? M1(int k) => _c.GetValueOrDefault(k);
    public string? M2(int k) => _d.GetValueOrDefault(k);
    public string? M3(int k) => _r.GetValueOrDefault(k);
    public string? M4(int k) => _i.TryGetValue(k, out string? v) ? v : null;
}
