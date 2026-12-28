// rules: AccessToDisposedClosure AccessToModifiedClosure ArrangeAccessorOwnerBody ArrangeNullCheckingPattern ArrangeObjectCreationWhenTypeEvident ArrangeThisQualifier ArrangeTypeMemberModifiers BaseObjectEqualsIsObjectEquals BaseObjectGetHashCodeCallInGetHashCode CA1002 CA1034 CA1051 CA1052 CA1062 CA1305 CA1310 CA1725 CA1815 CA1816 CA1822 CA1825 CA1854 CA1864 CA2201 CA2211 CS0162 CS0169 CS0414 CS0649 CanSimplifyDictionaryLookupWithTryAdd CanSimplifyDictionaryLookupWithTryGetValue CollectionNeverQueried.Local ConvertSwitchStatementToSwitchExpression ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToConstant.Local ConvertToExtensionBlock ConvertToLocalFunction ConvertToPrimaryConstructor ConvertTypeCheckPatternToNullCheck ConvertTypeCheckToNullCheck FieldCanBeMadeReadOnly.Local IDE0008 IDE0010 IDE0011 IDE0019 IDE0020 IDE0021 IDE0022 IDE0027 IDE0028 IDE0032 IDE0037 IDE0039 IDE0040 IDE0044 IDE0051 IDE0052 IDE0056 IDE0058 IDE0059 IDE0060 IDE0061 IDE0062 IDE0063 IDE0066 IDE0090 IDE0160 IDE0180 IDE0200 IDE0300 IDE0301 IDE1006 InconsistentNaming InlineTemporaryVariable LocalVariableHidesMember MemberCanBeMadeStatic.Global MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MemberCanBeProtected.Global MemberHidesStaticFromOuterClass MergeCastWithTypeCheck MergeIntoPattern MoveLocalFunctionAfterJumpStatement NonReadonlyMemberInGetHashCode NotAccessedField.Global NotAccessedField.Local NotAccessedPositionalProperty.Global ParameterHidesMember RedundantAnonymousTypePropertyName RedundantAssignment RedundantCheckBeforeAssignment RedundantEmptySwitchSection RedundantExplicitArrayCreation RedundantExtendsListEntry RedundantToStringCallForValueType RedundantTypeDeclarationBody ReplaceWithFieldKeyword SuggestVarOrType_BuiltInTypes SwapViaDeconstruction UnusedAutoPropertyAccessor.Global UnusedMember.Global UnusedMember.Local UnusedMethodReturnValue.Local UnusedParameter.Global UnusedParameter.Local UnusedType.Global UseCollectionExpression UseIndexFromEndExpression UseNegatedPatternMatching UsePatternMatching ValueParameterNotUsed VirtualMemberCallInConstructor
using System.Collections.Generic;
using System;
using System.IO;
using System.Threading.Tasks;
namespace P2; //~ IDE0160
public class Coll //~ UnusedType.Global
{
    List<int> a = new List<int>(); List<int> b = new(); int[] c = new int[0]; int[] d = new int[] { 1, 2 }; int[] e = { 1 }; List<int> f = new List<int> { 1, 2 }; List<int> g = new List<int>(10); //~ ArrangeObjectCreationWhenTypeEvident ArrangeTypeMemberModifiers CA1825 IDE0028 IDE0040 IDE0051 IDE0090 IDE0300 InconsistentNaming RedundantExplicitArrayCreation UnusedMember.Local UseCollectionExpression
    IEnumerable<int> h = new List<int>(); IList<int> i = new List<int>(); HashSet<int> j = new HashSet<int>(); Dictionary<int, int> k = new Dictionary<int, int>(); Queue<int> l = new Queue<int>(); Stack<int> m = new Stack<int>(); //~ ArrangeObjectCreationWhenTypeEvident ArrangeTypeMemberModifiers IDE0028 IDE0040 IDE0051 IDE0090 InconsistentNaming UnusedMember.Local UseCollectionExpression
    int[] n = Array.Empty<int>(); IEnumerable<int> o = Enumerable.Empty<int>(); HashSet<int> p = new HashSet<int>(StringComparer.Ordinal.GetHashCode()); SortedSet<int> q = new(); List<int> r = new List<int>(new[] { 1 }); IReadOnlyList<int> s = new List<int>(); IReadOnlyList<int> t = new int[] { 1 }; //~ ArrangeObjectCreationWhenTypeEvident ArrangeTypeMemberModifiers IDE0028 IDE0040 IDE0051 IDE0090 IDE0301 InconsistentNaming RedundantExplicitArrayCreation UnusedMember.Local UseCollectionExpression
    LinkedList<int> u = new(); System.Collections.ObjectModel.Collection<int> v = new(); IEnumerable<int> w = new[] { 1 }; int[][] x = new int[][] { new int[] { 1 } }; Span<int> y => new int[] { 1 }; HashSet<string> z = new HashSet<string> { "a" }; //~ ArrangeObjectCreationWhenTypeEvident ArrangeTypeMemberModifiers CA1822 IDE0028 IDE0040 IDE0051 IDE0090 IDE0300 IDE1006 InconsistentNaming RedundantExplicitArrayCreation UnusedMember.Local UseCollectionExpression
    public List<int> R() { return new List<int>(); } public int[] R2() => new int[] { 1 }; public int[] R3() => new int[3]; public int[] R4() => Array.Empty<int>(); public List<int> R5() => new() { 1 }; //~ CA1002 CA1822 IDE0022 IDE0028 IDE0300 IDE0301 RedundantExplicitArrayCreation UnusedMember.Global UseCollectionExpression
    public List<int> R6(List<int> x) => x.ToList(); public List<int> R7(int[] x) => new List<int>(x); public IEnumerable<int> R8() { return new int[] { 1 }; } //~ ArrangeObjectCreationWhenTypeEvident CA1002 CA1062 CA1822 IDE0022 IDE0028 IDE0090 ParameterHidesMember RedundantExplicitArrayCreation UnusedMember.Global UseCollectionExpression
}
public class Stat { public static void A() { } public static int B; } //~ CA1052 CA2211 UnusedMember.Global
public class Outer { public static int Same; public const int C = 1; public class Inner { public int Same; public int C; } } //~ CA1034 CA1051 CA1052 CA2211 MemberHidesStaticFromOuterClass UnusedMember.Global UnusedType.Global
public class Statics //~ UnusedType.Global
{
    int _f; int _notRead; readonly int _ro; static int _st; int _readOnlyInCtor; //~ ArrangeTypeMemberModifiers CS0414 CS0649 FieldCanBeMadeReadOnly.Local IDE0032 IDE0040 IDE0044 IDE0052 NotAccessedField.Local
    public Statics(int x) { _f = x; _ro = x; _notRead = 1; _readOnlyInCtor = _f; }
    public int A(int x) => x; private int B(int x) => x; internal int C(int x) => x; public int D => _f; public int E => 1; private int F => _st; public virtual int G() => 1; //~ CA1822 ConvertToAutoPropertyWhenPossible IDE0022 MemberCanBeMadeStatic.Local UnusedMember.Global
    public int H(int unused) => 1; private int I(int unused) { return B(1) + F; } public void J() { I(1); } //~ CA1822 IDE0022 IDE0058 IDE0060 UnusedMember.Global UnusedMethodReturnValue.Local UnusedParameter.Global UnusedParameter.Local
    public override int GetHashCode() => _f ^ base.GetHashCode(); public override bool Equals(object o) => base.Equals(o); //~ BaseObjectEqualsIsObjectEquals BaseObjectGetHashCodeCallInGetHashCode CA1725 IDE0022 NonReadonlyMemberInGetHashCode
}
public class VBase { public VBase() { V(); Console.WriteLine(P); this.V(); N(); } public virtual void V() { } public virtual int P { get; set; } public void N() { } } //~ ArrangeThisQualifier CA1822 MemberCanBeMadeStatic.Global MemberCanBePrivate.Global MemberCanBeProtected.Global UnusedAutoPropertyAccessor.Global UnusedType.Global VirtualMemberCallInConstructor
public class Prim { private readonly int _a; private readonly string _b; public Prim(int a, string b) { _a = a; _b = b; } public override string ToString() => _a + _b; } //~ ConvertToPrimaryConstructor IDE0022 UnusedType.Global
public class Prim2 { public int A { get; } public Prim2(int a) { A = a; } } //~ ConvertToPrimaryConstructor UnusedAutoPropertyAccessor.Global UnusedType.Global
public class Prim3 { private readonly int _a; public Prim3(int a) { _a = a; Console.WriteLine(); } public int G() => _a; } //~ IDE0022 UnusedMember.Global UnusedType.Global
public class Prim5 { private readonly int _a; public Prim5(int a) { if (a < 0) throw new Exception(); _a = a; } public int G() => _a; } //~ CA2201 IDE0011 IDE0022 UnusedMember.Global UnusedType.Global
public class Prim6 { private readonly int _a; public Prim6(int a) => _a = a; public int G() => _a; } //~ ConvertToPrimaryConstructor IDE0021 IDE0022 MemberCanBeProtected.Global UnusedMember.Global
public class Prim7 : Prim6 { public Prim7(int a) : base(a) { } } //~ ConvertToPrimaryConstructor UnusedType.Global
public class Prim8 { private int _a; public Prim8(int a) { _a = a + 1; } public int G() => _a++; } //~ ConvertToPrimaryConstructor IDE0022 UnusedMember.Global UnusedType.Global
public struct Prim9 { public int A; public Prim9(int a) { A = a; } } //~ CA1051 CA1815 ConvertToPrimaryConstructor NotAccessedField.Global UnusedType.Global
public class Prim10 { public Prim10(int a) { } } //~ IDE0060 UnusedParameter.Local UnusedType.Global
public class Fld { int _x; public int X { get => _x; set { _x = value; Console.WriteLine(); } } int _y; public int Y { get { return _y; } set { _y = value; } } int _z; public int Z { get => _z; set { if (_z != value) _z = value; } } int _w; public int W { get => _w; set { if (value > 1) _w = value; } } public void Q() { _w = 1; } string _lazy; public string Lazy => _lazy ??= "x"; } //~ ArrangeAccessorOwnerBody ArrangeTypeMemberModifiers ConvertToAutoProperty IDE0011 IDE0027 IDE0032 IDE0040 RedundantCheckBeforeAssignment ReplaceWithFieldKeyword UnusedMember.Global UnusedType.Global
public class Misc //~ UnusedType.Global
{
    public int Swap(int a, int b) { int t = a; a = b; b = t; return a - b; } //~ CA1822 IDE0180 SuggestVarOrType_BuiltInTypes SwapViaDeconstruction UnusedMember.Global
    public int Last(int[] a, List<int> l) => a[a.Length - 1] + l[l.Count - 1] + a[a.Length - 2] + "x"[0]; //~ CA1002 CA1062 CA1822 IDE0022 IDE0056 UnusedMember.Global UseIndexFromEndExpression
    public void Sw(int a) { switch (a) { case 1: Console.WriteLine(); break; default: break; } switch (a) { case 1: Console.WriteLine(); break; case 2: break; } switch (a) { case 1: Console.WriteLine(); break; default: return; } } //~ CA1822 IDE0010 RedundantEmptySwitchSection UnusedMember.Global
    public int Sw2(int a) { switch (a) { case 1: return 1; case 2: return 2; default: return 3; } } //~ CA1822 ConvertSwitchStatementToSwitchExpression IDE0066 UnusedMember.Global
    public int Sw3(int a) { int r; switch (a) { case 1: r = 1; break; default: r = 2; break; } return r; } //~ CA1822 ConvertSwitchStatementToSwitchExpression IDE0066 UnusedMember.Global
    public int Sw4(int a) { switch (a) { case 1: return 1; case 2: Console.WriteLine(); return 2; default: return 3; } } //~ CA1822 UnusedMember.Global
    public object An(Misc m) { var Num = 1; return new { Num = Num, Q = m.Pr, Pr = m.Pr }; } public int Pr => 1; //~ CA1062 CA1822 ConvertToConstant.Local IDE0008 IDE0037 InconsistentNaming MemberCanBeMadeStatic.Global MemberCanBePrivate.Global RedundantAnonymousTypePropertyName UnusedMember.Global
    public int Tmp(int a) { var t = a + 1; return t; } //~ CA1822 IDE0008 UnusedMember.Global
    public int Tmp2(int a) { var t = a + 1; Console.WriteLine(t); return 1; } //~ CA1822 IDE0008 UnusedMember.Global
    public int Tmp3(int a) { int t = a; return t + 1; } //~ CA1822 InlineTemporaryVariable SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public int Tmp4(int a) { int t = 0; t = a; return t; } //~ CA1822 IDE0059 RedundantAssignment SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void Dict(Dictionary<int, int> d) { if (!d.ContainsKey(1)) d.Add(1, 2); if (!d.ContainsKey(1)) { d[1] = 2; } if (d.ContainsKey(1)) Console.WriteLine(d[1]); } //~ CA1062 CA1822 CA1854 CA1864 CanSimplifyDictionaryLookupWithTryAdd CanSimplifyDictionaryLookupWithTryGetValue IDE0011 UnusedMember.Global
    public void Hid(int v) { Action<int> f = x => { Console.WriteLine(x); }; f(v); } //~ CA1822 ConvertToLocalFunction IDE0039 IDE0200 UnusedMember.Global
    public int Prop { get => 1; set { } } public event EventHandler Ev { add { } remove { } } //~ CA1822 UnusedMember.Global ValueParameterNotUsed
    public bool Nul(string a) => a is string; public bool Nul2(string a) => a is string s && s.Length > 1; public bool Nul3(string a) => a is { }; public bool Nul4(string a) => a is object; //~ ArrangeNullCheckingPattern CA1822 ConvertTypeCheckPatternToNullCheck ConvertTypeCheckToNullCheck IDE0022 InlineTemporaryVariable MergeIntoPattern UnusedMember.Global
    public void Clo() { var acts = new List<Action>(); for (int i = 0; i < 3; i++) acts.Add(() => Console.WriteLine(i)); int z = 1; acts.Add(() => Console.WriteLine(z)); z = 2; using (var ms = new MemoryStream()) { acts.Add(() => ms.Flush()); } } //~ AccessToDisposedClosure AccessToModifiedClosure CA1822 CollectionNeverQueried.Local IDE0008 IDE0011 IDE0063 SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public int LocF(int a) { return Loc(a); int Loc(int b) => b; } public int LocF2(int a) { int Loc(int b) => b; return Loc(a); } public int LocF3(int a) { int q = 1; int Loc(int b) => b; q++; return Loc(a) + q; } //~ CA1822 IDE0061 IDE0062 MoveLocalFunctionAfterJumpStatement SuggestVarOrType_BuiltInTypes UnusedMember.Global
    public void Cast(object o) { var s = o as string; if (s != null) Console.WriteLine(s); if (o is string) { var t = (string)o; Console.WriteLine(t); } string u = o as string; if (u == null) return; Console.WriteLine(u); } //~ CA1822 IDE0008 IDE0011 IDE0019 IDE0020 MergeCastWithTypeCheck SuggestVarOrType_BuiltInTypes UnusedMember.Global UseNegatedPatternMatching UsePatternMatching
    public Task Aw2(Stream s) { s.Flush(); return Task.CompletedTask; } //~ CA1062 CA1822 UnusedMember.Global
    public void Unr() { return; Console.WriteLine(); } public int Unr2() { throw new Exception(); return 1; } //~ CA1822 CA2201 CS0162 UnusedMember.Global
    public string Cul(int a, double d) => a.ToString() + d.ToString() + string.Format("{0}", d) + $"{d}" + "a".ToLower() + "a".IndexOf("b") + "a".StartsWith("b") + int.Parse("1"); //~ CA1305 CA1310 CA1822 IDE0022 RedundantToStringCallForValueType UnusedMember.Global
}
public class Ext1 : Stat, IDisposable, IExt { public void Dispose() { } } public interface IExt : IDisposable { } public class ObjB : object { } public class EmptyBody { } public record RB(int A) { } public struct SB { } //~ CA1816 InconsistentNaming NotAccessedPositionalProperty.Global RedundantExtendsListEntry RedundantTypeDeclarationBody UnusedType.Global
public class Hide { int field1; public void M(int field1) { int Prop = field1; Console.WriteLine(Prop); } public int Prop; } //~ ArrangeTypeMemberModifiers CA1051 CA1822 CS0169 IDE0040 IDE0051 InconsistentNaming InlineTemporaryVariable LocalVariableHidesMember ParameterHidesMember SuggestVarOrType_BuiltInTypes UnusedMember.Global UnusedType.Global
public static class Exts { public static int E1(this string s) => 1; public static int E2(this string s, int a) => a; } //~ ConvertToExtensionBlock IDE0022 IDE0060 UnusedMember.Global UnusedParameter.Global UnusedType.Global
public class Commented //~ UnusedType.Global
{
    public int[] Powers = new int[] { //~ CA1051 IDE0300 RedundantExplicitArrayCreation UnusedMember.Global UseCollectionExpression
        1, // one
        10, // ten
    };
    public int[] Last = new int[] { //~ CA1051 IDE0300 RedundantExplicitArrayCreation UnusedMember.Global UseCollectionExpression
        1, 10 // ten };
    };
}
