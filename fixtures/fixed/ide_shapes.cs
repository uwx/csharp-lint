// rules: IDE0009 IDE0016 IDE0033 IDE0042 IDE0043 IDE0064 IDE0076 IDE0077 IDE0110 IDE0150 IDE0250 IDE0270 IDE0280 IDE0302 IDE0304 IDE0340 IDE0350 IDE0360 IDE0380 IDE0390 IDE2001 IDE2003 IDE2004 IDE2005 IDE2006
#nullable enable
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;

[assembly: SuppressMessage("a", "b", Scope = "type", Target = "~T:i1.Q9")]

namespace i1;
#nullable restore
#nullable enable

public class Q9
{
    private int _f;
    public int P { get; set; }
    public event Action? Ev;
    public int M() { return this._f + this.P + this.P; }
    public void Call() {
        this.M();
        Ev?.Invoke();
        Action a = this.Call;
        a(); }
    private string _s;
    public Q9(string s)
    {
        this._s = s ?? throw new ArgumentNullException(nameof(s));
    }
    public string S() => this._s;
}

public class Tup
{
    public int A((int x, int y) t) {
        var (a, b) = this.Get();
        Console.WriteLine(a + b);
        foreach (var (c, d) in new[] { (c: 1, d: 2) })
            {
                Console.WriteLine(c + d); }

        return t.x; }
    private (int a, int b) Get() => (1, 2);
    public int Unreach() {
        throw new Exception();
        return 1; }
    public string Fmt() => string.Format("{0} {1}", 1);
    public void Lam() {
        Action a = () => { Console.WriteLine(); };
        Func<int, int> f = x => { return x; };
        Func<int, int> g = (x) => { return x; };
        a();
        f(1);
        g(2); }
}

public struct Smut { public int A; public void Set() { this = new Smut(); } }
public struct Smut2 { public int A; public Smut2(int a) { this.A = a; } public void Set() { this = new Smut2(1); } }
public readonly struct Ro { private readonly int _a; public Ro(int a) { this._a = a; } public int A => this._a; }
public readonly struct Ro2 { public readonly int A() => 1; }

public class Expr
{
    public bool T(object o) => o is not null;
    public bool T2(string s) => s is not null;
    public bool T3(object o) { return !(o is null); }
    public void Coal(string? s) {
        var v = s as string ?? throw new Exception();
        
        Console.WriteLine(v);
        var w = this.Find() ?? throw new InvalidOperationException();
        
        Console.WriteLine(w);
        var u = this.Find() ?? "x";
        
        Console.WriteLine(u); }
    private string? Find() => null;
    public void As(object o) {
        if ((o as Expr) != null)
            { }

        if ((o as Expr)?.T(1) == true)
            { }

        var x = (o as Expr)!;
        Console.WriteLine(x); }
    public string Nm([CallerArgumentExpression(nameof(o))] string s = "", object? o = null) => s;
    public string Nm2(object o, [CallerArgumentExpression(nameof(o))] string s = "") => s;
    public void Col() {
        ImmutableArray<int> a = ImmutableArray.Create(1, 2);
        var b = ImmutableArray.CreateBuilder<int>();
        b.Add(1);
        ImmutableArray<int> c = b.ToImmutable();
        Span<int> s = [1, 2];
        List<int> l = new[] { 1 }.ToList();
        Console.WriteLine($"{a}{c}{l}{s.Length}"); }
    public void Stat() {
        new List<int>().ForEach(x => Console.WriteLine(x));
        new List<int>().Select(x => x + 1).ToList(); }
    public void Impl() {
        D1 d = (ref a) => { a = 1; };
        D2 e = (out a) => a = 1;
        D2 f = (out a) => { a = 1; };
        Console.WriteLine($"{d}{e}{f}"); }
    delegate void D1(ref int a); delegate void D2(out int a);
    public string Sup(string s) { return s!; }
    public string? Sup2(string? s) { return s!; }
    public void Uns() { Console.WriteLine(); }
    public Task NoAw() {
        Console.WriteLine();
        return Task.CompletedTask;
}
    public async Task<int> NoAw2() { return 1; }
    public void NameG() {
        Console.WriteLine(nameof(List<>));
        Console.WriteLine(typeof(List<int>).Name); }
    public void Disc() {
        switch (1) { case int: break; }

        object o = 1;
        if (o is int)
            { } }
}
public partial class Pt { public int Aa { get; set; } public int Bb { get; set; } }


public class Bl
{
    public void F(bool b) {
        if (b)
            Console.WriteLine(); }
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
