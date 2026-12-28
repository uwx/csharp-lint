#nullable enable
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Linq;
using System.Threading.Tasks;

[AttributeUsage(AttributeTargets.All, AllowMultiple = false, Inherited = true)]
class MyAttr10 : Attribute { }
class MyAttr10b : Attribute { }

class Attr10
{
    [Obsolete()]
    [MyAttr10()]
    public void F() { }
    [Obsolete]
    public void G() { }
}

class Semi10 { };
struct Semi10S { };

class EmptyTypes10
{
    public void F()
    {
        var a = new Type[0];
        var b = new Type[] { };
        Type[] c = Array.Empty<Type>();
        Console.WriteLine(a.Length + b.Length + c.Length);
    }
}

class Query10
{
    public void F()
    {
        var q = from x in new[] { 1, 2 } orderby x ascending select x;
        var q2 = from x in q orderby x descending select x;
        Console.WriteLine(q2.Count());
    }
}

class Cfg10
{
    public async Task F()
    {
        await Task.Delay(1).ConfigureAwait(true);
        await Task.Delay(1).ConfigureAwait(false);
    }
}

class Coalesce10
{
    public string F(string? x, string y) => x != null ? x : y;
    public string G(string? x, string y) => x == null ? y : x;
    public int H(int? x, int y) => x.HasValue ? x.Value : y;
    public string I(string? x, string y) => x is null ? y : x;
}

class Delegate10
{
    public void F()
    {
        ((Func<int>)(() => 1))();
        (new Action(() => { }))();
        var f = new Func<int>(() => 1);
        f();
    }
}

class Discard10
{
    private int Compute() => 1;
    public void F()
    {
        var unused = Compute();
        var x = Compute();
        Console.WriteLine(x);
    }
}

class Utf8Ten
{
    public byte[] F() => System.Text.Encoding.UTF8.GetBytes("abc");
    public byte[] G() => System.Text.Encoding.UTF8.GetBytes("hello world");
}

class Pat10
{
    public int F(object o, Probe10 p)
    {
        if (o is { } v) return v.GetHashCode();
        if (p is { P: { Q: 1 } }) return 1;
        if (p is { Inner: { Value: 1 } }) return 2;
        return 0;
    }
}
class Probe10 { public Inner10 P { get; set; } = new(); public Inner10 Inner { get; set; } = new(); }
class Inner10 { public int Q { get; set; } public int Value { get; set; } }

class RangeIndex10
{
    public void F(string s, Span<int> sp)
    {
        var a = s.Substring(1);
        var b = s.Substring(1, 2);
        var c = sp.Slice(1);
        var d = sp.Slice(1, 2);
        Console.WriteLine(a + b + c.Length + d.Length);
    }
}

class Escape10
{
    public string A() => "\u0041";
    public string B() => "\x41";
    public string C() => "\\u0041";
}

class DV10
{
    public void A([DefaultValue(1)] int x = 2) { Console.WriteLine(x); }
    public void B([DefaultValue(1)] int x = 1) { Console.WriteLine(x); }
    public void C([DefaultValue(1)] int x) { Console.WriteLine(x); }
}

class Http10
{
    public void F()
    {
        using (var c = new System.Net.Http.HttpClient())
        {
        }
    }
}

class MN10
{
    [return: System.Diagnostics.CodeAnalysis.NotNull]
    [return: System.Diagnostics.CodeAnalysis.MaybeNull]
    public string? F() => null;
    public void G([System.Diagnostics.CodeAnalysis.AllowNull] [System.Diagnostics.CodeAnalysis.DisallowNull] string s) { Console.WriteLine(s); }
}

class RA10
{
    private int _x;
    public int X { get { return _x; } }
    public int Y { set { _x = value; } }
}
