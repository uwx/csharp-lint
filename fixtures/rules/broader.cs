// rules: MemberCanBeFileLocal MemberCanBeInternal ParameterTypeCanBeEnumerable.Local ReturnTypeCanBeEnumerable.Global ReturnTypeCanBeEnumerable.Local ShiftExpressionResultEqualsZero SpecifyStringComparison SuggestBaseTypeForParameter SuggestBaseTypeForParameterInConstructor UseThrowIfNullMethod
#nullable enable
using Microsoft.Extensions.Logging;
using System.Collections.Generic;
using System.Collections;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System;


namespace D2
{

internal static class Pe //~ MemberCanBeFileLocal
{
    private static int A1(List<int> l) { foreach (var x in l) return x; return 0; }
    private static int A2(int[] l) { foreach (var x in l) return x; return 0; } //~ ParameterTypeCanBeEnumerable.Local
    private static int A3(HashSet<int> l) { foreach (var x in l) return x; return 0; }
    private static int A4(List<string> l) => string.Join(",", l).Length; //~ ParameterTypeCanBeEnumerable.Local
    private static int A5(List<int> l) { Console.WriteLine(l); return 1; }
    private static int A6(List<int> l) { if (l == null) return 1; return l.First(); } //~ SuggestBaseTypeForParameter
    private static int A7(List<int> l) { return l.First() + l.Last(); } //~ SuggestBaseTypeForParameter
    private static int A8(List<int> l) { var q = l; return q.First(); }
    private static int A9(List<int> l) { IEnumerable<int> q = l; return q.First(); } //~ ParameterTypeCanBeEnumerable.Local
    private static int B1(List<int> l) { return l.Select(x => x).First() + l.Count(); } //~ SuggestBaseTypeForParameter
    private static int B2(List<int> l) { return ((IEnumerable<int>)l).First(); } //~ ParameterTypeCanBeEnumerable.Local
    private static int B3(List<int> l) => A9(l);
    private static int B4(List<int> l) { l = new List<int>(); return l.First(); }
    private static int B5(List<int> l) { l = null!; return l.First(); }
    private static int B6(List<int> l) { Func<int> f = () => l.First(); return f(); } //~ SuggestBaseTypeForParameter
    private static int B7(params int[] l) => l.First();
    private static int B8(List<int> l, int a) => a;
    private static IEnumerable<int> B9(List<int> l) => l; //~ ParameterTypeCanBeEnumerable.Local
    private static IEnumerable<int> C1(List<int> l) => from x in l select x; //~ ParameterTypeCanBeEnumerable.Local
    private static int C2(ArrayList l) { foreach (var x in l) return 1; return 0; }
    private static int C3(IQueryable<int> l) => l.First();
    private static int C4(IEnumerable<int> l) => l.First();
    private static int C5(IOrderedEnumerable<int> l) => l.First();
    private static int C6(ILookup<int, int> l) => l.Count();
    private static int C7(Span<int> l) { foreach (var x in l) return x; return 0; }
    private static int C8(string l) => l.First();
    private static int C9(ref List<int> l) => l.First();
    private static List<int> D1(List<int> l) => [.. l];
    private static int D3(int[] l) { return l.GetEnumerator().MoveNext() ? 1 : 0; } //~ ParameterTypeCanBeEnumerable.Local
    private static int D4(IReadOnlyList<int> l) { foreach (var x in l) return x; return 0; } //~ ParameterTypeCanBeEnumerable.Local
    private static int D5(Stack<int> l) => l.First(); //~ ParameterTypeCanBeEnumerable.Local
    private static int D6(this List<int> l) => l.First(); //~ ParameterTypeCanBeEnumerable.Local
    private static async Task<int> D7(List<int> l) { await Task.Yield(); return l.First(); } //~ ParameterTypeCanBeEnumerable.Local
    private static IEnumerable<int> D8(List<int> l) { yield return l.First(); } //~ ParameterTypeCanBeEnumerable.Local
    private static int D9(List<int>? l) => l?.First() ?? 1; //~ ParameterTypeCanBeEnumerable.Local
    public static int All(List<int> l, int[] a, HashSet<int> h) => A1(l) + A2(a) + A3(h) + A4([]) + A5(l) + A6(l) + A7(l) + A8(l) + B1(l) + B2(l) + B3(l) + B4(l) + B5(l) + B6(l) + B7(a) + B8(l, 1) + B9(l).First() + C1(l).First() + C2([]) + C3(l.AsQueryable()) + C4(l) + C5(l.Order()) + C6(l.ToLookup(x => x)) + C7(a) + C8("a") + C9(ref l) + D1(l).Count + D3(a) + D4(l) + D5(new Stack<int>()) + l.D6() + D7(l).Result + D8(l).First() + D9(l);
}
internal static class Rt
{
    private static List<int> A1() => new(); private static List<int> A2() => new(); private static List<int> A3() => new(); private static List<int> A4() => new(); private static List<int> A5() => new(); private static int[] A6() => []; private static List<int> A7() { yield1(); return new List<int>(); } private static void yield1() { } private static Task<List<int>> A8() => Task.FromResult(new List<int>()); private static List<int> A9() => new(); internal static List<int> B1() => new(); internal static IList<int> B2() => new List<int>(); private static IReadOnlyList<int> B3() => new List<int>(); private static string B4() => "a"; private static HashSet<int> B5() => []; private static List<int>? B6() => null; internal static List<int> P1 => new(); private static List<int> P2 { get; } = new(); private static List<int> P3() => new(); //~ ReturnTypeCanBeEnumerable.Global ReturnTypeCanBeEnumerable.Local
    public static int All() { var q = A2(); IEnumerable<int> r = A3(); foreach (var x in A4()) Console.WriteLine(x); foreach (var x in A6()) Console.WriteLine(x); foreach (var x in B3()) Console.WriteLine(x); Console.WriteLine(A9().Count); A7(); return A1().First() + q.First() + r.First() + Pe.All(A5(), [], []) + A8().Result.First() + B1().First() + B2().First() + B4().First() + B5().First() + B6()!.First() + P1.First() + P2.First() + P3().Sum() + P3().Max(); }
}
public class Bt
{
    private static void A(FileStream s) { s.ReadByte(); } //~ SuggestBaseTypeForParameter
    private static void B(MemoryStream s) { s.Dispose(); } //~ SuggestBaseTypeForParameter
    private static void C(string s) { Console.WriteLine(s.GetHashCode()); }
    private static long D(FileStream s) => s.Length + s.Position; //~ SuggestBaseTypeForParameter
    private static void E(ArgumentException s) { Console.WriteLine(s.Message); } //~ SuggestBaseTypeForParameter
    private static void F(ArgumentException s) { throw s; } //~ SuggestBaseTypeForParameter
    private static void G(StreamReader s) { s.ReadLine(); Console.WriteLine(s.BaseStream); }
    private static void J(List<int> s) { s.Add(1); } //~ SuggestBaseTypeForParameter
    private static void K(List<int> s) { s.Add(1); s.RemoveAt(0); } //~ SuggestBaseTypeForParameter
    private static void L(Derv s) { s.Go(); } //~ SuggestBaseTypeForParameter
    private static void M(Derv s) { s.Go2(); }
    private static void N(Derv s) { s.Go(); s.Go2(); }
    private static void O(Derv s) { L(s); }
    private static void P(Derv s) { Q(s); } private static void Q(Basev s) { s.Go(); } //~ SuggestBaseTypeForParameter
    private static void R(List<int> s) { s.Clear(); Console.WriteLine(s.Count); } //~ SuggestBaseTypeForParameter
    private static void S(Dictionary<int, int> s) { Console.WriteLine(s[1]); } //~ SuggestBaseTypeForParameter
    private static void T(List<int> s) { Console.WriteLine(s[0]); } //~ SuggestBaseTypeForParameter
    private static void U(Ip s) { s.Dispose(); } //~ SuggestBaseTypeForParameter
    private static void V(Iq s) { s.Bb(); } private static void W(Iq s) { s.Aa(); } //~ SuggestBaseTypeForParameter
    private static void X(Derv s) { Console.WriteLine(s); }
    private static void Y(Derv s) { if (s is Derv2 d) d.Go(); }
    private static void Z(Derv s) { s.F = 1; } //~ SuggestBaseTypeForParameter
    private static void Aa(Derv s) { using var r = s.Mk(); } //~ SuggestBaseTypeForParameter
    internal static void Ab(Derv s) { s.Go(); } public static void Ac(Derv s) { s.Go(); } protected static void Ad(Derv s) { s.Go(); }
    private static void Ae(Derv s) => new Act(s).ToString(); private static void Af(Action<int> s) { s(1); } private static void Ag(int? s) { Console.WriteLine(s.HasValue); } private static void Ah(Enum1 s) { Console.WriteLine(s.ToString()); }
    private static void Ai(List<int> s) { foreach (var x in s) Console.WriteLine(x); s.Add(1); }
    private static void Aj(ICollection<int> s) { Console.WriteLine(s.Count); } private static void Ak(IList<int> s) { Console.WriteLine(s.Count); } private static void Al(IList<int> s) { s.Add(1); } private static void Am(int[] s) { Console.WriteLine(s.Length); } private static void An(int[] s) { Console.WriteLine(s[0]); } private static void Ao(List<int> s) { Console.WriteLine(s.Count); } //~ SuggestBaseTypeForParameter
    public static void All(FileStream f, Derv d, Derv2 e, Ip p, Iq q) { A(f); B(new()); C(""); D(f); E(new()); F(new()); G(new("")); J([]); K([]); L(d); M(d); N(d); O(d); P(d); R([]); S([]); T([]); U(p); V(q); W(q); X(d); Y(d); Z(d); Aa(d); Ab(e); Ad(d); Ae(d); Af(null!); Ag(1); Ah(default); Ai([]); Aj([]); Ak([]); Al([]); Am([]); An([]); Ao([]); }
}
public class Act { private readonly Basev _s; public Act(Derv s) { _s = s; s.Go(); } protected Act(Derv2 s, int a) { _s = s; } internal Act(Derv2 s, string a) { s.Go2(); _s = s; Console.WriteLine(a); } private Act(MemoryStream m) { m.WriteByte(1); _s = null!; } public Basev S => _s; public static Act Mk() => new(new MemoryStream()); } //~ MemberCanBeInternal SuggestBaseTypeForParameterInConstructor
public enum Enum1 { A } //~ MemberCanBeInternal
public class Basev { public int F; public void Go() { } public Stream Mk() => new MemoryStream(); } public class Derv : Basev { public void Go2() { } } public class Derv2 : Derv { } //~ MemberCanBeInternal
public interface Ip : IDisposable { void X(); } public interface Iq0 { void Aa(); } public interface Iq : Iq0 { void Bb(); }
{
}
public static class Thr
{
    public static void A(string? a) { if (a == null) { throw new ArgumentNullException(nameof(a)); } Console.WriteLine(a); } //~ UseThrowIfNullMethod
    public static void B(string? a) { if (a == null) throw new ArgumentNullException("a"); Console.WriteLine(a); } //~ UseThrowIfNullMethod
    public static void C(string? a) { if (a == null) throw new ArgumentNullException(nameof(a), "x"); Console.WriteLine(a); }
    public static void D(string? a) { if (null == a) throw new ArgumentNullException(nameof(a)); Console.WriteLine(a); } //~ UseThrowIfNullMethod
    public static void E(string? a) { if (a is null) throw new ArgumentNullException(); Console.WriteLine(a); }
    public static void F(int? a) { if (a == null) throw new ArgumentNullException(nameof(a)); Console.WriteLine(a); }
    public static void G<T>(T a) { if (a == null) throw new ArgumentNullException(nameof(a)); Console.WriteLine(a); }
    public static void H(string? a, string? b) { if (a == null) throw new ArgumentNullException(nameof(b)); Console.WriteLine(a); }
    public static void I(string? a) { if (a == null) throw new ArgumentNullException(nameof(a)); else Console.WriteLine(a); }
    public static void J(string? a) { if (ReferenceEquals(a, null)) throw new ArgumentNullException(nameof(a)); Console.WriteLine(a); } //~ UseThrowIfNullMethod
    public static void K(string? a) { if (string.IsNullOrEmpty(a)) throw new ArgumentException("x", nameof(a)); if (string.IsNullOrWhiteSpace(a)) throw new ArgumentNullException(nameof(a)); }
    public static void L(string? a) { a = a ?? throw new ArgumentNullException(nameof(a)); Console.WriteLine(a!); Console.WriteLine(a!.Length); string b = null!; Console.WriteLine(b); string c = default!; Console.WriteLine(c); }
    public static void M(string? a, IntPtr p, int n, IDisposable d) { if (n < 0) throw new ArgumentOutOfRangeException(nameof(n)); if (p == IntPtr.Zero) throw new ArgumentNullException(nameof(p)); if (d == null) throw new ObjectDisposedException("a"); if (a is not { }) throw new ArgumentNullException(nameof(a)); }
}
public static class Sc
{
    public static bool A(string a, string b, char c, object o) { return a.ToLower() == "x" || a.ToUpper() != b.ToUpper() || a.ToLowerInvariant() == b.ToLowerInvariant() || a.ToLower() == b || a.ToLower().Equals(b.ToLower()) || a.ToUpper().Equals("X") || a.ToLower().Contains("x") || a.ToLower().StartsWith("x") || string.Equals(a.ToLower(), b.ToLower()) || a.ToLower().IndexOf("x") > 0 || a.ToLowerInvariant().EndsWith(b) || char.ToLower(c) == 'a' || a.Trim().ToLower() == "a" || a.ToLower() == null || "x" == a.ToLower() || a.ToUpper() == b.ToLower() || a.ToLower() == "X" || a[..1].ToLower() == a.ToLower(); } //~ SpecifyStringComparison
    public static int B(int a) => (1 >> 1) + (3 >> 2) + (3 >>> 2) + (8 >> 3) + (1 << 32) + (int.MinValue << 1) + (0x80 >> 8) + (int)(1L >> 1) + (0 >> 1) + (a >> 1); public static int Bb(List<int> l) => l.Where(x => x > 1).Count() + l.Where(x => x > 1).Select(x => x).Count() + l.Where((x, i) => x > i).Count() + l.AsQueryable().Where(x => x > 1).Count() + (int)l.Where(x => x > 1).LongCount(); //~ ShiftExpressionResultEqualsZero
}
}
