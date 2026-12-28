using System;
using System.Collections.Generic;
using System.Linq;

public static class Ext { public static int Twice(this int x) => x * 2; public static string Show(this object o) => o + ""; }
public record R { public int V { get; init; } }
public class Base { }
public class Derived : Base { }
public class Fixes
{
    private static int _n;
    private static List<int> Make() { _n++; return new List<int>(); }
    private readonly List<int> _side = Make();
    public List<int> Prop { get; set; } = new List<int>();
    public Fixes(List<int> l) { _side = l; }
    public int Count => _side.Count + _n;
    private static void Out(out int v) { v = 1; }
    private static void Over(out int v) { v = 1; }
    private static void Over(out string v) { v = ""; }
    private static (int, int, int) T() => (1, 2, 3);
    public static void Mixed()
    {
        int c;
        (var a, var b, c) = T();
        Console.WriteLine(a + b + c);
        (var d, var e, int f) = T();
        Console.WriteLine(d + e + f);
        (var g, (var h, var i)) = (1, (2, 3));
        Console.WriteLine(g + h + i);
        (var j, var k, _) = T();
        Console.WriteLine(j + k);
    }
    public static void Outs()
    {
        int x;
        Out(out x);
        Out(out x);
        string y;
        Over(out y);
    }
    public static bool Rel(int p, bool q) => q == p is > 3;
    public static bool Rel2(int? p, object o) => p is > 3 || o is > 3;
    public static bool Rel3(int p) => !(p is > 3);
    public static void Calls(Derived d)
    {
        Console.WriteLine(Ext.Twice(-1));
        Console.WriteLine(Ext.Show(null!));
        var b = d as Base;
        Console.WriteLine(b);
        var r = new R() with { V = 1 };
        Console.WriteLine(r);
        var t = new Type[0];
        Console.WriteLine(t.Length);
    }
}
public class PropInit
{
    public List<int> Prop { get; set; } = new List<int>();
    public PropInit(List<int> l) { Prop = l; }
}
