// rules: CA1010 CA1514 CA1708 CA1806 CA2009 CA2011 CA2013 CA2015 CA2244 CA2250
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Buffers;
using System.Collections;
using System.Collections.Immutable;

namespace ca7;

// CA1010
public class C1 : IEnumerable { public IEnumerator GetEnumerator() => null; } //~ CA1010
public class C2 : ICollection { public void CopyTo(Array a, int i) { } public int Count => 0; public bool IsSynchronized => false; public object SyncRoot => 1; public IEnumerator GetEnumerator() => null; } //~ CA1010
public class C3 : ArrayList { } //~ CA1010
public class C4 : C2 { } //~ CA1010
public class C5 : C2, IEnumerable<int> { IEnumerator<int> IEnumerable<int>.GetEnumerator() => null; } //~ CA1010
internal class C6 : IEnumerable { public IEnumerator GetEnumerator() => null; }
public interface I7 : IEnumerable { } //~ CA1010
public struct S8 : IEnumerable { public IEnumerator GetEnumerator() => null; } //~ CA1010
public class C9 : List<int> { }
public abstract class C10 : CollectionBase { } //~ CA1010
public class C11 : Hashtable { } //~ CA1010

// CA1708
public class N1 { public int Foo; public int foo; } //~ CA1708
public class N2 { public int Foo { get; set; } public void foo() { } } //~ CA1708
public class N3 { public int Foo; internal int foo; } //~ CA1708
public class N4 { public void Foo() { } public void Foo(int i) { } }
public class N5 { public int Foo; protected int foo; } //~ CA1708
public class N6 { public void M(int Aa, int aa) { } } //~ CA1708
public class N7 { public int Foo; } public class n7 { public int Foo; }
public class N8 { public class Foo { } public class foo { } } //~ CA1708
public class N9 : N1b { public int bar; } public class N1b { public int Bar; }
public enum N10 { Aa, aa } //~ CA1708
public interface N11 { void Foo(); void foo(); } //~ CA1708
internal class N12 { public int Foo; public int foo; }

// CA2011
public class S1
{
    private int _f;
    public int A { get => 1; set { A = value; } } //~ CA2011
    public int B { get => 1; set { this.B = value; } } //~ CA2011
    public int C { get => 1; set => C = value; } //~ CA2011
    public int D { get => _f; set { _f = value; } }
    public int E { get => 1; set { new S1().E = value; } }
    public int F { get { F = 1; return 1; } set { } }
    public int G { get => 1; set { Action a = () => G = value; a(); } } //~ CA2011
    public int H { get => 1; set { if (value > 1) H = 1; } } //~ CA2011
    public int I { get => 1; set { I += value; } }
    public int J { get => 1; set { J++; } }
    public static int K { get => 1; set { K = value; } }
    public int this[int i] { get => 1; set { this[i] = value; } } //~ CA2011
    public int L { get => 1; init { L = value; } } //~ CA2011
    public int M { get => 1; set { var x = new S1 { M = value }; } }
}

// CA2015
public class M1 : MemoryManager<int> { public override Span<int> GetSpan() => default; public override MemoryHandle Pin(int i = 0) => default; public override void Unpin() { } protected override void Dispose(bool b) { } ~M1() { } } //~ CA2015
public class M2 : M1 { ~M2() { } } //~ CA2015
public class M3 { ~M3() { } }
public abstract class M4<T> : MemoryManager<T> { ~M4() { Dispose(false); } } //~ CA2015

public class U
{
    // CA2009 / CA1806
    public void Im(ImmutableArray<int> a, ImmutableList<int> l, ImmutableDictionary<int, int> d, ImmutableHashSet<int> h, IEnumerable<int> e, ImmutableSortedSet<int> ss, IImmutableList<int> il)
    {
        _ = a.ToImmutableArray(); _ = 1; //~ CA2009
        _ = l.ToImmutableList(); //~ CA2009
        _ = d.ToImmutableDictionary(); //~ CA2009
        _ = h.ToImmutableHashSet(); //~ CA2009
        _ = e.ToImmutableArray();
        _ = a.ToImmutableList();
        _ = ss.ToImmutableSortedSet(); //~ CA2009
        _ = h.ToImmutableHashSet(EqualityComparer<int>.Default);
        _ = ImmutableArray.ToImmutableArray(a); //~ CA2009
        _ = il.ToImmutableList();
        _ = l.ToImmutableList<int>(); //~ CA2009
        _ = d.ToImmutableDictionary(x => x.Key);
    }
    public void Ig(string s, int i, object o, List<int> l, DateTime t)
    {
        s.Trim(); //~ CA1806
        s.ToUpper(); //~ CA1806
        s.Contains("a");
        s.IndexOf('a');
        s.Split(','); //~ CA1806
        s.ToString();
        s.StartsWith("a");
        string.Concat(s, "a"); //~ CA1806
        string.Format("a", s); //~ CA1806
        string.IsNullOrEmpty(s);
        i.ToString();
        new U(); //~ CA1806
        new object(); //~ CA1806
        int.TryParse(s, out var x); //~ CA1806
        int.Parse(s);
        l.Where(y => y > 1); //~ CA1806
        l.Select(y => y); //~ CA1806
        l.ToList(); //~ CA1806
        l.Count(); //~ CA1806
        t.AddDays(1);
        s.Clone(); //~ CA1806
        s.CompareTo("a");
        s?.Trim();
        _ = s.Trim();
        o.GetHashCode();
        s.Equals("a");
        string.Join(",", l); //~ CA1806
        s.CopyTo(0, new char[1], 0, 1);
        Enum.TryParse<DayOfWeek>(s, out var dw); //~ CA1806
        Math.Abs(i);
        s.AsSpan();
        (s.Trim()).ToString();
        s.Normalize(); //~ CA1806
        s.GetEnumerator();
        s.ToCharArray();
        string.Intern(s);
    }
    // CA1514
    public void Sub(string s, int n, string q, Span<int> sp, ReadOnlySpan<char> ro, Memory<int> me, U u)
    {
        _ = s.Substring(0, s.Length); //~ CA1514
        _ = s.Substring(n, s.Length - n); //~ CA1514
        _ = s.Substring(n, s.Length - 2);
        _ = s.Substring(2, q.Length - 2);
        _ = s.Substring(n + 1, s.Length - n - 1); //~ CA1514
        _ = s.Substring(n + 1, s.Length - (n + 1)); //~ CA1514
        _ = sp.Slice(n, sp.Length - n); //~ CA1514
        _ = sp.Slice(0, sp.Length); //~ CA1514
        _ = ro.Slice(2, ro.Length - 2); //~ CA1514
        _ = me.Slice(2, me.Length - 2); //~ CA1514
        _ = u.P.Substring(2, u.P.Length - 2);
        _ = u.Get().Substring(2, u.Get().Length - 2);
        _ = s.Substring(length: s.Length - 2, startIndex: 2); //~ CA1514
        _ = s.Substring(0, (s.Length)); //~ CA1514
        _ = s.Remove(2, s.Length - 2);
        _ = s.AsSpan(2, s.Length - 2);
        _ = s?.Substring(2, s.Length - 2);
        _ = "abc".Substring(1, "abc".Length - 1); //~ CA1514
    }
    public string P => ""; public string Get() => "";
    // CA2013
    public void Ref<T, TS, TC>(T t, TS ts, TC tc, int i, int? ni, object o, DayOfWeek e, (int, int) tu) where TS : struct where TC : class
    {
        _ = ReferenceEquals(i, o); //~ CA2013
        _ = object.ReferenceEquals(ni, null); //~ CA2013
        _ = ReferenceEquals(t, null);
        _ = ReferenceEquals(ts, null); //~ CA2013
        _ = ReferenceEquals(tc, null);
        _ = ReferenceEquals(e, o); //~ CA2013
        _ = ReferenceEquals(tu, o); //~ CA2013
        _ = ReferenceEquals((object)i, o); //~ CA2013
        _ = ReferenceEquals(objB: i, objA: o); //~ CA2013
        _ = ReferenceEquals(null, null);
        _ = ReferenceEquals(default(int), 1); //~ CA2013
    }
    // CA2244
    private int fld; private static int sfld; private const int K = 1;
    public void Init(int v, string sv)
    {
        _ = new Dictionary<int, int> { [1] = 2, [1] = 3, [1] = 4 }; //~ CA2244
        _ = new Dictionary<string, int> { ["a"] = 2, ["A"] = 3, ["a"] = 4 }; //~ CA2244
        _ = new Dictionary<int, int> { [v] = 2, [v] = 3 };
        _ = new Dictionary<int, int> { [K] = 2, [1] = 3 }; //~ CA2244
        _ = new Dictionary<int, int> { [v + 1] = 2, [v + 1] = 3 };
        _ = new Dictionary<DayOfWeek, int> { [DayOfWeek.Friday] = 2, [DayOfWeek.Friday] = 3 }; //~ CA2244
        _ = new Dictionary<int, int> { [fld] = 2, [fld] = 3 };
        _ = new Dictionary<int, int> { [Next()] = 2, [Next()] = 3 };
        _ = new Dictionary<object, int> { [1] = 2, [1L] = 3 };
        _ = new Dictionary<object, int> { ["1"] = 2, [1] = 3 };
        _ = new Dictionary<char, int> { ['a'] = 2, ['a'] = 3 }; //~ CA2244
        _ = new Dictionary<bool, int> { [true] = 2, [true] = 3 }; //~ CA2244
        _ = new Two { [1, 2] = 1, [1, 3] = 2 };
        _ = new Two { [1, 2] = 1, [1, 2] = 2 }; //~ CA2244
        _ = new List<int[]> { new[] { 1 } };
        _ = new Dictionary<int, int> { { 1, 2 }, { 1, 2 } };
        _ = new Dictionary<double, int> { [1.0] = 2, [1.0] = 3 }; //~ CA2244
        _ = new Dictionary<int, int> { [sfld] = 2, [sfld] = 3 };
        _ = new Hold { D = { [1] = 2, [1] = 3 } };
    }
    private static int Next() => sfld++;
    // CA2250
    public void Can(CancellationToken ct, CancellationTokenSource cts)
    {
        if (ct.IsCancellationRequested) throw new OperationCanceledException(ct); //~ CA2250
        if (ct.IsCancellationRequested) { throw new OperationCanceledException(); } //~ CA2250
        if (ct.IsCancellationRequested) throw new OperationCanceledException("m");
        if (ct.IsCancellationRequested) throw new OperationCanceledException("m", ct);
        if (ct.IsCancellationRequested) throw new TaskCanceledException();
        if (ct.IsCancellationRequested) { Console.WriteLine(); throw new OperationCanceledException(); }
        if (ct.IsCancellationRequested) throw new OperationCanceledException(ct); else Console.WriteLine(); //~ CA2250
        if (!ct.IsCancellationRequested) Console.WriteLine(); else throw new OperationCanceledException(ct); //~ CA2250
        if (!ct.IsCancellationRequested) throw new OperationCanceledException(ct);
        if (cts.IsCancellationRequested) throw new OperationCanceledException();
        if (cts.Token.IsCancellationRequested) throw new OperationCanceledException(); //~ CA2250
        if (ct.IsCancellationRequested && fld > 1) throw new OperationCanceledException();
        if ((ct.IsCancellationRequested)) throw new OperationCanceledException(); //~ CA2250
        if (ct.IsCancellationRequested == true) throw new OperationCanceledException();
        while (ct.IsCancellationRequested) throw new OperationCanceledException();
        if (ct.IsCancellationRequested) throw new OperationCanceledException(new CancellationToken()); //~ CA2250
    }
}
public class Two { public int this[int a, int b] { get => 1; set { } } }
public class Hold { public Dictionary<int, int> D { get; } = new(); }
