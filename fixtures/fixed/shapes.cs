// rules: AccessToDisposedClosure AccessToModifiedClosure ArrangeAccessorOwnerBody ArrangeNullCheckingPattern ArrangeObjectCreationWhenTypeEvident ArrangeThisQualifier ArrangeTypeMemberModifiers BaseObjectEqualsIsObjectEquals BaseObjectGetHashCodeCallInGetHashCode CA1002 CA1034 CA1051 CA1052 CA1062 CA1305 CA1310 CA1725 CA1815 CA1816 CA1822 CA1825 CA1854 CA1864 CA2201 CA2211 CS0162 CS0169 CS0414 CS0649 CanSimplifyDictionaryLookupWithTryAdd CanSimplifyDictionaryLookupWithTryGetValue CollectionNeverQueried.Local ConvertSwitchStatementToSwitchExpression ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToConstant.Local ConvertToExtensionBlock ConvertToLocalFunction ConvertToPrimaryConstructor ConvertTypeCheckPatternToNullCheck ConvertTypeCheckToNullCheck FieldCanBeMadeReadOnly.Local IDE0008 IDE0010 IDE0011 IDE0019 IDE0020 IDE0021 IDE0022 IDE0027 IDE0028 IDE0032 IDE0037 IDE0039 IDE0040 IDE0044 IDE0051 IDE0052 IDE0056 IDE0058 IDE0059 IDE0060 IDE0061 IDE0062 IDE0063 IDE0066 IDE0090 IDE0160 IDE0180 IDE0200 IDE0300 IDE0301 IDE1006 InconsistentNaming InlineTemporaryVariable LocalVariableHidesMember MemberCanBeMadeStatic.Global MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MemberCanBeProtected.Global MemberHidesStaticFromOuterClass MergeCastWithTypeCheck MergeIntoPattern MoveLocalFunctionAfterJumpStatement NonReadonlyMemberInGetHashCode NotAccessedField.Global NotAccessedField.Local NotAccessedPositionalProperty.Global ParameterHidesMember RedundantAnonymousTypePropertyName RedundantAssignment RedundantCheckBeforeAssignment RedundantEmptySwitchSection RedundantExplicitArrayCreation RedundantExtendsListEntry RedundantToStringCallForValueType RedundantTypeDeclarationBody ReplaceWithFieldKeyword SuggestVarOrType_BuiltInTypes SwapViaDeconstruction UnusedAutoPropertyAccessor.Global UnusedMember.Global UnusedMember.Local UnusedMethodReturnValue.Local UnusedParameter.Global UnusedParameter.Local UnusedType.Global UseCollectionExpression UseIndexFromEndExpression UseNegatedPatternMatching UsePatternMatching ValueParameterNotUsed VirtualMemberCallInConstructor
using System.Collections.Generic;
using System;
using System.IO;
using System.Threading.Tasks;
namespace P2;
public class Coll
{
    private List<int> a = []; private List<int> b = []; private int[] _c = []; private int[] _d = [1, 2]; private int[] _e = [1]; private List<int> _f = [1, 2]; private List<int> _g = new(10);
    private IEnumerable<int> _h = new List<int>(); private IList<int> _i = new List<int>(); private HashSet<int> _j = []; private Dictionary<int, int> _k = []; private Queue<int> _l = new(); private Stack<int> _m = new();
    private int[] _n = []; private IEnumerable<int> _o = Enumerable.Empty<int>(); private HashSet<int> _p = new(StringComparer.Ordinal.GetHashCode()); private SortedSet<int> _q = []; private List<int> _r = new(new[] { 1 }); private IReadOnlyList<int> _s = new List<int>(); private IReadOnlyList<int> _t = [1];
    private LinkedList<int> _u = new(); private System.Collections.ObjectModel.Collection<int> _v = []; private IEnumerable<int> w = [1]; private int[][] x = [new [] { 1 }];  private HashSet<string> _z = ["a"];
    public List<int> R() { return []; } public int[] R2()
    {
        return [1];
    } public int[] R3()
    {
        return new int[3];
    } public int[] R4()
    {
        return [];
    } public List<int> R5()
    {
        return [1];
    }
    public List<int> R6(List<int> x)
    {
        return x.ToList();
    } public List<int> R7(int[] x)
    {
        return new List<int>(x);
    } public IEnumerable<int> R8() { return [1]; }
}
public class Stat { public static void A() { } public static int B; }
public class Outer { public static int Same; public const int C = 1; public class Inner { public int Same; public int C; } }
public class Statics
{
     private int _notRead; private readonly int _ro;  private int _readOnlyInCtor;
    public Statics(int x) { D = x; _ro = x; _notRead = 1; _readOnlyInCtor = D; }
    public int A(int x)
    {
        return x;
    } private static int B(int x)
    {
        return x;
    } internal int C(int x)
    {
        return x;
    } public int D { get; private set; } public int E => 1; private static int F { get; private set; } public virtual int G()
    {
        return 1;
    }
    public int H(int unused)
    {
        return 1;
    } private static int I(int unused) { return B(1) + F; } public void J() { _ = I(1); }
    public override int GetHashCode()
    {
        return D ^ base.GetHashCode();
    } public override bool Equals(object o)
    {
        return base.Equals(o);
    }
}
public class VBase { public VBase() { V(); Console.WriteLine(P); V(); N(); } public virtual void V() { } public virtual int P { get; set; } public void N() { } }
public class Prim(int a, string b) { private readonly int _a = a; private readonly string _b = b;  public override string ToString()
{
    return _a + _b;
} }
public class Prim2(int a) { public int A { get; } = a;  }
public class Prim3 { private readonly int _a; public Prim3(int a) { _a = a; Console.WriteLine(); } public int G()
{
    return _a;
} }
public class Prim5 { private readonly int _a; public Prim5(int a) { if (a < 0) throw new Exception(); _a = a; } public int G()
{
    return _a;
} }
public class Prim6(int a) { private readonly int _a = a;  public int G()
{
    return _a;
} }
public class Prim7(int a) : Prim6(a);
public class Prim8(int a) { private int _a = a + 1;  public int G()
{
    return _a++;
} }
public struct Prim9(int a) { public int A = a;  }
public class Prim10 { public Prim10(int a) { } }
public class Fld {  public int X { get => field; set { field = value; Console.WriteLine(); } }  public int Y { get; set; }  public int Z { get => field; set => field = value; } private int _w; public int W { get => _w; set { if (value > 1) _w = value; } } public void Q() { _w = 1; }  public string Lazy => field ??= "x"; }
public class Misc
{
    public int Swap(int a, int b) { (a, b) = (b, a); return a - b; }
    public int Last(int[] a, List<int> l)
    {
        return a[^1] + l[^1] + a[^2] + "x"[0];
    }
    public void Sw(int a) { switch (a) { case 1: Console.WriteLine(); break;  } switch (a) { case 1: Console.WriteLine(); break; case 2: break; } switch (a) { case 1: Console.WriteLine(); break; default: return; } }
    public int Sw2(int a) { return a switch
    {
        1 => 1,
        2 => 2,
        _ => 3,
    }; }
    public int Sw3(int a) { int r; r = a switch
    {
        1 => 1,
        _ => 2,
    }; return r; }
    public int Sw4(int a) { switch (a) { case 1: return 1; case 2: Console.WriteLine(); return 2; default: return 3; } }
    public object An(Misc m) { const int Num = 1; return new { Num, Q = m.Pr, m.Pr }; } public int Pr => 1;
    public int Tmp(int a) { var t = a + 1; return t; }
    public int Tmp2(int a) { var t = a + 1; Console.WriteLine(t); return 1; }
    public int Tmp3(int a) {  return a + 1; }
    public int Tmp4(int a) { int t; t = a; return t; }
    public void Dict(Dictionary<int, int> d) { _ = d.TryAdd(1, 2); _ = d.TryAdd(1, 2); if (d.TryGetValue(1, out var value1)) Console.WriteLine(value1); }
    public void Hid(int v) { static void f(int x) { Console.WriteLine(x); } f(v); }
    public int Prop { get => 1; set { } } public event EventHandler Ev { add { } remove { } }
    public bool Nul(string a)
    {
        return a is not null;
    } public bool Nul2(string a)
    {
        return a is { } s && s.Length > 1;
    } public bool Nul3(string a)
    {
        return a is not null;
    } public bool Nul4(string a)
    {
        return a is not null;
    }
    public void Clo() { var acts = new List<Action>(); for (var i = 0; i < 3; i++) acts.Add(() => Console.WriteLine(i)); var z = 1; acts.Add(() => Console.WriteLine(z)); z = 2; using (var ms = new MemoryStream()) { acts.Add(() => ms.Flush()); } }
    public int LocF(int a) { return Loc(a); static int Loc(int b)
    {
        return b;
    } } public int LocF2(int a) { static int Loc(int b)
    {
        return b;
    } return Loc(a); } public int LocF3(int a) { var q = 1; static int Loc(int b)
    {
        return b;
    } q++; return Loc(a) + q; }
    public void Cast(object o) {  if (o is string s) Console.WriteLine(s); if (o is string text) {  Console.WriteLine(text); }  if (o is not string u) return; Console.WriteLine(u); }
    public Task Aw2(Stream s) { s.Flush(); return Task.CompletedTask; }
    public void Unr() { return; Console.WriteLine(); } public int Unr2() { throw new Exception(); return 1; }
    public string Cul(int a, double d)
    {
        return a + d + string.Format("{0}", d) + $"{d}" + "a".ToLower() + "a".IndexOf("b") + "a".StartsWith("b") + int.Parse("1");
    }
}
public class Ext1 : Stat, IExt { public void Dispose() { } } public interface IExt : IDisposable; public class ObjB : object; public class EmptyBody; public record RB(int A); public struct SB;
public class Hide { private int _field1; public void M(int field1) {  Console.WriteLine(field1); } public int Prop; }
public static class Exts { public static int E1(this string s)
{
    return 1;
} public static int E2(this string s, int a)
{
    return a;
} }
public class Commented
{
    public int[] Powers = [
        1, // one
        10, // ten
    ];
    public int[] Last = [
        1, 10 // ten };
    ];
}
