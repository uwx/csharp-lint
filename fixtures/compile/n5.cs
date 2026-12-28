#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;

public class Base5 { public static int S; public const int C = 1; public static void M() { } }
public class Derived5 : Base5 { }
public class Other5
{
    public int F() => Derived5.S + Derived5.C;
    public void G() { Derived5.M(); }
}
public class SameDerived5 : Base5
{
    public int F() => SameDerived5.S;
}

public class Underscore5
{
    public void F()
    {
        Action<int> a = _ => { };
        Action<int> b = __ => { };
        void Local(int _) { }
        void Local2(int __) { }
        try { a(1); b(1); Local(1); Local2(2); }
        catch (Exception _) { }
    }
}

public class Volatile5
{
    private volatile int _v;
    public void F() { Inc(ref _v); }
    private static void Inc(ref int x) { x++; }
}

public class Cond5
{
    public void F(string s, string? n)
    {
        var a = s?.Length;
        var b = n?.Length;
        Console.WriteLine(a + b);
    }
}

public class DefaultVal5
{
    public void F([System.ComponentModel.DefaultValue(1)] int x = 2) { Console.WriteLine(x); }
    public void G([System.ComponentModel.DefaultValue(1)] int x = 1) { Console.WriteLine(x); }
    public void H([System.ComponentModel.DefaultValue(1)] int x) { Console.WriteLine(x); }
}

public class DupStmt5
{
    public void F(int x)
    {
        Console.WriteLine(x);
        Console.WriteLine(x);
        x++;
    }
}

public class Is5
{
    public bool F(int x, string s, object o) => x is string || s is string || o is object || x is int;
}

public class Hide5
{
    public void M() { }
    public void F()
    {
        void M() { }
        M();
    }
}

public class MultiAttr5
{
    [return: System.Diagnostics.CodeAnalysis.NotNull]
    [return: System.Diagnostics.CodeAnalysis.MaybeNull]
    public string? F() => null;
}

public class NonAtomic5
{
    private volatile int _x;
    public void F() { _x += 1; _x++; }
}

public class NonConstEq5
{
    public bool F(int x, int y, string s)
    {
        return x == x || s == s || x == y;
    }
}

public class NotNullInit5
{
    public string S { get; set; }
    public string S2 { get; set; } = "";
    public void F() { Console.WriteLine(S + S2); }
}

public class Patterns5
{
    public bool F(object o, string s, string? n)
    {
        return s is string || o is object || o is not null && o is string t && t.Length > 0 || n is not null;
    }
    public void G(object o)
    {
        if (o is object) { }
        if (o is var v) { Console.WriteLine(v); }
    }
}

partial class PM5
{
    partial void Empty();
    partial void Empty() { }
    partial void Used();
    partial void Used() { Console.WriteLine(); }
}

class WithCancel5
{
    public async IAsyncEnumerable<int> F(IAsyncEnumerable<int> e, [EnumeratorCancellation] CancellationToken ct = default)
    {
        await foreach (var x in e) yield return x;
        await foreach (var y in e.WithCancellation(ct)) yield return y;
    }
}

class Anon5
{
    public void F()
    {
        Action<int> a = delegate(int x) { };
        Action<int> b = delegate { };
        a(1); b(0);
    }
}

public record Rec5(int A, int B);
class WithMod5
{
    public Rec5 F(Rec5 r) => r with { A = 1, B = 2 };
    public Rec5 G(Rec5 r) => r with { A = 1 };
}

class Shift5
{
    public int F(int x, uint u, long l)
    {
        return (x << 32) + (int)((u << 32) + (int)(l >> 64));
    }
}

class Compare5
{
    public bool F(byte b, int x, uint u)
    {
        if (b >= 0) { }
        if (x <= int.MaxValue) { }
        if (u < 0) { }
        return b >= 0 && x <= int.MaxValue && u < 0;
    }
}

class Out5
{
    private static bool Try(string s, out int value) { value = s.Length; return true; }
    public void F(string s)
    {
        Try(s, out var v1);
        if (Try(s, out var v2)) Console.WriteLine(s);
        var ok = Try(s, out var v3);
        Console.WriteLine(ok);
    }
}

partial class Partial5
{
    partial void P(int a);
}
partial class Partial5
{
    partial void P(int a) { }
}

class Field5
{
    private int _f;
    public void F() { _f = 1; Console.WriteLine(_f); }
}
