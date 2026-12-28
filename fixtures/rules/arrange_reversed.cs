// rules: 
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
namespace R3;

public class Args { public static void F(int a, string b, Action c, bool d, object e) { } public static void U(int q, string w) { F(1, "a", () => { }, true, null); F(q, w, U0, q > 1, w); F(a: q, b: w, c: U0, d: q > 1, e: w); F(a: 1, b: "a", c: () => { }, d: !(q > 1), e: new object()); F(q + 1, w.Trim(), delegate { }, -q > 1, (object)w); Console.WriteLine(q + 1); F(b: "a", a: 1, c: null, d: false, e: 1); V(1, 2, q + 1); G(ref q, $"a{q}", out var z, q is 1); Console.WriteLine(z); } static void U0() { } static void V(params int[] p) { } static void G(ref int a, string b, out int c, object d) { c = 1; } }
public class Braces
{
    public unsafe void A(bool b, int[] a, object o, IDisposable x)
    {
        if (b) { Console.WriteLine(); } else { Console.WriteLine(); }
        if (b) { Console.WriteLine(); } else if (!b) { Console.WriteLine(); }
        if (b) { Console.WriteLine(); Console.WriteLine(); } else { Console.WriteLine(); }
        if (b) { var q = 1; }
        if (b) { if (!b) Console.WriteLine(); } else Console.WriteLine();
        if (b) { }
        if (b)
        {
            Console.WriteLine(
                1);
        }
        for (var i = 0; i < 2; i++) { Console.WriteLine(); }
        for (var i = 0; i < 2; i++)
            Console.WriteLine(
                i);
        for (var i = 0; i < 2; i++)
            if (b)
                Console.WriteLine();
        foreach (var i in a) { Console.WriteLine(i); }
        foreach (var i in a)
            Console.WriteLine(
                i);
        while (b) { Console.WriteLine(); }
        while (b)
        {
            Console.WriteLine(
                1);
        }
        do { Console.WriteLine(); } while (b);
        using (x) { Console.WriteLine(); }
        lock (o) { Console.WriteLine(); }
        fixed (int* p = a) { Console.WriteLine(); }
    }
}
public class Bodies { private int _f; public Bodies() => _f = 1; ~Bodies() => _f = 2; public int M() => _f; public void V() => Console.WriteLine(); public static Bodies operator +(Bodies a, Bodies b) => a; public void L() { int Loc() => 1; void Loc2() => Console.WriteLine(); Loc(); Loc2(); } public static implicit operator int(Bodies b) => 1; }
public static class Prec { public static int A(int a, int b, int c) => a + b * c - (a << 1 + 1); public static bool B(bool a, bool b, bool c) => a || b && c; public static bool C(bool a, bool b, bool c) => a && b || c && a; public static int D(int a, int b) => a & b | a ^ b; public static int E(int a, int b) => a + b << 2; public static bool F(int a, int b) => a + b > 2 && a < b; public static int G(int a, int b) => a * b / 2 % 3; public static int H(int a, int b) => a % 2 + b; public static object I(object a, object b) => a ?? b ?? "x"; public static bool J(bool a, bool b) => a & b || b; public static bool K(int a, int b) => (a & b) == 0 == true; public static int L(int a) => a - 1 << 1; }
public static class Attrs { [Obsolete, CLSCompliant(false)] public static void One() { } [Obsolete] [CLSCompliant(false)] public static void Two() { } }
public static class Accs { public static int P { get { return 1; } set { Console.WriteLine(value); } } public static int Q { set { Console.WriteLine(value); } get { return 1; } } public static event Action E { remove { } add { } } }
public static class Seps { public static int A(int x) { Console.WriteLine(); return x; } public static int B(int x)
    {
        Console.WriteLine();
        return x;
    }
    public static int C(int x)
    {
        Console.WriteLine();

        return x;
    }
    public static int D(int x)
    {
        // c
        return x;
    }
    public static void E(int x)
    {
        while (x > 1)
        {
            if (x == 1) break;
            x--;
            if (x == 3)
            {
                x++;
                continue;
            }
        }
        x = 1;
        throw new Exception();
    }
    public static IEnumerable<int> F()
    {
        Console.WriteLine();
        yield return 1;
        yield return 2;
        Console.WriteLine();
        yield break;
    }
}
