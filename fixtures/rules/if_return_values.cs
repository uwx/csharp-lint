// rules: ConvertIfStatementToReturnStatement
using System;
using System.Collections.Generic;
namespace F;
public class Values
{
    private static bool Try(int k, out int v) { v = k; return k > 0; }
    private static int[] Get(int n) => new int[n];
    public int[]? OutUsedAfter(int k) { if (!Try(k, out int v)) return null; return Get(v); } //~ ConvertIfStatementToReturnStatement
    public int OutUsedAfterThrow(int k) { if (!Try(k, out int v)) throw new Exception(); return v; } //~ ConvertIfStatementToReturnStatement
    public string? NotPattern(object o) { if (o is not string s) return null; return s.Trim(); } //~ ConvertIfStatementToReturnStatement
    public int Positional((int, int) t) { if (t is (1, var x)) return x; return 0; } //~ ConvertIfStatementToReturnStatement
    public int Pattern(object o) { if (o is int i) return i; return 0; }
    public int Named(object o) { if (o is List<int> { Count: > 2 } l) return l.Count; return 0; }
    public int[] Empty(int k) { if (k == 0) return []; return Get(k); } //~ ConvertIfStatementToReturnStatement
    public int[] EmptyLast(int k) { if (k == 0) return Get(k); return []; } //~ ConvertIfStatementToReturnStatement
    public int[] EmptyThrow(int k) { if (k == 0) throw new Exception(); return []; } //~ ConvertIfStatementToReturnStatement
    public int[] EmptyIs(object o) { if (o is string) return []; return Get(1); } //~ ConvertIfStatementToReturnStatement
    public int[]? NoType(int k) { if (k == 0) return []; return null; }
    public IEnumerable<int> OtherType(int k) { if (k == 0) return []; return new List<int>(k); } //~ ConvertIfStatementToReturnStatement
    public int Nested(bool a, bool b, bool c) { if (a ? b : c) return 1; return 2; } //~ ConvertIfStatementToReturnStatement
    public int Assigned(int k, out bool ok) { if (ok = k > 1) return Get(k).Length; return 3; }
    public int Negative(int k) { if (k == 0) return -1; return Get(k).Length; }
    public int Compound(int k) { if (k > 0 && k < 5) return 1; return 2; }
    public int Last(int[] k) { if (k.Length == 0) return 1; return k[^1]; } //~ ConvertIfStatementToReturnStatement
}
