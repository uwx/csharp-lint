#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;

class B6 { public virtual void M(int a = 1) { Console.WriteLine(a); } }
class D6 : B6 { public override void M(int a = 1) { base.M(); Console.WriteLine(a); } }
class B6p { public virtual void MP(params int[] a) { Console.WriteLine(a.Length); } }
class D6p : B6p { public override void MP(params int[] a) { Console.WriteLine(a.Length); } }
interface I6p { void M(params int[] a); }
class C6p : I6p { public void M(params int[] a) { Console.WriteLine(a.Length); } }

class NoEq6 { }
static class Cmp6 { public static bool F<T>(T a, T b, NoEq6 x, NoEq6 y) where T : class => a == b || x == y; }

class PC6(int x) { public void F() { Action a = () => x++; a(); Console.WriteLine(x); } }

class Sum6 { public int F(List<int> l) => unchecked(l.Sum()); }

class Fmt6
{
    public void F(int a)
    {
        Console.WriteLine("{0} {2}", a);
        Console.WriteLine("{0}", a, 2);
        Console.WriteLine(string.Format("{0} {1}", a));
    }
}

class Fn6 { public void F() { throw new Exception(); } public int G() => throw new Exception(); public void H() { } }

class Rec6
{
    public int F(int x) => F(x - 1);
    public int G(int x) => x <= 0 ? 0 : G(x - 1);
}

class En6 { public void F(List<int> l) { var e = l.GetEnumerator(); e.MoveNext(); } }

class Rng6
{
    public void F(string s, int[] a)
    {
        var x = s[5..2];
        var y = a[10..20];
        var z = s[..2];
        Console.WriteLine(x + y + z);
    }
}

class IF6 { public void F(object o) { var s = $"{o:000}"; Console.WriteLine(s); } }

class It6
{
    private IEnumerable<int> Iter() { yield return 1; }
    public void F() { Iter(); }
}

class Ov6
{
    public void M() { }
    public void M(int a = 1) { Console.WriteLine(a); }
    public void F() { M(); }
}

class Rq6
{
    public required string S { get; set; }
    [SetsRequiredMembers]
    public Rq6() { }
}

interface IO6 { void M(int a = 1); }
class CO6 : IO6 { public void M(int a = 2) { Console.WriteLine(a); } }
class BO6 { public virtual void M(int a = 1) { Console.WriteLine(a); } }
class DO6 : BO6 { public override void M(int a = 2) { Console.WriteLine(a); } }


struct Imp6 { public int X; public void Mut() { X++; } }
class ImpUse6 { private readonly Imp6 _s; public void F() { _s.Mut(); } }

class Pf6
{
    public int A { get => field; }
    public int B { set { field = value; } }
    public int C { get { return 1; } set { field = value; } }
}

class Cap6
{
    public void F()
    {
        var l = new List<int>(3) { 1, 2, 3 };
        var l2 = new List<int>(2) { 1, 2, 3 };
        Console.WriteLine(l.Count + l2.Count);
    }
}

class RP6b { public virtual void M(params int[] a) { Console.WriteLine(a.Length); } }
class RP6d : RP6b { public override void M(params int[] a) { Console.WriteLine(a.Length); } }
interface IRP6 { void M(params int[] a); }
class RP6c : IRP6 { public void M(params int[] a) { Console.WriteLine(a.Length); } }

class RN6
{
    [return: MaybeNull]
    public string F() => "";
    public void G([NotNull] string? s) { Console.WriteLine(s); }
}

class Http6
{
    public void F() { using var c = new HttpClient(); }
    public void G() { var c = new HttpClient(); Console.WriteLine(c.BaseAddress); }
}

class Span6 { public bool F(ReadOnlySpan<char> s) => s == "a"; }

class Sup6 { public bool F(object? o, string s) => s! is string || o! is not null; }

class RF6
{
    private readonly string s;
    private readonly int i;
    public RF6() { Console.WriteLine(i); }
    public void F() { Console.WriteLine(s); }
}

class Useless6
{
    public int F(int x, int y) => (x + 0) + (x * 1) + (x | 0) + (x ^ 0) + (x & x) + (x - x) + (x * 0) + (x & 0);
}

class Hex6 { public string F() => "\x123"; }

class Fe6
{
    public void F(List<int> xs)
    {
        foreach (var x in xs)
        {
            Action a = () => Console.WriteLine(x);
            a();
        }
    }
}

class AD6
{
    private int M() => 1;
    public void F()
    {
        var _ = M();
        _ = M();
        Console.WriteLine(_);
    }
}

class CA6
{
    public int F()
    {
        var a = "abc"?.Length;
        var b = new object()?.GetHashCode();
        return a.GetValueOrDefault() + b.GetValueOrDefault();
    }
}

class Pat6
{
    public int F(object o, int x)
    {
        var a = o switch { object => 1, _ => 2 };
        var b = o switch { var v => 1 };
        var d = o switch { string s when s is string => 1, _ => 2 };
        return a + b + d + x;
    }
}
