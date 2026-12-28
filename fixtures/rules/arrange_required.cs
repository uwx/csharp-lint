// rules: StringCompareIsCultureSpecific.1 StringIndexOfIsCultureSpecific.1
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
namespace R2;

public class Args { public static void F(int a, string b, Action c, bool d, object e) { } public static void U(int q, string w) { F(1, "a", () => { }, true, null); F(q, w, U0, q > 1, w); F(a: q, b: w, c: U0, d: q > 1, e: w); F(q + 1, w.Trim(), delegate { }, !(q > 1), new object()); Console.WriteLine("a"); Math.Max(1, 2); F(1, b: "a", c: null, d: false, e: 1); } static void U0() { } }
public class Braces
{
    public unsafe void A(bool b, int[] a, object o, IDisposable x)
    {
        if (b) Console.WriteLine(); else Console.WriteLine();
        if (b) Console.WriteLine(); else if (!b) Console.WriteLine();
        for (var i = 0; i < 2; i++) Console.WriteLine();
        foreach (var i in a) Console.WriteLine(i);
        while (b) Console.WriteLine();
        do Console.WriteLine(); while (b);
        using (x) Console.WriteLine();
        lock (o) Console.WriteLine();
        fixed (int* p = a) Console.WriteLine();
        if (b) { Console.WriteLine(); }
    }
}
public class Bodies { private int _f; public Bodies() { _f = 1; } ~Bodies() { _f = 2; } public int M() { return _f; } public void V() { Console.WriteLine(); } public static Bodies operator +(Bodies a, Bodies b) { return a; } public void L() { int Loc() { return 1; } void Loc2() { Console.WriteLine(); } Loc(); Loc2(); } public int Two() { var a = 1; return a; } }
public class Strs { public string A = ""; public string B = string.Empty; public void F(string s = "") { if (s == "") Console.WriteLine(String.Empty); } }
public class Seal { public int X; } public class SealB { } public class SealD : SealB { } internal class SealI { public virtual void F() { } } internal class SealJ { } public class Holder1 { private class In { } private class In2 : In { } object o = new In2(); }
public static class Gen { public static bool A<T>(T t) => t == null; public static bool B<T>(T t) where T : class => t == null; public static bool C<T>(T t) => t is null; public static bool D<T>(T t) => t != null; }
public static class Lam { public static void A(int k) { Func<int, int> f = x => x + 1; Func<int, int> g = x => x + k; Action h = static () => { }; int Lo(int a) { return a; } int Lk() { return k; } Console.WriteLine($"{f(1)}{g(1)}{Lo(1)}{Lk()}"); h(); Enumerable.Range(1, 2).Select(x => x + 1).ToList(); } }
public static class Task1 { public static async Task<int> A() { return await B(); } public static Task<int> B() => Task.FromResult(1); public static async Task C() => await B(); public static async Task D() { await using (var s = new MemoryStream()) { } await B().ConfigureAwait(false); await B(); await foreach (var x in E()) { } } static async IAsyncEnumerable<int> E() { yield return 1; await Task.Yield(); } }
public static class Enu { public static void A(List<int> l) { foreach (var x in l) Console.WriteLine(x); } public static int B(int[] l) => l.Sum(); private static List<int> C() { return new List<int>(); } public static void D() { foreach (var x in C()) Console.WriteLine(x); } public static void F(MemoryStream s) { s.WriteByte(1); s.Flush(); } public static int G(List<int> l) => l.Count; }
public class SBase { public SBase(MemoryStream s) { s.WriteByte(1); } }
public struct St { private int _a; public int G() { return _a; } public int P { get { return _a; } set { _a = value; } } public readonly int H() => _a; public override string ToString() => $"{_a}"; }
public static class Sw { public static int A(DayOfWeek d) { switch (d) { case DayOfWeek.Friday: case DayOfWeek.Monday: default: return 1; case DayOfWeek.Sunday: return 2; } } public static void B(int x) { switch (x) { case 1: { Console.WriteLine(); break; } case 2: Console.WriteLine(); break; } } public static int C(int x) { Console.WriteLine(); return x; } public static void D(int x) { if (x > 1) { Console.WriteLine(); return; } Console.WriteLine(); } }
public static class Thr { public static void A(string s, int n) { if (s == null) throw new ArgumentNullException(nameof(s)); if (n < 0) throw new ArgumentOutOfRangeException(nameof(n)); if (string.IsNullOrEmpty(s)) throw new ArgumentException("x", nameof(s)); throw new ArgumentException("value s is wrong", "s"); } public static void B(string s) { ArgumentNullException.ThrowIfNull(s); Console.WriteLine("The s and Thr"); } }
public class PosD { public int X { get; set; } public int Y { get; set; } public void Deconstruct(out int x, out int y) { x = X; y = Y; } public static bool A(PosD p) => p is { X: 1, Y: 2 }; public static bool B(PosD p) => p is { X: 1 }; }
public class Prim(int a) { public int F() => a; } public class Prim2(int a) { public int B { get; } = a; }
public static class Asg { public static void A() { int a, b; a = b = 1; if ((a = b) > 0) Console.WriteLine(); while ((a = Console.Read()) != -1) Console.WriteLine(); Console.WriteLine(a + b); } }
public static class Trail   { public static void A()	{ Console.WriteLine(); }   
	public static void Tabbed() { }
}
/// <summary>x</summary>
public class Docd { /// <summary>Y</summary>
 public virtual void V() { } public void NoDoc() { } internal void NoDoc2() { } } public class Docd2 : Docd { public override void V() { } } internal class NoDocC { private void F() { } }
public static class Acc { public static int P { set { Console.WriteLine(value); } get { return 1; } } [Obsolete] [CLSCompliant(false)] public static void Two() { } [Obsolete, CLSCompliant(false)] public static void One() { } public static int[] T = { 1, 2, }; public static int[] T2 = { 1, 2 }; public static void Dv(int a = default(int)) { int b = default; int c = default(int); (int x, int y) = (1, 2); var (z, w) = (1, 2); var u = new int[] { 1 }; Call(new int[] { 1, 2 }); string.Compare("a", "b"); "a".IndexOf("b"); "a".StartsWith("b"); foreach (var (k, _) in new Dictionary<int, int>()) { } int.TryParse("1", out var _); int.TryParse("1", out _); int.TryParse("1", out int _); Console.WriteLine(a + b + c + x + y + z + w + u.Length); } static void Call(params int[] a) { } } //~ StringCompareIsCultureSpecific.1 StringIndexOfIsCultureSpecific.1
public static class Cplx { public static int F(int a) { if (a == 1) return 1; if (a == 2) return 1; if (a == 3) return 1; if (a == 4) return 1; if (a == 5) return 1; if (a == 6) return 1; if (a == 7) return 1; if (a == 8) return 1; if (a == 9) return 1; if (a == 10) return 1; if (a == 11) return 1; if (a == 12) return 1; if (a == 13) return 1; if (a == 14) return 1; if (a == 15) return 1; if (a == 16) return 1; if (a == 17) return 1; if (a == 18) return 1; if (a == 19) return 1; if (a == 20) return 1; if (a == 21) return 1; if (a == 22) return 1; return 2; } }
public class NeverRaised { public event EventHandler E1; public event EventHandler E2; public void R() { E2?.Invoke(this, EventArgs.Empty); } }
public static class Cst { public static void A(List<object> l, IEnumerable<object> e) { var a = (IEnumerable<int>)e.Cast<int>(); int? n = (int?)null; var b = true ? (int?)1 : null; Console.WriteLine($"{a}{n}{b}{l}"); } public static bool B(object o) => o is { }; public static bool C(object o) => o is { } x && x != null; public static List<int> D() { var l = new List<int> { 1 }; l.Add(2); List<int> m = [1]; m.Add(3); m.AddRange([4, 5]); Console.WriteLine(l.Count); return m; } public static int Or(int a, int b, int c) => a + b * c - (a << 1 + 1); public static bool Ab(bool a, bool b, bool c) => a || b && c; }
