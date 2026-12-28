// rules: IDE0016 IDE0033 IDE0043 IDE0064 IDE0080 IDE0110 IDE0150 IDE0250 IDE0260 IDE0270 IDE0280 IDE0302 IDE0340 IDE0350 IDE0360 IDE0380 IDE0390 IDE2003
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;

namespace i2;
#nullable disable
public enum Zz { A }
#nullable enable

public class Q9
{
    private string _s;
    private readonly string _t;
    public string? Pp { get; set; }
    public Q9(string s, string t, object o, string u)
    {
        if (s is null) throw new ArgumentNullException(nameof(s));
        if (t == null) { throw new ArgumentNullException(nameof(t)); } //~ IDE0016 IDE2003
        if (u == null) throw new ArgumentException("x"); //~ IDE0016
        _s = s;
        _t = t;
        Pp = u;
        if (o == null) throw new ArgumentNullException(nameof(o));
        Console.WriteLine(o);
    }
    public void Ma(string s) { if (s == null) throw new ArgumentNullException(nameof(s)); Console.WriteLine(s); _s = s; }
    public void Mb(string s) { if (s == null) throw new ArgumentNullException(nameof(s)); string z = s; Console.WriteLine(z); }
    public void Mc(string s, int n) { if (s == null) throw new ArgumentNullException(nameof(s)); Console.WriteLine(n); _s = s; } //~ IDE0016
    public string S() => _s + _t;
}

public class Tup
{
    private (int a, int b) Get() => (1, 2); private (int, int) Get2() => (1, 2); private (int a, int b) _g;
    public void A() { (int a, int b) p = Get(); Console.WriteLine(p.a); var q = Get2(); Console.WriteLine(q.Item1); var r = Get(); Console.WriteLine(r); var s = Get(); s.a = 1; Console.WriteLine(s.a); var t = _g; Console.WriteLine(t.a + t.b); int a = 1; var u = Get(); Console.WriteLine(u.a + a); foreach ((int a, int b) v in new[] { Get() }) { Console.WriteLine(v.a); } }
    public int B((int x, int y, int) t) => t.Item1 + t.Item3 + t.x; //~ IDE0033
    public string C(object[] o) { Console.WriteLine("{0} {2}", 1, 2); Console.Write("{1}", "a"); string.Format("{0", 1); string.Format("{0}{1}{2}", o); string.Format("{}", 1); return string.Format(null, "{0}{1}", 1); } //~ IDE0043
    public void D() { Action a = () => { Console.WriteLine(); }; Func<int, int> f = x => { return x; }; Action<int> g = delegate(int x) { Console.WriteLine(x); }; Action h = () => { a(); }; Func<int> i = () => { throw new Exception(); }; Action<int> j = x => { }; Action k = () => { if (true) { } }; Func<Task> l = async () => { await Task.Yield(); }; Action m = () => { Console.WriteLine(); Console.WriteLine(); }; Action n = static () => { }; Enumerable.Range(1, 2).Select(x => x + 1).ToList(); h(); f(1); g(1); i(); j(1); k(); l(); m(); n(); }
    public void E(object o, string s) { var a = o! is string; var b = s! is null; var c = (o! as string); var d = s!.Length; var e = !(o is string)!; Console.WriteLine($"{a}{b}{c}{d}{e}"); } //~ IDE0080
}

public struct Sa { public readonly int A; public int B; public void Set() { this = default; } } public struct Sb { public readonly int A; public Sb(int a) { this = default; A = a; } } public struct Sc { public int A; public void Set() { this = default; } } //~ IDE0064
public struct Ra { public int A { get; } public Ra(int a) { A = a; } } public struct Rb { public int A { get; init; } } public struct Rc { } public struct Rd { public const int X = 1; public int F() => 1; } public struct Re { private readonly int _a; public int B { get => _a; set { } } } public struct Rf { public static int S; public readonly int Z; } public struct Rg(int a) { public int B => a; } public partial struct Rh { public readonly int Z; } public ref struct Ri { public readonly int Z; } public record struct Rj(int A); public struct Rk { public readonly int A; public void S() { this = default; } } public struct Rl { public int A { get; private set; } } public struct Rm { public readonly int A; public event Action? E; } internal struct Rn { internal readonly int A; } //~ IDE0064 IDE0250

public class Expr
{
    public int Val { get; set; } public Expr? Next { get; set; }
    public void T(object o, string s, int n, int? q, List<int> l) { var a = !(o is object); var b = o is not object; var c = n is int; var d = q is int; var e = s is string t; var f = o is object p; var g = l is IEnumerable<int>; var h = l is List<int>; if (o is object && n > 1) { } var i = q is object; Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{h}{i}"); } //~ IDE0150
    public void As(object o) { if ((o as Expr)?.Val == 1) { } if ((o as Expr)?.Val > 1) { } if ((o as Expr)?.Next != null) { } if ((o as Expr)?.Next is null) { } if ((o as Expr)?.Next?.Val == 1) { } if ((o as Expr) == null) { } if ((o as Expr)?.Val is 1) { } } //~ IDE0260
    private string? Find() => null;
    public void Co(string? z) { var a = Find(); if (a == null) return; var b = Find(); if (b == null) { b = "x"; } else { } string? c = Find(); if (c == null) { c = "q"; } var d = Find(); if (d == null) { Console.WriteLine(); throw new Exception(); } var e = Find(); Console.WriteLine(); if (e == null) throw new Exception(); if (z == null) z = "a"; var f = Find() ?? "a"; if (f == null) throw new Exception(); int? g = Nn(); if (g == null) throw new Exception(); var h = (string)Oo(); if (h == null) throw new Exception(); a = Find(); if (a is null) a = "y"; Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{h}{z}"); } //~ IDE0270
    private int? Nn() => 1; private object Oo() => 1;
    public string N1([CallerArgumentExpression("o")] string s = "", object? o = null) => s; [return: NotNullIfNotNull("a")] public string? N2(string? a) => a; public void N3([NotNullIfNotNull("b")] out string? a, string? b) => a = b; [return: NotNullIfNotNull("zz")] public string? N4(string? a) => a; //~ IDE0280
    public void Co2() { ReadOnlySpan<int> a = stackalloc int[] { 1 }; Span<int> b = stackalloc[] { 1, 2 }; Span<int> c = stackalloc int[2]; Span<int> d = stackalloc int[2] { 1, 2 }; F2(stackalloc int[] { 1 }); Console.WriteLine($"{a.Length}{b.Length}{c.Length}{d.Length}"); } void F2(Span<int> a) { } //~ IDE0302
    public void Ub(List<int> l) { Console.WriteLine(nameof(Dictionary<int, string>)); Console.WriteLine(nameof(List<int>.Count)); Console.WriteLine(nameof(List<>)); Console.WriteLine(nameof(Dictionary<int, List<string>>.Add)); } //~ IDE0340
    delegate void D1(ref int a); delegate void D2(int a, string b); public void Im() { D2 a = (int x, string y) => { }; D2 b = (int x, string _) => { }; D1 c = (ref int x) => x = 1; Action<int> d = (int x) => { }; var e = (int x) => x; D1 f = delegate(ref int x) { }; Func<int, int> g = (int x) => x; Func<int, int> h = int (int x) => x; T2((int x) => x); a(1, ""); b(1, ""); d(1); e(1); g(1); h(1); int v = 1; c(ref v); f(ref v); } void T2<T>(Func<int, T> f) { } //~ IDE0350
    public int Pa { get { return field; } set; } public int Pb { get => field; set => field = value; } public int Pc { get; set => field = value; } public int Pd { get => field; set { Console.WriteLine(); field = value; } } public int Pe { get; private set { field = value; } } public int Pf { get => field; } //~ IDE0360
    public unsafe int U1() { int* p = null; return *p; } public unsafe void U2(int* p) { } public unsafe struct U3 { public int A; } public unsafe class U4 { public void F() { } } public void U5() { unsafe { Console.WriteLine(); } } public void U6() { unsafe { int* p = null; } } public unsafe delegate void U7(int a); //~ IDE0380
    public async Task A1() { await Task.Yield(); } public async Task A2() { } public async void A3() { } public async Task<int> A4() => 1; public async Task A5() => Console.WriteLine(); public virtual async Task A6() { } public async ValueTask A7() { } public async ValueTask<int> A8() { if (Pa > 1) return 1; return 2; } public void A9() { Func<Task> f = async () => { }; Func<Task<int>> g = async () => 1; async Task Lo() { } f(); g(); Lo(); } public async IAsyncEnumerable<int> Aa() { yield return 1; } public async Task Ab() { throw new Exception(); } //~ IDE0390
    public void Di(object o) { switch (o) { case string _: break; case int _ when true: break; } if (o is string _ && true) { } var a = o switch { int _ => 1, string _ => 2, _ => 3 }; Console.WriteLine(a); int.TryParse("1", out _); if (o is (string _)) { } if (o is List<int> { Count: int _ }) { } if (o is not string _) { } } //~ IDE0110
    public string Su(string s, string? n, List<string> l) { var a = s!; var b = n!; var c = l[0]!.Length; Console.WriteLine(a! + b + c); return n!; }
}
