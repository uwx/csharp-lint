// rules: PossibleInvalidCastException RedundantTypeCheckInPattern
using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
namespace R5;

public class Casts
{
    private object _f; private static object Get() => 1; private static object Conv(object o) => o; private static void W(object o) => Console.WriteLine(o);
    public void A1(object o, bool b) { object x = "s"; W((Stream)x); } //~ PossibleInvalidCastException
    public void A2(object o, bool b) { object x = "s"; W((IComparable)x); }
    public void A3(object o, bool b) { object y = 1; if (b) y = "a"; W((int)y); }
    public void A4(object o, bool b) { object y = 1; if (b) y = "a"; W((long)y); } //~ PossibleInvalidCastException
    public void B1(object o, bool b) { if (o is string t) { W((int)o); W(t); } } //~ PossibleInvalidCastException
    public void B2(object o, bool b) { if (o is string) { W(1); } else { W((string)o); } } //~ PossibleInvalidCastException
    public void B3(object o, bool b) { if (o is not string) return; W((int)o); } //~ PossibleInvalidCastException
    public void B4(object o, bool b) { if (o is not string) return; W((IEnumerable)o); }
    public void B5(object o, bool b) { if (!(o is string)) return; W((Stream)o); } //~ PossibleInvalidCastException
    public void B6(object o, bool b) { if (o is string) return; W((string)o); } //~ PossibleInvalidCastException
    public void C1(object o, bool b) { switch (o) { case FileStream: W((MemoryStream)o); break; } } //~ PossibleInvalidCastException
    public void C2(object o, bool b) { object z = new MemoryStream(); W((FileStream)z); } //~ PossibleInvalidCastException
    public void C3(object o, bool b) { object z = new MemoryStream(); W((Stream)z); z = "a"; W((Stream)z); } //~ PossibleInvalidCastException
    public void C4(object o, bool b) { object n = null; W((string)n); }
    public void C5(object o, bool b) { object e = DayOfWeek.Friday; W((int)e); }
    public void C6(object o, bool b) { object e = DayOfWeek.Friday; W((DayOfWeek)e); }
    public void C7(object o, bool b) { object i = 1; W((short)i); } //~ PossibleInvalidCastException
    public void C8(object o, bool b) { object i = 1; W((int?)i); }
    public void C9(object o, bool b) { object i = 1; W((long?)i); } //~ PossibleInvalidCastException
    public void D1(object o, bool b) { object i = 1; W((IFormattable)i); }
    public void D2(object o, bool b) { object i = 1; W((ValueType)i); }
    public void D3(object o, bool b) { W((int)(object)"a"); }
    public void D4(object o, bool b) { W((string)(object)1); }
    public void D5(object o, bool b) { W((string)Get()); }
    public void D6(object o, bool b) { foreach (string q in new List<object> { 1 }) W(q); }
    public void D7(object o, bool b) { object i = 1; W((DayOfWeek)i); }
    public void E1(object o, bool b) { while (o is int) { W((string)o); } } //~ PossibleInvalidCastException
    public void E2(object o, bool b) { while (o is int) { o = "a"; W((string)o); } }
    public void E3(object o, bool b) { if (o is int && ((string)o).Length > 1) W(1); } //~ PossibleInvalidCastException
    public void E4(object o, bool b) { W(o is int ? (string)o : ""); } //~ PossibleInvalidCastException
    public void E5(object o, bool b) { if (o.GetType() == typeof(int)) W((string)o); }
    public void E6(object o, bool b) { var w = o as string; if (w != null) W((int)o); } //~ PossibleInvalidCastException
    public void E7(object o, bool b) { var w = o as string; if (w == null) W((string)o); } //~ PossibleInvalidCastException
    public void E8(object o, bool b) { if (o is int || b) W((string)o); }
    public void E9(object o, bool b) { if (o is int) { W(1); } W((string)o); }
    public void F1(object o, bool b) { if (o is IDisposable) W((string)o); } //~ PossibleInvalidCastException
    public void F2(object o, bool b) { if (o is IDisposable) W((Stream)o); }
    public void F3(object o, bool b) { if (o is Stream) W((IComparable)o); }
    public void F4(object o, bool b) { if (o is string) W((IDisposable)o); } //~ PossibleInvalidCastException
    public void F5(object o, bool b) { if (o is Stream) W((List<int>)o); } //~ PossibleInvalidCastException
    public void F6(object o, bool b) { if (o is int[]) W((string[])o); } //~ PossibleInvalidCastException
    public void F7(object o, bool b) { if (o is string[]) W((object[])o); }
    public void F8(object o, bool b) { if (o is Exception e) W((ArgumentException)o);  }
    public void F9(object o, bool b) { if (o is ArgumentException) W((Exception)o); }
    public void G1(object o, bool b) { if (o is List<int>) W((List<string>)o); } //~ PossibleInvalidCastException
    public void G2(object o, bool b) { if (o is int) W((int)o); }
    public void G3(object o, bool b) { if (o is int) W((long)o); } //~ PossibleInvalidCastException
    public void G4(object o, bool b) { if (_f is int) W((string)_f); } //~ PossibleInvalidCastException
    public void G5(object o, bool b) { if (this._f is int) W((string)_f); } //~ PossibleInvalidCastException
    public void G6(object o, bool b) { object q = o; if (o is int) W((string)q); }
    public void G7(object o, bool b) { var s = (string)o; W((int)o); W(s); } //~ PossibleInvalidCastException
    public void G8(object o, bool b) { object x = "s"; W(x as Stream); W(x is Stream); }
    public void G9(object o, bool b) { dynamic d = 1; W((string)d); } //~ PossibleInvalidCastException
    public void H1(object o, bool b) { if (o is int) W((Stream)Conv(o)); }
    public void H2(object o, bool b) { Func<string> f = () => (string)o; if (o is int) W(f()); }
    public void H3(object o, bool b) { if (o is int) { Action a = () => W((string)o); a(); } }
    public void H4(object o, bool b) { if (o is int) try { W((string)o); } catch (InvalidCastException) { } } //~ PossibleInvalidCastException
    public void H5(object o, bool b) { if (o == null) return; if (o is int) W(o as string); }
    public void H6(object o, bool b) { if (o is "a") W((int)o); } //~ PossibleInvalidCastException
    public void H7(object o, bool b) { if (o is 1) W((string)o); } //~ PossibleInvalidCastException
    public void H8(object o, bool b) { if (o is int or string) W((long)o); } //~ PossibleInvalidCastException
    public void H9(object o, bool b) { if (o is int or string) W((int)o); }
    public Casts(object f) { _f = f; }
}
public static class Commas { enum E1 { A, B, } public static int[] A = { 1, 2, }; public static int[] B = new[] { 1, 2, }; public static List<int> C = [1, 2,]; public static List<int> D = new() { 1, 2, }; public static int F(int a) => a switch { 1 => 2, _ => 3, }; public static bool G(string s) => s is { Length: 1, }; public static object H() => new { A = 1, B = 2, }; public static Casts I() => new Casts(1) { }; public static int[] J = {
        1, 2, }; public static Uri K = new("a") { }; public static int[] L = [
        1,
        2,
    ]; }
public class Ws
{   
    public int A;    // c   
   
    /* a   
     */  
    public string B = @"a   
b";   
	public int C;		// x
    public string D = "	"; //	y
#region a   
#endregion
}
public struct Ro { private int _a; public int A => _a; public int B { get => _a; } public int this[int i] => _a; public int C { get { return _a; } set => _a = value; } public void D() => Console.WriteLine(_a); public int E() { _a = 1; return 1; } public Ro(int a) { _a = a; } public event Action Ev { add { } remove { } } public int F { get; set; } public static int G() => 1; public int H() => 1; public readonly int I => 1; private int J() => _a; public override int GetHashCode() => 1; }
public class Disc { public static void A(Dictionary<int, int> d) { d.TryGetValue(1, out var _); d.TryGetValue(1, out int _); d.TryGetValue(1, out var x); var (_, b) = (1, 2); (var _, var c) = (1, 2); if (d.TryGetValue(1, out var _)) W(x + b + c); } static void W(int a) => Console.WriteLine(a); public static void B(Dictionary<int, int> d) { foreach (var (_, v) in d) W(v); (int, int) t = (1, 2); (int a, int e) = t; W(a + e); } }
public class Lams { static int S; int I; public void A(List<int> l) { int k = 1; l.ForEach(x => Console.WriteLine(x)); l.ForEach(x => S++); l.ForEach(x => I++); l.ForEach(x => { const int c = 1; W(c); }); l.ForEach(delegate(int x) { W(x); }); l.Select(x => l.Select(y => y + x)); Action a = () => Lf(); void Lf() { } a(); IQueryable<int> q = null; q.Select(x => x + 1); l.Select(async x => await Task.FromResult(x)); Func<int> f = () => k; f(); Func<int, Func<int, int>> n = x => y => x + y; n(1); W(nameof(k).Length); Func<string> g = () => nameof(k); g(); } static void W(int a) { } }
public static class Apps { public static void A(int n) { List<int> a = [1]; a.Add(2); a.Add(3); List<int> b = []; b.Add(1); List<int> c = [1]; W(c); c.Add(2); List<int> d = [1, 2]; d.AddRange(c); HashSet<int> e = [1]; e.Add(2); List<int> f = [1]; if (n > 1) f.Add(1); List<int> g = [1]; g.Insert(0, 1); List<int> h = [1]; h.Add(h.Count); List<int> i; i = [1]; i.Add(1); W(a); W(b); W(d); W(f); W(g); W(h); W(i); W([..e]); } static void W(List<int> a) { } }
public static class Tr { public static async Task<int> A() => await B(); static Task<int> B() => null; public static async Task C() { await D(); } static Task D() => null; public static async Task E() => await D(); public static async Task F() { await D().ConfigureAwait(false); } public static async Task<int> G() => await B().ConfigureAwait(false); public static async Task<object> H() => await B(); public static async Task I() { try { await D(); } catch { } } public static async Task J() { using var m = new MemoryStream(); await D(); } public static async void K() => await D(); public static async ValueTask L() => await D(); public static async Task<int> M(int a) { if (a > 1) return await B(); return await B(); } public static async Task N() { W(1); await D(); } static void W(int a) { } public static async Task<int> O() { return 1 + await B(); } public static async Task<int> P(int a) { return a > 1 ? await B() : await B(); } }
public static class Thi { public static void A(string s, string t) { if (string.IsNullOrWhiteSpace(s)) throw new ArgumentException("a"); if (string.IsNullOrEmpty(s)) throw new ArgumentException("a", "zz"); if (string.IsNullOrWhiteSpace(t)) { throw new ArgumentException("m", nameof(t)); } if (string.IsNullOrEmpty(t)) throw new ArgumentNullException(nameof(t)); if (s == null) throw new ArgumentNullException(nameof(s)); if (t is null) throw new ArgumentNullException(nameof(t), "x"); if (string.IsNullOrEmpty(t)) throw new ArgumentException(nameof(t)); var l = s + t; if (string.IsNullOrEmpty(l)) throw new ArgumentException("m", nameof(l)); } }
public class Dp { public int X { get; set; } public int Y { get; set; } public void Deconstruct(out int x, out int y) { x = X; y = Y; } public static bool A(Dp p) => p is { Y: 1, X: 2 }; public static bool B(Dp p) => p is Dp { X: 1, Y: 2 }; public static bool C(Dp p) => p is { X: 1, Y: 2 } q && q.X > 1; public static int D(Dp p) => p switch { { X: 1, Y: 2 } => 1, _ => 2 }; public static bool E(Rc r) => r is { A: 1, B: 2 }; public static bool F((int a, int b) t) => t is { a: 1, b: 2 }; } public record Rc(int A, int B); //~ RedundantTypeCheckInPattern
public class Pc(int a, string b) { private readonly int _x = a; public string F() => b; public Pc() : this(1, "") { } public int G() => _x; public int H => a; } public record Pr(int A) { public int F() => A; } public struct Ps(int a) { public int F() => a; }
public class Seals { private class A { } private abstract class B { } private sealed class C { } private static class D { } private class E { public virtual void F() { } } private record R; protected class G { } private class H { } private class I : H { } void Use() { Console.WriteLine($"{new A()}{new C()}{new E()}{new R()}{new G()}{new I()}"); } } public class Pub1 { private Pub1() { } } internal class Int1 { }
public static class Def { public static void A(int a = default(int), string s = default(string), DateTime d = default(DateTime)) { int b = default(int); W(default(int)); b = default(int); var c = default(int); Console.WriteLine(a + s + d + b + c); } static int R() { return default(int); } static int R2() => default(int); static void W(int a) { } static int F = default(int); }
