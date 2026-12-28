// rules: ArrangeRedundantParentheses ArrangeTypeMemberModifiers CA1002 CA1051 CA1062 CA1305 CA1822 ClassNeverInstantiated.Global ConvertIfStatementToReturnStatement ConvertIfStatementToSwitchStatement FieldCanBeMadeReadOnly.Local ForCanBeConvertedToForeach ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 IDE0019 IDE0022 IDE0040 IDE0044 IDE0046 IDE0048 IDE0060 IDE0078 IDE0160 InvertIf LoopCanBeConvertedToQuery MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MergeCastWithTypeCheck MergeIntoLogicalPattern MergeIntoNegatedPattern MergeIntoPattern MergeSequentialChecks RedundantIfElseBlock ReplaceWithStringIsNullOrEmpty SuggestVarOrType_BuiltInTypes UnassignedField.Global UnusedMember.Global UnusedParameter.Global UnusedType.Global UseCollectionExpression UsePatternMatching
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
namespace P; //~ IDE0160

public class Patterns //~ ClassNeverInstantiated.Global
{
    public string Text; public int Num; public Patterns Next; public bool Flag { get; set; } //~ CA1051 MemberCanBePrivate.Global UnassignedField.Global
    public bool M1(Patterns a) => a != null && a.Flag; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M2(Patterns a) => a != null && !a.Flag; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M3(Patterns a) => a != null && a.Num == 3; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M4(Patterns a) => a != null && a.Num > 3; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M5(Patterns a) => a.Num == 1 && a.Flag; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M6(Patterns a) => a.Num == 1 && a.Num != 2; //~ CA1062 CA1822 IDE0022 IDE0078 UnusedMember.Global
    public bool M7(int a) => a > 0 && a < 5; //~ CA1822 IDE0022 IDE0078 MergeIntoPattern UnusedMember.Global
    public bool M8(int a) => a >= 0 && a <= 5 && a != 3; //~ CA1822 IDE0022 IDE0078 MergeIntoPattern UnusedMember.Global
    public bool M9(int a) => a == 1 || a == 2; //~ CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public bool M10(int a) => a == 1 || a == 2 || a == 3; //~ CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public bool M11(int a) => a != 1 && a != 2; //~ CA1822 IDE0022 IDE0078 UnusedMember.Global
    public bool M12(int a) => a < 0 || a > 5; //~ CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public bool M13(Patterns a) => a == null || a.Flag; //~ CA1822 IDE0022 UnusedMember.Global
    public bool M14(Patterns a) => a == null || !a.Flag; //~ CA1822 IDE0022 MergeIntoNegatedPattern UnusedMember.Global
    public bool M15(Patterns a) => a == null || a.Num != 3; //~ CA1822 IDE0022 MergeIntoNegatedPattern UnusedMember.Global
    public bool M16(Patterns a) => a != null && a.Text != null; //~ CA1822 IDE0022 MergeIntoPattern MergeSequentialChecks UnusedMember.Global
    public bool M17(Patterns a) => a is { Num: 1 } && a.Flag; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M18(object a) => a is string && ((string)a).Length > 1; //~ CA1822 IDE0022 MergeCastWithTypeCheck UnusedMember.Global
    public bool M19(object a) => a is string s && s.Length > 1; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M20(Patterns a) => a != null && a.Next != null && a.Next.Flag; //~ CA1822 IDE0022 MergeIntoPattern MergeSequentialChecks UnusedMember.Global
    public bool M21(Patterns a, Patterns b) => a.Flag && b.Flag; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M22(Patterns a) => a.Flag && a.Next.Flag; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M23(int a, int b) => a > b && a < 5; //~ CA1822 IDE0022 UnusedMember.Global
    public bool M24(int a) => 0 < a && a < 5; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M25(Patterns a) => a.Flag && a.Num == 1; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M26(string a) => a != null && a.Length > 0; //~ CA1822 IDE0022 MergeIntoPattern ReplaceWithStringIsNullOrEmpty UnusedMember.Global
    public bool M27(string a) => a == null || a.Length == 0; //~ CA1822 IDE0022 ReplaceWithStringIsNullOrEmpty UnusedMember.Global
    public bool M28(string a) => a == null || a == ""; //~ CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern ReplaceWithStringIsNullOrEmpty UnusedMember.Global
    public bool M29(Patterns a) => a != null && a.Get() == 1; //~ CA1822 IDE0022 UnusedMember.Global
    public bool M30(double a) => a > 0.0 && a < 1.0; //~ CA1822 IDE0022 IDE0078 MergeIntoPattern UnusedMember.Global
    public bool M31(double a) => (a >= 0.0) && (a <= 1.0); //~ ArrangeRedundantParentheses CA1822 IDE0022 IDE0078 MergeIntoPattern UnusedMember.Global
    public bool M32(DayOfWeek a) => a == DayOfWeek.Friday || a == DayOfWeek.Monday; //~ IDE0022 UnusedMember.Global
    public bool M33(Patterns a) => a.Text == "x" || a.Text == "y"; //~ CA1062 CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public bool M34(Patterns a) => a.Get() == 1 || a.Get() == 2; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M35(Patterns a) => !(a != null && a.Flag); //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M36(Patterns a) => a.Flag && !a.Next.Flag && a.Num == 1; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M37(char c) => c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z'; //~ CA1822 IDE0022 IDE0048 MergeIntoPattern UnusedMember.Global
    public bool M39(Patterns a) => a is not null && a.Flag; //~ CA1822 IDE0022 UnusedMember.Global
    public bool M40(Patterns a) => a.Next != null && a.Next.Flag; //~ CA1062 CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M41(int? a) => a != null && a.Value > 1; //~ CA1822 IDE0022 MergeIntoPattern MergeSequentialChecks UnusedMember.Global
    public bool M42(int? a) => a.HasValue && a.Value > 1; //~ CA1822 IDE0022 MergeIntoPattern MergeSequentialChecks UnusedMember.Global
    public bool M43(Patterns a) { if (a != null && a.Flag) { a.Flag = false; return true; } return false; } //~ CA1822 InvertIf MergeIntoPattern UnusedMember.Global
    public bool M44(Patterns a) => a != null && a.Flag && a.Num == 1; //~ CA1822 IDE0022 MergeIntoPattern UnusedMember.Global
    public bool M45(Patterns a) => a.Text.Length == 1 && a.Num == 1; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M46(Patterns a, bool q) => q && a.Num == 1 && a.Flag; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M47(int[] a) => a.Length > 0 && a[0] == 1; //~ CA1062 CA1822 IDE0022 UnusedMember.Global
    public bool M48(Patterns a) => a.Num > 1 && a.Num < 5; //~ CA1062 CA1822 IDE0022 IDE0078 MergeIntoPattern UnusedMember.Global
    public bool M49(Patterns a) => a.Num == 1 || a.Num == 5; //~ CA1062 CA1822 IDE0022 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public bool M50(Patterns a) => a.Next.Num != 1 && a.Next.Num != 5; //~ CA1062 CA1822 IDE0022 IDE0078 UnusedMember.Global
    int Get() => 1; //~ ArrangeTypeMemberModifiers CA1822 IDE0022 IDE0040 MemberCanBeMadeStatic.Local
}
public class Ifs //~ UnusedType.Global
{
    void X() { } void Y() { } //~ ArrangeTypeMemberModifiers CA1822 IDE0040 MemberCanBeMadeStatic.Local
    public void S1(int a) { if (a == 1) X(); else if (a == 2) Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S2(int a) { if (a == 1) X(); else if (a == 2) Y(); else X(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S3(int a) { if (a == 1) { X(); } else if (a == 2) { Y(); } else if (a == 3) { X(); } } //~ ConvertIfStatementToSwitchStatement UnusedMember.Global
    public int S4(int a) { if (a == 1) return 1; if (a == 2) return 2; return 3; } //~ CA1822 ConvertIfStatementToReturnStatement ConvertIfStatementToSwitchStatement IDE0011 IDE0046 UnusedMember.Global
    public int S5(int a) { if (a < 1) return 1; else if (a > 2) return 2; else return 3; } //~ CA1822 ConvertIfStatementToSwitchStatement IDE0011 IDE0046 RedundantIfElseBlock UnusedMember.Global
    public void S6(int a) { if (a < 1) a = 1; else if (a > 5) a = 5; Console.WriteLine(a); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S7(int a, int b) { if (a == 1) X(); else if (b == 2) Y(); } //~ IDE0011 UnusedMember.Global
    public void S8(string a) { if (a == "x") X(); else if (a == "y") Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S9(object a) { if (a is string) X(); else if (a is int) Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S10(object a) { if (a is string s) Console.WriteLine(s); else if (a is int i) Console.WriteLine(i); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S11(bool a, bool b) { if (a && b) X(); else if (a && !b) Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S12(bool a, bool b) { if (a) X(); else if (b) Y(); } //~ IDE0011 UnusedMember.Global
    public void S14(int a) { if (a == 1) { X(); return; } if (a == 2) { Y(); return; } X(); } //~ ConvertIfStatementToSwitchStatement UnusedMember.Global
    public void S15(int a) { if (a == 1) X(); if (a == 2) Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public int S16(int a) { if (a == -2) return 1; if (a < 0) return -1; X(); return 3; } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S17(Patterns p) { if (p.Num == 1) X(); else if (p.Num == 2) Y(); } //~ CA1062 ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S18(Patterns p) { if (p.Flag) X(); else if (p.Num == 2) Y(); } //~ CA1062 IDE0011 UnusedMember.Global
    public void S19(int a, int k) { if (a == k) X(); else if (a == 2) Y(); } //~ IDE0011 UnusedMember.Global
    public void S20(string a) { if (a == null) X(); else if (a == "y") Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 UnusedMember.Global
    public void S21(string a) { if (a == null) X(); else if (a.Length == 1) Y(); } //~ IDE0011 UnusedMember.Global
    public void S22(int a) { if (a == 1 || a == 2) X(); else if (a == 3) Y(); } //~ ConvertIfStatementToSwitchStatement IDE0011 IDE0078 MergeIntoLogicalPattern UnusedMember.Global
    public int S25(int a) { if (a == 1) return 1; else if (a == 2) return 2; throw new Exception(); } //~ ConvertIfStatementToSwitchStatement IDE0011 RedundantIfElseBlock UnusedMember.Global
    public void S26(int a) { if (a == 1) { X(); } else { if (a == 2) { Y(); } } } //~ ConvertIfStatementToSwitchStatement UnusedMember.Global
    public int S27(double d) { if (d < 0.0) { return 1; } else if (d > 0.0) { return 2; } return 3; } //~ CA1822 ConvertIfStatementToSwitchStatement RedundantIfElseBlock UnusedMember.Global
    public int S28(int a) { if (a == 1) return 1; if (a == 2) return 2; if (a == 3) return 5; return 3; } //~ CA1822 ConvertIfStatementToReturnStatement ConvertIfStatementToSwitchStatement IDE0011 IDE0046 UnusedMember.Global
    public string S29(DayOfWeek d) { if (d == DayOfWeek.Friday) return "a"; if (d == DayOfWeek.Monday) return "b"; return null; } //~ ConvertIfStatementToReturnStatement IDE0011 IDE0046 UnusedMember.Global
    public void S30(Patterns p) { if (p.Get2() == 1) X(); else if (p.Get2() == 2) Y(); } //~ IDE0011 UnusedMember.Global
}
public static class Ext { public static int Get2(this Patterns p) => 1; } //~ IDE0022 IDE0060 UnusedParameter.Global
public class Loops //~ UnusedType.Global
{
    List<int> _list = new(); int[] _arr = new int[3]; //~ ArrangeTypeMemberModifiers FieldCanBeMadeReadOnly.Local IDE0040 IDE0044 UseCollectionExpression
    public bool L1() { foreach (var x in _list) { if (x == 1) return true; } return false; } //~ ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 UnusedMember.Global
    public bool L2(IEnumerable<int> e) { foreach (var x in e) { if (x == 1) return true; } return false; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public bool L3(IEnumerable<int> e) { foreach (var x in e) { if (x == 1) return false; } return true; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public int L4(IEnumerable<int> e) { int s = 0; foreach (var x in e) s += x; return s; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public int L5(IEnumerable<int> e) { int s = 0; foreach (var x in e) { if (x > 1) s++; } return s; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public List<int> L6(IEnumerable<int> e) { var r = new List<int>(); foreach (var x in e) r.Add(x + 1); return r; } //~ CA1002 CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public List<int> L7(IEnumerable<int> e) { var r = new List<int>(); foreach (var x in e) { if (x > 1) r.Add(x); } return r; } //~ CA1002 CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public int L8(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) return x; } return 0; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public string L9(IEnumerable<string> e) { foreach (var x in e) { if (x.Length > 1) return x; } return null; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public void L10(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) { Console.WriteLine(x); } } } //~ CA1062 IDE0008 UnusedMember.Global
    public void L11(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) continue; Console.WriteLine(x); } } //~ CA1062 IDE0008 IDE0011 UnusedMember.Global
    public void L12(IEnumerable<int> e) { foreach (var x in e) { var y = x + 1; Console.WriteLine(y); } } //~ CA1062 IDE0008 UnusedMember.Global
    public void L13(IEnumerable<int> e) { foreach (var x in e) Console.WriteLine(x); } //~ CA1062 IDE0008 IDE0011 UnusedMember.Global
    public int L14() { int s = 0; for (int i = 0; i < _arr.Length; i++) s += _arr[i]; return s; } //~ ForCanBeConvertedToForeach IDE0011 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L15() { for (int i = 0; i < _arr.Length; i++) { Console.WriteLine(_arr[i]); } } //~ ForCanBeConvertedToForeach SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L16() { for (int i = 0; i < _list.Count; i++) { Console.WriteLine(_list[i]); } } //~ ForCanBeConvertedToForeach SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L17() { for (int i = 0; i < _list.Count; i++) { Console.WriteLine(_list[i] + i); } } //~ SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L18() { for (int i = 0; i < _arr.Length; i++) { _arr[i] = 1; } } //~ SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public bool L19() { bool ok = true; foreach (var x in _list) ok = x > 1 && ok; return ok; } //~ ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public bool L20() { bool ok = true; foreach (var x in _list) ok &= x > 1; return ok; } //~ ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L21(List<string> t) { foreach (var x in _list) t.Add(x.ToString()); } //~ CA1002 CA1062 CA1305 ForeachCanBeConvertedToQueryUsingAnotherGetEnumerator IDE0008 IDE0011 UnusedMember.Global
    public IEnumerable<int> L22(IEnumerable<int> e) { foreach (var x in e) { if (x > 1) yield return x; } } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery UnusedMember.Global
    public int L23(IEnumerable<int> e) { int m = 0; foreach (var x in e) { if (x > m) m = x; } return m; } //~ CA1062 CA1822 IDE0008 IDE0011 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L24(IEnumerable<int> e, Dictionary<int, int> d) { foreach (var x in e) { d[x] = 1; } } //~ CA1062 CA1822 IDE0008 UnusedMember.Global
    public int L25(IEnumerable<int> e) { int r = -1; foreach (var x in e) { if (x > 1) { r = x; break; } } return r; } //~ CA1062 CA1822 IDE0008 InvertIf SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L26(IEnumerable<List<int>> e) { foreach (var x in e) { foreach (var y in x) { Console.WriteLine(y); } } } //~ CA1062 IDE0008 UnusedMember.Global
    public int L27(IEnumerable<string> e) { int s = 0; foreach (var x in e) { s += x.Length; } return s; } //~ CA1062 CA1822 IDE0008 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public long L28(IEnumerable<int> e) { long s = 0; foreach (var x in e) { s += x; } return s; } //~ CA1062 CA1822 IDE0008 LoopCanBeConvertedToQuery UnusedMember.Global
    public int L29(IEnumerable<int> e) { int s = 1; foreach (var x in e) { s *= x; } return s; } //~ CA1062 CA1822 IDE0008 LoopCanBeConvertedToQuery SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void L30(IEnumerable<object> e) { foreach (var x in e) { if (x is string s) Console.WriteLine(s); } } //~ CA1062 IDE0008 IDE0011 UnusedMember.Global
    public void L31(IEnumerable<object> e) { foreach (var x in e) { var s = x as string; if (s != null) Console.WriteLine(s); } } //~ CA1062 IDE0008 IDE0011 IDE0019 UnusedMember.Global UsePatternMatching
}
