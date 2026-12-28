// rules: ArrangeRedundantParentheses ArrangeTypeMemberModifiers CA1002 CA1051 CA1062 CA1305 CA1822 ClassNeverInstantiated.Global ConvertIfStatementToReturnStatement ConvertIfStatementToSwitchStatement FieldCanBeMadeReadOnly.Local ForCanBeConvertedToForeach ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 IDE0019 IDE0022 IDE0040 IDE0044 IDE0046 IDE0048 IDE0060 IDE0078 IDE0160 InvertIf LoopCanBeConvertedToQuery MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MergeCastWithTypeCheck MergeIntoLogicalPattern MergeIntoNegatedPattern MergeIntoPattern MergeSequentialChecks RedundantIfElseBlock ReplaceWithStringIsNullOrEmpty SuggestVarOrType_BuiltInTypes UnassignedField.Global UnusedMember.Global UnusedParameter.Global UnusedType.Global UseCollectionExpression UsePatternMatching
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
namespace P;

public class Patterns
{
    public string Text; public int Num; public Patterns Next; public bool Flag { get; set; }
    public bool M1(Patterns a)
    {
        return a is { Flag: true };
    }
    public bool M2(Patterns a)
    {
        return a is { Flag: false };
    }
    public bool M3(Patterns a)
    {
        return a is { Num: 3 };
    }
    public bool M4(Patterns a)
    {
        return a is { Num: > 3 };
    }
    public bool M5(Patterns a)
    {
        return a.Num == 1 && a.Flag;
    }
    public bool M6(Patterns a)
    {
        return a.Num == 1 && a.Num != 2;
    }
    public bool M7(int a)
    {
        return a is > 0 and < 5;
    }
    public bool M8(int a)
    {
        return a is >= 0 and <= 5 and not 3;
    }
    public bool M9(int a)
    {
        return a is 1 or 2;
    }
    public bool M10(int a)
    {
        return a is 1 or 2 or 3;
    }
    public bool M11(int a)
    {
        return a is not 1 and not 2;
    }
    public bool M12(int a)
    {
        return a is < 0 or > 5;
    }
    public bool M13(Patterns a)
    {
        return a == null || a.Flag;
    }
    public bool M14(Patterns a)
    {
        return a is not { Flag: true };
    }
    public bool M15(Patterns a)
    {
        return a is not { Num: 3 };
    }
    public bool M16(Patterns a)
    {
        return a is { Text: not null };
    }
    public bool M17(Patterns a)
    {
        return a is { Num: 1 } && a.Flag;
    }
    public bool M18(object a)
    {
        return a is string text && text.Length > 1;
    }
    public bool M19(object a)
    {
        return a is string s && s.Length > 1;
    }
    public bool M20(Patterns a)
    {
        return a is { Next: not null } && a.Next.Flag;
    }
    public bool M21(Patterns a, Patterns b)
    {
        return a.Flag && b.Flag;
    }
    public bool M22(Patterns a)
    {
        return a.Flag && a.Next.Flag;
    }
    public bool M23(int a, int b)
    {
        return a > b && a < 5;
    }
    public bool M24(int a)
    {
        return 0 < a && a < 5;
    }
    public bool M25(Patterns a)
    {
        return a.Flag && a.Num == 1;
    }
    public bool M26(string a)
    {
        return !string.IsNullOrEmpty(a);
    }
    public bool M27(string a)
    {
        return string.IsNullOrEmpty(a);
    }
    public bool M28(string a)
    {
        return a is null or "";
    }
    public bool M29(Patterns a)
    {
        return a != null && a.Get() == 1;
    }
    public bool M30(double a)
    {
        return a > 0.0 && a < 1.0;
    }
    public bool M31(double a)
    {
        return a >= 0.0 && a <= 1.0;
    }
    public bool M32(DayOfWeek a)
    {
        return a == DayOfWeek.Friday || a == DayOfWeek.Monday;
    }
    public bool M33(Patterns a)
    {
        return a.Text is "x" or "y";
    }
    public bool M34(Patterns a)
    {
        return a.Get() == 1 || a.Get() == 2;
    }
    public bool M35(Patterns a)
    {
        return a is not { Flag: true };
    }
    public bool M36(Patterns a)
    {
        return a.Flag && !a.Next.Flag && a.Num == 1;
    }
    public bool M37(char c)
    {
        return c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z';
    }
    public bool M39(Patterns a)
    {
        return a is not null && a.Flag;
    }
    public bool M40(Patterns a)
    {
        return a.Next is { Flag: true };
    }
    public bool M41(int? a)
    {
        return a != null && a.Value > 1;
    }
    public bool M42(int? a)
    {
        return a.HasValue && a.Value > 1;
    }
    public bool M43(Patterns a) { if (a is { Flag: true }) { a.Flag = false; return true; } return false; }
    public bool M44(Patterns a)
    {
        return a is { Flag: true } && a.Num == 1;
    }
    public bool M45(Patterns a)
    {
        return a.Text.Length == 1 && a.Num == 1;
    }
    public bool M46(Patterns a, bool q)
    {
        return q && a.Num == 1 && a.Flag;
    }
    public bool M47(int[] a)
    {
        return a.Length > 0 && a[0] == 1;
    }
    public bool M48(Patterns a)
    {
        return a.Num is > 1 and < 5;
    }
    public bool M49(Patterns a)
    {
        return a.Num is 1 or 5;
    }
    public bool M50(Patterns a)
    {
        return a.Next.Num is not 1 and not 5;
    }
    private int Get()
    {
        return 1;
    }
}
public class Ifs
{
    private static void X() { } private static void Y() { }
    public void S1(int a) { if (a == 1) X(); else if (a == 2) Y(); }
    public void S2(int a) { if (a == 1) X(); else if (a == 2) Y(); else X(); }
    public void S3(int a) { if (a == 1) { X(); } else if (a == 2) { Y(); } else if (a == 3) { X(); } }
    public int S4(int a) { return a == 1 ? 1 : (a == 2 ? 2 : 3); }
    public int S5(int a) { return a < 1 ? 1 : (a > 2 ? 2 : 3); }
    public void S6(int a) { if (a < 1) a = 1; else if (a > 5) a = 5; Console.WriteLine(a); }
    public void S7(int a, int b) { if (a == 1) X(); else if (b == 2) Y(); }
    public void S8(string a) { if (a == "x") X(); else if (a == "y") Y(); }
    public void S9(object a) { if (a is string) X(); else if (a is int) Y(); }
    public void S10(object a) { if (a is string s) Console.WriteLine(s); else if (a is int i) Console.WriteLine(i); }
    public void S11(bool a, bool b) { if (a && b) X(); else if (a && !b) Y(); }
    public void S12(bool a, bool b) { if (a) X(); else if (b) Y(); }
    public void S14(int a) { if (a == 1) { X(); return; } if (a == 2) { Y(); return; } X(); }
    public void S15(int a) { if (a == 1) X(); if (a == 2) Y(); }
    public int S16(int a) { if (a == -2) return 1; if (a < 0) return -1; X(); return 3; }
    public void S17(Patterns p) { if (p.Num == 1) X(); else if (p.Num == 2) Y(); }
    public void S18(Patterns p) { if (p.Flag) X(); else if (p.Num == 2) Y(); }
    public void S19(int a, int k) { if (a == k) X(); else if (a == 2) Y(); }
    public void S20(string a) { if (a == null) X(); else if (a == "y") Y(); }
    public void S21(string a) { if (a == null) X(); else if (a.Length == 1) Y(); }
    public void S22(int a) { if (a is 1 or 2) X(); else if (a == 3) Y(); }
    public int S25(int a) { return a == 1 ? 1 : (a == 2 ? 2 : throw new Exception()); }
    public void S26(int a) { if (a == 1) { X(); } else { if (a == 2) { Y(); } } }
    public int S27(double d) { return d < 0.0 ? 1 : (d > 0.0 ? 2 : 3); }
    public int S28(int a) { return a == 1 ? 1 : (a == 2 ? 2 : (a == 3 ? 5 : 3)); }
    public string S29(DayOfWeek d) { return d == DayOfWeek.Friday ? "a" : (d == DayOfWeek.Monday ? "b" : null); }
    public void S30(Patterns p) { if (p.Get2() == 1) X(); else if (p.Get2() == 2) Y(); }
}
public static class Ext { public static int Get2(this Patterns p)
{
    return 1;
} }
public class Loops
{
    private readonly List<int> _list = []; private readonly int[] _arr = new int[3];
    public bool L1() { foreach (var x in _list) { if (x == 1) return true; } return false; }
    public bool L2(IEnumerable<int> e) { foreach (var x in e) { if (x == 1) return true; } return false; }
    public bool L3(IEnumerable<int> e) { foreach (var x in e) { if (x == 1) return false; } return true; }
    public int L4(IEnumerable<int> e) { var s = 0; foreach (var x in e) s += x; return s; }
    public int L5(IEnumerable<int> e) { var s = 0; foreach (var x in e) { if (x > 1) s++; } return s; }
    public List<int> L6(IEnumerable<int> e) { var r = new List<int>(); foreach (var x in e) r.Add(x + 1); return r; }
    public List<int> L7(IEnumerable<int> e) { var r = new List<int>(); foreach (var x in e) { if (x > 1) r.Add(x); } return r; }
    public int L8(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) return x; } return 0; }
    public string L9(IEnumerable<string> e) { foreach (var x in e) { if (x.Length > 1) return x; } return null; }
    public void L10(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) { Console.WriteLine(x); } } }
    public void L11(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) continue; Console.WriteLine(x); } }
    public void L12(IEnumerable<int> e) { foreach (var x in e) { var y = x + 1; Console.WriteLine(y); } }
    public void L13(IEnumerable<int> e) { foreach (var x in e) Console.WriteLine(x); }
    public int L14() { var s = 0; foreach (var item in _arr) s += item; return s; }
    public void L15() { foreach (var item in _arr) { Console.WriteLine(item); } }
    public void L16() { foreach (var item in _list) { Console.WriteLine(item); } }
    public void L17() { for (var i = 0; i < _list.Count; i++) { Console.WriteLine(_list[i] + i); } }
    public void L18() { for (var i = 0; i < _arr.Length; i++) { _arr[i] = 1; } }
    public bool L19() { var ok = true; foreach (var x in _list) ok = x > 1 && ok; return ok; }
    public bool L20() { var ok = true; foreach (var x in _list) ok &= x > 1; return ok; }
    public void L21(List<string> t) { foreach (var x in _list) t.Add(x.ToString()); }
    public IEnumerable<int> L22(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) yield return x; } }
    public int L23(IEnumerable<int> e) { var m = 0; foreach (var x in e) { if (x > m) m = x; } return m; }
    public void L24(IEnumerable<int> e, Dictionary<int, int> d) { foreach (var x in e) { d[x] = 1; } }
    public int L25(IEnumerable<int> e) { var r = -1; foreach (var x in e) { if (x > 1) { r = x; break; } } return r; }
    public void L26(IEnumerable<List<int>> e) { foreach (var x in e) { foreach (var y in x) { Console.WriteLine(y); } } }
    public int L27(IEnumerable<string> e) { var s = 0; foreach (var x in e) { s += x.Length; } return s; }
    public long L28(IEnumerable<int> e) { long s = 0; foreach (var x in e) { s += x; } return s; }
    public int L29(IEnumerable<int> e) { var s = 1; foreach (var x in e) { s *= x; } return s; }
    public void L30(IEnumerable<object> e) { foreach (var x in e) { if (x is string s) Console.WriteLine(s); } }
    public void L31(IEnumerable<object> e) { foreach (var x in e) {  if (x is string s) Console.WriteLine(s); } }
}
