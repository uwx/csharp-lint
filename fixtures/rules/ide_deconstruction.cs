// rules: IDE0008 IDE0009 IDE0018 IDE0220 IDE0251 IDE2001 IDE2003
#nullable enable
using System;
using System.Collections.Generic;
namespace I5;

public struct Box
{
    private int _n;
    public int Only { get { return _n; } } //~ IDE0009 IDE0251
    public int Arrow => _n; //~ IDE0009 IDE0251
    public int this[int i] { get { return _n + i; } } //~ IDE0009 IDE0251
    public void Set(int n) { _n = n; } //~ IDE0009
}

public class C
{
    static (int, string) Pair() => (1, "x");
    static bool Try(out int a, out int b) { a = b = 1; return true; } //~ IDE2001
    public static void M(Dictionary<string, int> d, IEnumerable<object> items)
    {
        foreach (var (k, v) in d) { Console.WriteLine(k + v); } //~ IDE0008 IDE2001 IDE2003
        foreach (var (_, v) in d) { Console.WriteLine(v); } //~ IDE0008 IDE2001 IDE2003
        var (a, b) = Pair(); //~ IDE0008
        var (e, f) = (1, "y"); //~ IDE0008
        var (g, (h, _)) = (1, (2, 3)); //~ IDE0008
        (var i, var j) = Pair(); //~ IDE0008
        Console.WriteLine(a + b + e + f + g + h + i + j);
        int m, n; //~ IDE0018
        if (Try(out m, out n)) { Console.WriteLine(m + n); } //~ IDE2001 IDE2003
        int p; int q = 0; //~ IDE0018 IDE2001
        if (Try(out p, out q)) { Console.WriteLine(p + q); } //~ IDE2001 IDE2003
        foreach (string s in items) { Console.WriteLine(s); } //~ IDE0220 IDE2001
    }
}
