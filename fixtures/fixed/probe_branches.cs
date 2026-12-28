// rules: CanSimplifyDictionaryLookupWithTryAdd CanSimplifyDictionaryLookupWithTryGetValue ConvertIfStatementToConditionalTernaryExpression ConvertIfStatementToNullCoalescingAssignment ConvertSwitchStatementToSwitchExpression MoveLocalFunctionAfterJumpStatement RedundantAssignment SwitchStatementHandlesSomeKnownEnumValuesWithDefault UseCollectionExpression UseNullPropagation
#nullable enable
using System.Collections.Immutable;
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus10;
public enum En { A, B, C, D }
public class Ob { public int G { get; set; } public int F; public bool B { get; set; } public bool B2 { get; set; } public Ob O2 => this; public void M() { } }
public class G
{
    private List<int>? _l; public List<int>? PL { get; set; } private static int Use(string? s, int i = 0) => i;
    public int F0(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x";
        return g;
    }
    public int F1(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x"; Console.WriteLine(a);
        return g;
    }
    public int F2(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= b;
        return g;
    }
    public int F3(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= f ? "x" : "y"; Console.WriteLine(a);
        return g;
    }
    public int F4(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= []; _l.Add(1);
        return g;
    }
    public int F5(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= []; Console.WriteLine(1);
        return g;
    }
    public int F6(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= [];
        return g;
    }
    public int F7(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= []; return _l.Count;
        return g;
    }
    public int F8(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= []; for (int i = 0; i < 2; i++) _l.Add(i);
        return g;
    }
    public int F9(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        _l ??= []; if (_l.Contains(1)) return 1;
        return g;
    }
    public int F10(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        l ??= []; l.Add(1);
        return g;
    }
    public int F11(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x";
        return g;
    }
    public int F12(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        n ??= 1;
        return g;
    }
    public int F13(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        n ??= 1; Console.WriteLine(n.Value);
        return g;
    }
    public int F14(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x"; var z = a.Length; Console.WriteLine(z);
        return g;
    }
    public int F15(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x"; Use(a);
        return g;
    }
    public int F16(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x"; Use(a, 1);
        return g;
    }
    public int F17(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a ??= "x"; a.Trim();
        return g;
    }
    public int F18(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        this._l ??= [];
        return g;
    }
    public int F19(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        PL ??= []; PL.Add(1);
        return g;
    }
    public int F20(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        PL ??= [];
        return g;
    }
    public int F21(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (PL != null) { } else { PL = []; }
        return g;
    }
    public int F22(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = f ? 1 : 2;
        return g;
    }
    public int F23(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { g = 1; } else { g = g + 2; }
        return g;
    }
    public int F24(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { g = g * 2 - 1; } else { g = 1; }
        return g;
    }
    public int F25(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O.G = f ? 1 : 2;
        return g;
    }
    public int F26(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f && g > 1 && a == null && b == null) { g = 1; } else { g = 2; }
        return g;
    }
    public int F27(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { g += 1; } else { g += 2; }
        return g;
    }
    public int F28(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) g = 1; else if (g > 1) g = 2; else g = 3;
        return g;
    }
    public int F29(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { g = f ? 1 : 2; } else { g = 2; }
        return g;
    }
    public int F30(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Use(f ? a : b);
        return g;
    }
    public int F31(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        l = f ? new List<int>() : null;
        return g;
    }
    public int F32(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        l = f ? new List<int> { 1 } : new List<int>();
        return g;
    }
    public int F33(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { /* c */ g = 1; } else { g = 2; }
        return g;
    }
    public int F34(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        a = f ? "some quite long string literal in here" : "another quite long string literal that is in here";
        return g;
    }
    public int F35(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { a = "some quite long string literal in here" + a + "some quite long string literal in here"; } else { a = "another quite long string literal that is in here" + a + "some quite long string literal in here"; }
        return g;
    }
    public int F36(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) return 1; return 0;
        return g;
    }
    public int F37(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (a is { Length: 1 }) return 1; return 0;
        return g;
    }
    public int F38(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (a is { } y) return 1; return 0;
        return g;
    }
    public int F39(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (a is { } y) return y.Length; return 0;
        return g;
    }
    public int F40(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { return 1; } else { return 0; }
        return g;
    }
    public int F41(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.G = 1;
        return g;
    }
    public int F42(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.G = 1;
        return g;
    }
    public int F43(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.G = 1;
        return g;
    }
    public int F44(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.M();
        return g;
    }
    public int F45(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O != null) O.G++;
        return g;
    }
    public int F46(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.G += 2;
        return g;
    }
    public int F47(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.F = 1;
        return g;
    }
    public int F48(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.O2.G = 1;
        return g;
    }
    public int F49(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        O?.G = O.F;
        return g;
    }
    public int F50(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        l?[0] = 1;
        return g;
    }
    public int F51(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (sv != null) sv = null;
        return g;
    }
    public int F52(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (a != null) Use(a);
        return g;
    }
    public int F53(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O != null) O.G = 1; else g = 1;
        return g;
    }
    public int F54(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) return 1; d.Add(1, 2);
        return g;
    }
    public int F55(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) { return 1; } d[1] = 2;
        return g;
    }
    public int F56(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) { return 1; } Console.WriteLine(1); d.Add(1, 2);
        return g;
    }
    public int F57(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) return 1; d.Add(1, 2); return 2;
        return g;
    }
    public int F58(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) return 1; d.Add(2, 2);
        return g;
    }
    public int F59(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        d.TryAdd(1, 2);
        return g;
    }
    public int F60(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        d.TryAdd(1, 2);
        return g;
    }
    public int F61(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (!d.ContainsKey(1)) { d.Add(1, 2); return 1; }
        return g;
    }
    public int F62(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.TryGetValue(1, out var value)) return value;
        return g;
    }
    public int F63(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.TryGetValue(1, out var value)) { g = value; }
        return g;
    }
    public int F64(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (d.ContainsKey(1)) { Console.WriteLine(1); return 1; } d.Add(1, 2);
        return g;
    }
    public int F65(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (a!.Length == 1 && a[0] == 'x') return 5;
        return g;
    }
    public int F66(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count == 1 && l[0] == 1) return 5;
        return g;
    }
    public int F67(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count != 1 || l[0] != 1) return 5;
        return g;
    }
    public int F68(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count > 1 && l[0] == 1) return 5;
        return g;
    }
    public int F69(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count == 4 && l[0] == 1) return 5;
        return g;
    }
    public int F70(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count != 4 || l[0] != 1) return 5;
        return g;
    }
    public int F71(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count == 4 && l[3] == 1) return 5;
        return g;
    }
    public int F72(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (l!.Count == 4 && l[0] == g) return 5;
        return g;
    }
    public int F73(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == 1 && O.F == 2) return 5;
        return g;
    }
    public int F74(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == 1 && O.B) return 5;
        return g;
    }
    public int F75(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G != 1 || O.B) return 5;
        return g;
    }
    public int F76(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G != 1 || O.F != 2) return 5;
        return g;
    }
    public int F77(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.B && O.B2) return 5;
        return g;
    }
    public int F78(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.B && !O.B2) return 5;
        return g;
    }
    public int F79(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O is { } w && w.B) return 5;
        return g;
    }
    public int F80(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O is { } w && !w.B && w.G > 1) return 5;
        return g;
    }
    public int F81(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.O2.G == 1 && O.O2.F == 2) return 5;
        return g;
    }
    public int F82(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == 1 && f && O.F == 2) return 5;
        return g;
    }
    public int F83(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G > 1 && O.G < 5) return 5;
        return g;
    }
    public int F84(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G > 1 && O.F < 5) return 5;
        return g;
    }
    public int F85(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == g && O.F == 2) return 5;
        return g;
    }
    public int F86(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == 1 || O.G == 2) return 5;
        return g;
    }
    public int F87(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O.G == 1 || O.F == 2) return 5;
        return g;
    }
    public int F88(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O != null && O.B) return 5;
        return g;
    }
    public int F89(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (O != null && O.G == 1) return 5;
        return g;
    }
    public int F90(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; h = 1; return h;
        return g;
    }
    public int F91(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; h = f ? 1 : 2; return h;
        return g;
    }
    public int F92(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; if (f) { h = 1; return h; } return 1;
        return g;
    }
    public int F93(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h = 0; if (f) { h = 1; } return h;
        return g;
    }
    public int F94(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; Console.WriteLine(1); h = 1; return h;
        return g;
    }
    public int F95(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h;  h = 1; return h;
        return g;
    }
    public int F96(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         g = 1;
        return g;
    }
    public int F97(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         Console.WriteLine(1); g = 1;
        return g;
    }
    public int F98(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; h = 1; return h;
        return g;
    }
    public int F99(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h = Use(a); h = 1; return h;
        return g;
    }
    public int F100(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; for (int i = 0; i < 2; i++) { h = i; Console.WriteLine(h); }
        return g;
    }
    public int F101(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h; int k; if (f) { h = 1; k = 2; Console.WriteLine(h + k); }
        return g;
    }
    public int F102(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h = 0; if (f) { Console.WriteLine(h); }
        return g;
    }
    public int F103(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        int h = 0; if (f) { h++; Console.WriteLine(h); }
        return g;
    }
    public int F104(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        float h; h = f ? 1 : 2; Console.WriteLine(h);
        return g;
    }
    public int F105(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        En h; h = f ? En.B : En.C; Console.WriteLine(h);
        return g;
    }
    public int F106(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A => 1,
            En.B => 2,
            _ => g,
        };
        return g;
    }
    public int F107(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        switch (e) { case En.A: g = 1; break; case En.B: g = 2; break; case En.C: case En.D: default: break; }
        return g;
    }
    public int F108(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A => 1,
            En.B => 2,
            _ => 3,
        };
        return g;
    }
    public int F109(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A => 1,
            En.B => 2,
            _ => throw new Exception(),
        };
        return g;
    }
    public int F110(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A => 1,
            En.B => 2,
            En.C => 3,
            En.D => 4,
            _ => g,
        };
        return g;
    }
    public int F111(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A or En.B or En.C => 1,
            _ => g,
        };
        return g;
    }
    public int F112(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = e switch
        {
            En.A => 1,
            _ => g,
        };
        return g;
    }
    public int F113(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        switch (e) { case En.A: g = 1; break; case En.B: break; }
        return g;
    }
    public int F114(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        return e switch
        {
            En.A => 1,
            En.B => 2,
            _ => g,
        };
    }
    public int F115(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        return e switch
        {
            En.A => 1,
            En.B => 2,
            En.C => 3,
            _ => g,
        };
    }
    public int F116(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        g = g switch
        {
            1 => 1,
            _ => g,
        };
        return g;
    }
    public int F117(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         return L();
        return g;

        int L() => 1;
    }
    public int F118(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         Console.WriteLine(L()); return 1;
        return g;

        int L() => 1;
    }
    public int F119(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         Console.WriteLine(L());
        return g;

        int L() => 1;
    }
    public int F120(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Console.WriteLine(1); int L() => 1; return L();
        return g;
    }
    public int F121(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Console.WriteLine(1); int L() => 1; Console.WriteLine(L()); return 1;
        return g;
    }
    public int F122(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Console.WriteLine(1); int L() => 1; Console.WriteLine(L()); if (f) return 1; return 2;
        return g;
    }
    public int F123(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Console.WriteLine(1); int L() => 1; Console.WriteLine(L()); throw new Exception();
        return g;
    }
    public int F124(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
          return L() + M();
        return g;

        int L() { return 1; }

         int M() { return 2; }
    }
    public int F125(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         var q = L(); return q;
        return g;

        int L() { return g; }
    }
    public int F126(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
         return L();
        return g;

        static int L() => 1;
    }
    public int F127(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        while (f) { int L() => 1; Console.WriteLine(L()); break; }
        return g;
    }
    public int F128(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        while (f) { int L() => 1; Console.WriteLine(L()); continue; }
        return g;
    }
    public int F129(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        if (f) { int L() => 1; return L(); }
        return g;
    }
    public int F130(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Action w = () => { int L() => 1; Console.WriteLine(L()); return; }; w();
        return g;
    }
    public int F131(string? a, string? b, bool f, int g, int? n, List<int>? l, Ob O, Dictionary<int, int> d, string? sv, En e)
    {
        Func<int> w = () => { int L() => 1; return L(); }; w();
        return g;
    }
    public int[] Ca1(List<int> x) => [.. x];
    public int[] Ca2(List<int> x) { return [.. x]; }
    public Cx Ca3(List<int> x) => new Cx { P = [.. x], Q = [.. x], R = [.. x.Where(y => y > 1)] };
    public void Ca4(List<int> x) { TakeA(x.ToArray()); TakeP(x.ToArray()); TakeL(x.ToList()); TakeE(x.ToArray()); }
    private static void TakeA(int[] a) { } private static void TakeP(params int[] a) { } private static void TakeL(List<int> a) { } private static void TakeE(IEnumerable<int> a) { }
    public Cl Ca5(IList<int> x) { return new Cl(x); }
    public Cl Ca6() { return new Cl(); }
    public Cl Ca7() { return new Cl { 1 }; }
    public Cl2 Ca8(IList<int> x) { return new Cl2(x); }
    public Cl2 Ca9() { return new Cl2(); }
    public List<int> Ca10(IList<int> x) { return new List<int>(x); }
    public HashSet<int> Ca11(IList<int> x) { return new HashSet<int>(x); }
    public System.Collections.Immutable.ImmutableArray<int> Ca12(int x) => System.Collections.Immutable.ImmutableArray.Create(x);
    public System.Collections.Immutable.ImmutableArray<int> Ca13(int x) { return [x, x]; }
    public System.Collections.Immutable.ImmutableArray<int> Ca14 => System.Collections.Immutable.ImmutableArray.Create(1);
    public System.Collections.Immutable.ImmutableArray<int> Ca15(List<int> x) => [.. x];
}
public class Cx { public int[]? P; public List<int>? Q { get; set; } public int[]? R; }
public class Cl : List<int> { public Cl() { } public Cl(IEnumerable<int> x) : base(x) { } }
public class Cl2 : System.Collections.IEnumerable { public Cl2() { } public Cl2(IList<int> x) { } public void Add(int i) { } public System.Collections.IEnumerator GetEnumerator() => null!; }
