#nullable enable
using System;
using System.Collections.Generic;
using System.IO;

class UF9
{
    private int _a;
    private int _b;
    private int _c;
    public void F()
    {
        Console.WriteLine(_a);
        _b = 1;
        _c = 2;
        Console.WriteLine(_c);
    }
}

class CannotNew9
{
    private CannotNew9() { }
    public static void M() { }
}

class Rntm9
{
#nullable disable
    string? A;
    int? B;
    void F(string? s) { }
#nullable enable
}

interface IG9<T> where T : notnull { }
class CG9<T> : IG9<T> where T : notnull { }
class CG9b<T> : IG9<T> { }

class NullFlow9
{
    public string? A() => "x";
    public string? B(bool b) => b ? "x" : null;
    public void C()
    {
        string? s = "x";
        Console.WriteLine(s.Length);
        string? n = null;
        Console.WriteLine(n?.Length);
    }
}

class Nre9
{
    public int F(string? s) => s.Length;
    public void G(string? s)
    {
        string t = s;
        Console.WriteLine(t.Length);
    }
    public void H(string s)
    {
        string t = s;
        Console.WriteLine(t);
    }
}

class Ovr9
{
    int A(int x) => checked(unchecked(x + 1));
    int B(int x) => unchecked(checked(x + 1));
    int C(int x)
    {
        checked
        {
            checked
            {
                return x + 1;
            }
        }
    }
    int D(int x)
    {
        unchecked
        {
            unchecked
            {
                return x + 1;
            }
        }
    }
}

class Dict9
{
    public void F(Dictionary<string, int> d, string k)
    {
        if (!d.ContainsKey(k))
        {
            d.Add(k, 1);
        }
        if (d.ContainsKey(k))
        {
            d.Remove(k);
        }
        if (d.ContainsKey(k))
        {
            d[k] = 5;
        }
    }
}

interface IP9 { void M(params int[] x); }
class CP9a : IP9 { public void M(int[] x) { Console.WriteLine(x.Length); } }
class CP9b : IP9 { public void M(params int[] x) { Console.WriteLine(x.Length); } }
class BP9 { public virtual void M(params int[] x) { Console.WriteLine(x.Length); } }
class DP9 : BP9 { public override void M(int[] x) { Console.WriteLine(x.Length); } }

class Inv9
{
    int F(int? x)
    {
        if (x == null) return 0;
        return x.Value;
    }
    int G(int? x) => x.GetValueOrDefault();
    int H(int? x) => x.Value;
}

class Base9 { }
#nullable disable
class C9d<T> where T : class? { }
#nullable enable
class C9e<T> where T : Base9? { }
