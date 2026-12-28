// rules: CA1514 CA1708 CA1806 CA2011 CA2013
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace ca8;

public class V1 { public int Foo; private protected int foo; } //~ CA1708
public class V2 { public int Foo; private int foo; public int U() => foo; }
public class V3 { internal int Foo; internal int foo; } //~ CA1708
public class V4 { protected int Foo; protected int foo; } //~ CA1708
public class V5 { private int Foo; internal int foo; public int U() => Foo; }
public class V6 { internal void M(int Aa, int aa) { } public V6(int Bb, int bb) { } public int this[int Cc, int cc] => 1; protected void P(int Aa, int aa) { } } //~ CA1708
public delegate void V7(int Aa, int aa);
internal class V8 { public void M(int Aa, int aa) { } public class Foo { } public class foo { } }
public class V9 { public void M<Tt, TT>() { } }
public static class V10 { public static void M(int Aa, int aa) { } } //~ CA1708
public class V11 { public int Foo; public int foo; public int FOO; public int Bar; public int bar; } //~ CA1708

public class R
{
    private string _s; private readonly string _r = ""; public string Pf; private static string _st = ""; private R _o;
    public void Sub(string s, int n, string[] arr, ref string rs, in string ins)
    {
        _ = _s.Substring(2, _s.Length - 2); //~ CA1514
        _ = _r.Substring(2, _r.Length - 2); //~ CA1514
        _ = this._s.Substring(2, this._s.Length - 2); //~ CA1514
        _ = _st.Substring(2, _st.Length - 2); //~ CA1514
        _ = _o.Pf.Substring(2, _o.Pf.Length - 2); //~ CA1514
        _ = arr[0].Substring(2, arr[0].Length - 2);
        _ = rs.Substring(2, rs.Length - 2); //~ CA1514
        _ = ins.Substring(2, ins.Length - 2); //~ CA1514
        var l = s; _ = l.Substring(2, l.Length - 2); //~ CA1514
        _ = s.Substring(1 + n, s.Length - n - 1); //~ CA1514
        _ = s.Substring(1 + 2, s.Length - 3); //~ CA1514
        _ = s.Substring(3, s.Length - 1 - 2); //~ CA1514
        _ = s.Substring(n - 1, s.Length - n + 1); //~ CA1514
        _ = s.Substring(n * 2, s.Length - n * 2);
        _ = s.Substring(n * 2, s.Length - 2 * n);
        _ = s.Substring(s.IndexOf('a'), s.Length - s.IndexOf('a'));
        _ = s.Substring(_n, s.Length - _n); //~ CA1514
        _ = s.Substring(P, s.Length - P);
        _ = s.Substring((n), s.Length - (n)); //~ CA1514
        _ = s.Substring(n, s.Length + -n); //~ CA1514
        _ = this._s.Substring(2, _s.Length - 2); //~ CA1514
        _ = (s).Substring(2, s.Length - 2); //~ CA1514
        _ = s.Substring(-1 + n, s.Length - n + 1); //~ CA1514
    }
    private int _n; private int P => 1;
    public int this[int i] { get => 1; set { this[0] = value; } } //~ CA2011
    public int this[string i] { get => 1; set { this[i + "a"] = value; } } //~ CA2011
    public int Q { get => 1; set { if (_n > 1) { this.Q = 2; } else { Q = 3; } } } //~ CA2011
    public int W { get => 1; set { (W, _n) = (1, 2); } }
    public int Y { get => 1; set { ((R)this).Y = 2; } }
    public int Z { get => 1; set { void L() { Z = 1; } L(); } } //~ CA2011
    public int Vv { get => 1; set { base.ToString(); Vv = _n = 1; } } //~ CA2011
    public void Ref(int i, object o, string s)
    {
        _ = ReferenceEquals((object)(int)i, o); //~ CA2013
        _ = ReferenceEquals((i), o); //~ CA2013
        _ = ReferenceEquals((IComparable)i, o);
        _ = ReferenceEquals(i as object, o); //~ CA2013
        _ = ReferenceEquals(s, "a");
        object b = i; _ = ReferenceEquals(b, o);
        _ = ReferenceEquals(i > 1 ? 1 : 2, o); //~ CA2013
    }
    public void Ig(string s, List<int> l, IQueryable<int> q, object o)
    {
        l.First(); l.ToArray(); l.Any(); l.ElementAt(1); Enumerable.Range(0, 1); Enumerable.Empty<int>(); l.Sum(); l.Max(); l.Aggregate((a, b) => a); l.ToDictionary(x => x); //~ CA1806
        l.Single(); l.FirstOrDefault(); l.Contains(1); l.Append(1); l.Concat(l); l.OrderBy(x => x); l.AsEnumerable(); l.ToHashSet(); l.ToLookup(x => x); l.All(x => true); l.SequenceEqual(l); //~ CA1806
        q.Where(x => x > 1); q.ToList(); q.Count(); l.AsParallel(); l.TryGetNonEnumeratedCount(out var c); l.Last(); l.Average(); l.Min(); l.LongCount(); //~ CA1806
        DateTime.TryParse(s, out var d); Guid.TryParse(s, out var g); double.TryParse(s, null, out var e); TryParse(s, out var f); TryParseX(s, out var h); TryGet(s, out var j); Version.TryParse(s, out var k); //~ CA1806
        bool.TryParse(s, out _); System.Net.IPAddress.TryParse(s, out var ip); TryParse2(1); decimal.TryParse(s, System.Globalization.NumberStyles.Any, null, out var m); //~ CA1806
        s.Trim('a'); s.Replace("a", "b"); s.Remove(1); s.PadLeft(1); s.Insert(0, "a"); string.Copy(s); s.ReplaceLineEndings(); string.Create(1, 1, (x, y) => { }); s.Substring(1); string.Concat(o); s.ToString(null); s.TrimEnd(); //~ CA1806
        new R(); new List<int>(); new List<int> { 1 }; new Exception(); new Thread(() => { }); new { A = 1 }.ToString(); new int[1].ToString(); new Dictionary<int, int>().Clear(); new System.Timers.Timer(1); new string('a', 1); new DateTime(); new KeyValuePair<int, int>(); //~ CA1806
        _ = new R(); (o as string).Trim(); Action a1 = () => new R(); Action a2 = () => s.Trim(); Func<string> a3 = () => s.Trim(); a1(); a2(); a3(); //~ CA1806
        for (new R(); ; s.Trim()) { break; } //~ CA1806
    }
    public void Ex() => new R(); //~ CA1806
    public void Ex2(string s) => s.Trim(); //~ CA1806
    private static bool TryParse(string s, out int i) { i = 1; return true; }
    private static bool TryParseX(string s, out int i) { i = 1; return true; }
    private static bool TryGet(string s, out int i) { i = 1; return true; }
    private static bool TryParse2(int i) => true;
}
