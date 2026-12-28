#nullable enable
using System;
using System.Collections.Generic;
using System.Threading.Tasks;

class AV11
{
    public async void F()
    {
        await Task.Delay(1);
        throw new Exception();
    }
}

class Nested11 { class Inner11 { }; }

class Array11
{
    public void F()
    {
        int[] a = new int[] { 1, 2 };
        int[][] b = new int[][] { new int[] { 1 } };
        Console.WriteLine(a.Length + b.Length);
    }
}

class Coll11
{
    public void F()
    {
        var d = new Dictionary<int, int> { { 1, 2 } };
        var l = new List<List<int>> { new List<int> { 1 } };
        Console.WriteLine(d.Count + l.Count);
    }
}

class Try11
{
    public void F()
    {
        try
        {
            try
            {
                Console.WriteLine(1);
            }
            catch (Exception) { }
        }
        catch (Exception) { }
    }
}

static class ExtHelper11
{
    public static int Double(this int x) => x * 2;
    public static int F(int x) => Double(x);
    public static int G(int x) => ExtHelper11.Double(x);
}

class Tern11
{
    public string F(int x) => x == 1 ? "a" : x == 2 ? "b" : "c";
}

class SwitchDup11
{
    public int F(int x) => x switch
    {
        1 => Compute(),
        2 => Compute(),
        _ => 0
    };
    private int Compute() => 1;
}

class SwitchEnum11
{
    public enum E11 { A, B, C }
    public string F(E11 e) => e switch
    {
        E11.A => "a",
        E11.B => "b",
        _ => throw new ArgumentOutOfRangeException(nameof(e))
    };
}

class Lambda11
{
    public void F()
    {
        Func<int, int> f = x => x + 1;
        Func<int> g = () => 42;
        Console.WriteLine(f(1) + g());
    }
}

class C11 { public void M() { } }
class NullCheck11
{
    public void F(C11? c)
    {
        if (c != null)
        {
            c.M();
        }
    }
}

class Seq11
{
    public bool F(ReadOnlySpan<char> s) => s.SequenceEqual("abc");
}

class Spread11
{
    public void F(int[] a)
    {
        int[] b = [.. a, 1];
        int[] c = [1, .. a];
        Console.WriteLine(b.Length + c.Length);
    }
}

class Raw11
{
    public string F() => "a\nb";
    public string G() => @"a\nb";
}

class Pattern11
{
    public int F(object o) => o is { } ? 1 : 0;
    public bool G(object o) => o is { } v;
}
