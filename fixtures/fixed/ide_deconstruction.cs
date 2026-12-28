// rules: IDE0008 IDE0009 IDE0018 IDE0220 IDE0251 IDE2001 IDE2003
#nullable enable
using System;
using System.Collections.Generic;
namespace I5;

public struct Box
{
    private int _n;
    public readonly int Only { get { return this._n; } }
    public readonly int Arrow => this._n;
    public readonly int this[int i] { get { return this._n + i; } }
    public void Set(int n) { this._n = n; }
}

public class C
{
    static (int, string) Pair() => (1, "x");
    static bool Try(out int a, out int b) {
        a = b = 1;
        return true; }
    public static void M(Dictionary<string, int> d, IEnumerable<object> items)
    {
        foreach (var (k, v) in d)
            {
                Console.WriteLine(k + v); }

        foreach (var (_, v) in d)
            {
                Console.WriteLine(v); }

        var (a, b) = Pair();
        var (e, f) = (1, "y");
        var (g, (h, _)) = (1, (2, 3));
        (var i, var j) = Pair();
        Console.WriteLine(a + b + e + f + g + h + i + j);
        int m, n;
        if (Try(out m, out n))
            {
                Console.WriteLine(m + n); }

        
            
        if (Try(out int p, out int q))
            {
                Console.WriteLine(p + q); }

        foreach (string s in items)
            {
                Console.WriteLine(s); }
    }
}
