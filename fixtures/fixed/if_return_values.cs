// rules: ConvertIfStatementToReturnStatement
using System;
using System.Collections.Generic;
namespace F;
public class Values
{
    private static bool Try(int k, out int v) { v = k; return k > 0; }
    private static int[] Get(int n) => new int[n];
    public int[]? OutUsedAfter(int k) { return !Try(k, out int v) ? null : Get(v); }
    public int OutUsedAfterThrow(int k) { return !Try(k, out int v) ? throw new Exception() : v; }
    public string? NotPattern(object o) { return o is not string s ? null : s.Trim(); }
    public int Positional((int, int) t) { return t is (1, var x) ? x : 0; }
    public int Pattern(object o) { if (o is int i) return i; return 0; }
    public int Named(object o) { if (o is List<int> { Count: > 2 } l) return l.Count; return 0; }
    public int[] Empty(int k) { return k == 0 ? [] : Get(k); }
    public int[] EmptyLast(int k) { return k == 0 ? Get(k) : []; }
    public int[] EmptyThrow(int k) { return k == 0 ? throw new Exception() : []; }
    public int[] EmptyIs(object o) { return (o is string) ? [] : Get(1); }
    public int[]? NoType(int k) { if (k == 0) return []; return null; }
    public IEnumerable<int> OtherType(int k) { if (k == 0) return []; return new List<int>(k); }
    public int Nested(bool a, bool b, bool c) { return (a ? b : c) ? 1 : 2; }
    public int Assigned(int k, out bool ok) { if (ok = k > 1) return Get(k).Length; return 3; }
    public int Negative(int k) { if (k == 0) return -1; return Get(k).Length; }
    public int Compound(int k) { if (k > 0 && k < 5) return 1; return 2; }
    public int Last(int[] k) { return k.Length == 0 ? 1 : k[^1]; }
}
