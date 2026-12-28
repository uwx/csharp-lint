#nullable enable
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;

[assembly: SuppressMessage("a", "b", Scope = "member", Target = "~M:Nope.X")]
[assembly: SuppressMessage("a", "b", Scope = "type", Target = "i1.Q9")]
[assembly: SuppressMessage("a", "b", Scope = "bogus", Target = "~T:i1.Q9")]

namespace i1;
#nullable restore
#nullable enable

public class Q9
{
    private int _f;
    public int P { get; set; }
    public event Action? Ev;
    public int M() { return _f + P + this.P; }
    public void Call() { M(); Ev?.Invoke(); Action a = Call; a(); }
    private string _s;
    public Q9(string s)
    {
        if (s == null) throw new ArgumentNullException(nameof(s));
        _s = s;
    }
    public string S() => _s;
}

public class Tup
{
    public int A((int x, int y) t) { var p = Get(); Console.WriteLine(p.a + p.b); foreach (var q in new[] { (c: 1, d: 2) }) { Console.WriteLine(q.c + q.d); } return t.Item1; }
    private (int a, int b) Get() => (1, 2);
    public int Unreach() { throw new Exception(); return 1; }
    public string Fmt() => string.Format("{0} {1}", 1);
    public void Lam() { Action a = () => { Console.WriteLine(); }; Func<int, int> f = x => { return x; }; Func<int, int> g = (x) => { return x; }; a(); f(1); g(2); }
}

public struct Smut { public int A; public void Set() { this = new Smut(); } }
public struct Smut2 { public readonly int A; public Smut2(int a) { A = a; } public void Set() { this = new Smut2(1); } }
public struct Ro { private readonly int _a; public Ro(int a) { _a = a; } public int A => _a; }
public readonly struct Ro2 { public readonly int A() => 1; }

public class Expr
{
    public bool T(object o) => o is object;
    public bool T2(string s) => s is string;
    public bool T3(object o) { return !(o is null); }
    public void Coal(string? s) { var v = s as string; if (v == null) throw new Exception(); Console.WriteLine(v); var w = Find(); if (w is null) { throw new InvalidOperationException(); } Console.WriteLine(w); var u = Find(); if (u is null) { u = "x"; } Console.WriteLine(u); }
    private string? Find() => null;
    public void As(object o) { if ((o as Expr) != null) { } if ((o as Expr)?.T(1) == true) { } var x = (o as Expr)!; Console.WriteLine(x); }
    public string Nm([CallerArgumentExpression("o")] string s = "", object? o = null) => s;
    public string Nm2(object o, [CallerArgumentExpression("o")] string s = "") => s;
    public void Col() { ImmutableArray<int> a = ImmutableArray.Create(1, 2); var b = ImmutableArray.CreateBuilder<int>(); b.Add(1); ImmutableArray<int> c = b.ToImmutable(); Span<int> s = stackalloc int[] { 1, 2 }; List<int> l = new[] { 1 }.ToList(); Console.WriteLine($"{a}{c}{l}{s.Length}"); }
    public void Stat() { new List<int>().ForEach(x => Console.WriteLine(x)); new List<int>().Select(x => x + 1).ToList(); }
    public void Impl() { D1 d = (ref int a) => { a = 1; }; D2 e = (out int a) => a = 1; D2 f = (out int a) => { a = 1; }; Console.WriteLine($"{d}{e}{f}"); }
    delegate void D1(ref int a); delegate void D2(out int a);
    public string Sup(string s) { return s!; }
    public string? Sup2(string? s) { return s!; }
    public unsafe void Uns() { Console.WriteLine(); }
    public async Task NoAw() { Console.WriteLine(); }
    public async Task<int> NoAw2() { return 1; }
    public void NameG() { Console.WriteLine(nameof(List<int>)); Console.WriteLine(typeof(List<int>).Name); }
    public void Disc() { switch (1) { case int _: break; } object o = 1; if (o is int _) { } }
}
public partial class Pt { public int Aa { get; set { field = value; } } public int Bb { get { return field; } set { field = value; } } }


public class Bl
{
    public void F(bool b) { if (b) Console.WriteLine(); }
    public void G(bool b)
    {
        if (b)
        {
            Console.WriteLine();

        }
        Console.WriteLine();

    }
    public Bl() :

        base()
    {
    }
    public int H(bool b) => b ?

        1 :

        2;
    public int I() =>

        1;
    public int  Ws( int a ){return a+1 ;}
}
