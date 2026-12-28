// rules: FieldHidesInterfacePropertyWithDefaultImplementation RedundantDeclarationSemicolon OperatorWithoutMatchedCheckedOperator PossibleInvalidOperationExceptionCollectionWasModified TryStatementsCanBeMerged ImmutableArrayWithCollectionInitializer PossiblyUnintendedSideEffectsInsideConditionalInvocation CanSimplifyStringEscapeSequence EmptyExtensionBlock MoveToExtensionBlock IntroduceOptionalParameters.Global PossibleNullReferenceException PossibleInvalidOperationException ExpressionIsAlwaysNull AssignNullToNotNullAttribute IntVariableOverflowInCheckedContext IntVariableOverflowInUncheckedContext SuspiciousMathSignMethod ConditionIsAlwaysTrueOrFalse
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics;
using System.Linq;

namespace p2;

public interface IHas { int Size => 1; int Req { get; } void Go() { } int Stat { get => 2; } }
public class H1 : IHas { public int Req { get; set; } private int Stat; public string Go = ""; public int G() => Stat; } //~ FieldHidesInterfacePropertyWithDefaultImplementation
public class H2 : H3 { public int Size; }
public class H3 : IHas { public int Req => 1; }
enum En { A }; interface II { }; delegate void Dl(); class Cl { void M() { } int P { get; set; } }; //~ RedundantDeclarationSemicolon
public struct Op1 { public static Op1 operator checked ++(Op1 a) => a; public static Op1 operator ++(Op1 a) => a; public static Op1 operator *(Op1 a, Op1 b) => a; public static Op1 operator %(Op1 a, Op1 b) => a; public static bool operator ==(Op1 a, Op1 b) => true; public static bool operator !=(Op1 a, Op1 b) => true; public static explicit operator int(Op1 a) => 1; public static Op1 operator >>(Op1 a, int b) => a; public static Op1 operator -(Op1 a) => a; } //~ OperatorWithoutMatchedCheckedOperator
public struct Op2 { public static Op2 operator -(Op2 a, Op2 b) => b; }

public class P2
{
    private readonly List<int> _f = new();
    public static void Use(object o) => Console.WriteLine(o);
    public void NullRef(object o) { var s = o as string; Use(s.Length); Use(s.Length); } //~ PossibleNullReferenceException
    public void NullRef2(string s) { if (s == null) Use(1); Use(s.Length); } //~ PossibleNullReferenceException
    public void NullRef3(Dictionary<int, string> d) { d.TryGetValue(1, out var v); Use(v.Length); } //~ PossibleNullReferenceException
    public void NullRef4(List<string> l) { Use(l.FirstOrDefault().Length); string n = null; n.ToString(); } //~ PossibleNullReferenceException
    public void NullRef5(string s) { if (s != null) Use(1); Use(s.Trim()); if (s?.Length > 1) Use(s.Length); } //~ PossibleNullReferenceException
    public void NullRef6(string s, int[] a) { Use(s?.Length); Use(s.Length); var t = s == null ? null : "x"; Use(t.Length); Use(a?.Length); Use(a[0]); foreach (var x in a) Use(x); } //~ ConditionIsAlwaysTrueOrFalse PossibleNullReferenceException
    public void NullRef7(string s) { if (s == null) Use(s.Length); if (s == null || s.Length > 1) Use(s.Length); } //~ ConditionIsAlwaysTrueOrFalse PossibleNullReferenceException
    public void NullRef8(Type t) { Use(t.GetMethod("x").Name); Use(System.IO.Path.GetDirectoryName("x").Length); Use(Console.ReadLine().Length); } //~ PossibleNullReferenceException
    public void AlwaysNull(string s) { if (s == null) { Use(s); var t = s; Use(t); Console.WriteLine(s + "x"); s = s; } string z = null; Use(z); Use(z ?? "a"); } //~ ExpressionIsAlwaysNull
    public string AlwaysNull2(string s) { if (s == null) return s; return s; } //~ ExpressionIsAlwaysNull
    public void Assign(string s) { if (s == null) { int.Parse(s); "a".Contains(s); } int.Parse(null); string.Join(",", (string[])null); } //~ AssignNullToNotNullAttribute
    public void InvOp(int? q) { if (q == null) Use(q.Value); if (!q.HasValue) Use((int)q); int? n = null; Use(n.Value); } //~ ConditionIsAlwaysTrueOrFalse PossibleInvalidOperationException
    public void InvCast(object o) { if (o is string) { var i = (int)o; Use(i); } object b = 5; Use((string)b); }
    public void Mod(List<int> l, Dictionary<int, int> d, HashSet<int> h) { foreach (var x in l) { if (x > 1) { l.Remove(x); break; } } foreach (var x in l) { l.Remove(x); return; } }
    public void Mod2(List<int> l, Dictionary<int, int> d, HashSet<int> h) { foreach (var x in d) { d.Remove(x.Key); d[1] = 2; } foreach (var k in d.Keys) d.Remove(k); foreach (var x in h) h.Add(x); foreach (var x in l.ToList()) l.Remove(x); foreach (var x in _f) { _f.Clear(); _f.Insert(0, 1); _f.Sort(); } } //~ PossibleInvalidOperationExceptionCollectionWasModified
    public void Mod3(List<int> l, LinkedList<int> k, Queue<int> q) { foreach (var x in l.Where(y => y > 1)) l.Add(x); foreach (var x in k) k.AddLast(x); foreach (var x in q) q.Enqueue(x); foreach (var x in l) { l.RemoveAll(y => y == x); l.AddRange(l); l[0] = 1; } } //~ PossibleInvalidOperationExceptionCollectionWasModified
    public int Ov1() { int i = int.MaxValue; i--; i += 5; short s = short.MaxValue; s++; byte b = 255; b += 1; return i + s + b; } //~ IntVariableOverflowInUncheckedContext
    public int Ov2(int a) { long l = int.MaxValue + 1L; uint u = 0; u--; u = 0; u -= 1; int n = int.MinValue; n = -n; if (a > 5) a = a + int.MaxValue; int k = 100000; k = k * k; return (int)(l + u) + n + a + k; } //~ IntVariableOverflowInUncheckedContext
    public int Ov3() { int i = int.MaxValue; int j = i + 1; int m = unchecked(i + 1); int c = checked(i + 1); return j + m + c; } //~ IntVariableOverflowInCheckedContext IntVariableOverflowInUncheckedContext
    public void Tries3() { try { try { Use(1); } catch (InvalidOperationException) { Use(2); } } finally { Use(3); } try { try { Use(1); } catch { Use(2); } Use(1); } finally { Use(3); } try { try { Use(1); } catch { Use(2); } finally { Use(9); } } finally { Use(3); } try { try { Use(1); } finally { Use(9); } } finally { Use(3); } try { try { Use(1); } catch { Use(9); } } catch { Use(3); } } //~ TryStatementsCanBeMerged
    public void Imm() { var a = new ImmutableArray<int> { }; ImmutableArray<int> b = new() { 1 }; Use(a); Use(b); var c = new ImmutableArray<int>(); Use(c); } //~ ImmutableArrayWithCollectionInitializer
    [Conditional("DEBUG")] public static void Dbg(object x) => Console.WriteLine(x);
    private int _fld; private int Get() { _fld++; return 1; } private int Pure2() => 1;
    public void SideEff(Queue<int> q, HashSet<int> h) { int i = 0; Dbg(i = 2); Use(i); Dbg(--i); Dbg(Get()); Dbg(Pure2()); Dbg(q.Dequeue()); Debug.Assert(h.Add(1)); Dbg(_fld++); Dbg(q.Peek()); Dbg(q.Count); Dbg(new object()); Trace.Assert(h.Remove(1)); Debug.WriteLine(_fld = 2); int k = 0; Dbg(k++); Dbg(Console.ReadLine()); } //~ PossiblyUnintendedSideEffectsInsideConditionalInvocation
    public void Esc() { Use("\x41"); Use("\x0041b"); Use("\u000A"); Use("\x0A"); Use("\u0009"); Use('\u0000'); Use("\U0001F600"); Use('\U00000041'); Use($"\U00000042{1}"); Use("\u0000"); Use("\x0"); Use("\u000Dz\u0007"); } //~ CanSimplifyStringEscapeSequence
    public void Sign(int n, uint u, byte b) { if (n < 0) Use(Math.Sign(n)); if (n == 0) Use(Math.Sign(n)); if (n >= 0) Use(Math.Sign(n)); Use(Math.Sign(-3)); Use(Math.Sign(0)); if (n > 0) Use(Math.Abs(n)); Use(Math.Sign(b)); Use(Math.Sign(-2.5)); } //~ SuspiciousMathSignMethod
}
public static class E2 { extension(string s) { public int Len => s.Length; } public static int Twice(this int x) => x * 2; public static T Id<T>(this T x) => x; public static int Reg(int x) => x; internal static int Three(this string s, int a = 3) { return s.Length + a; } } //~ MoveToExtensionBlock
public static class E3 { extension(int) { } public static int Four(this ref int x) => x; } //~ EmptyExtensionBlock
