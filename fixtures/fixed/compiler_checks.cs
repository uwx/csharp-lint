// rules: CS0251 NegativeIndex CS0282 CS0458 CS0464 CS0469 CS0657 CS0658 CS0675 CS0824 CS1058 CS1066 CS1633 CS1634 CS1695 CS1696 CS1974 CS1981 CS7095 CS8073 CS8094 CS8123 CS8359 CS8360 CS8424 CS8500 CS8509 CS8519 CS8520 CS8524 CS8655 CS8656 CS8793 CS8794 CS8846 CS8851 CS8860 CS8981 CS9099 CS9100 CS9107 CS9113 CS9123 CS9181 CS9182 CS9191 CS9192 CS9193 CS9195 CS9216 CS9258
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Diagnostics.CodeAnalysis;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
#pragma warning foo
#pragma bogus
#pragma warning disable 99999999
#pragma warning disable abc-1
#pragma checksum "x"
namespace c1;
public static class Prog { public static void Main() { } }
public class BadMain { public static int Main(int x) => x; public static void Main<T>() { } }
public class global2 { }
public class lower { }
public partial struct Part { public int A; }
public partial struct Part { public int B; }
public class A1
{
    public void Neg(int[] a, List<int> l) { a[-1] = 1; Console.WriteLine(a[-2]); Console.WriteLine(l[-1]); }
    public void Nul(int? q, int n) { var a = q + null; bool b = q < null; bool c = n > null; int? d = n * null; Console.WriteLine($"{a}{b}{c}{d}"); Console.WriteLine(q & null); Console.WriteLine(-(int?)null); }
    public long Sign(int a, long b, sbyte s, ulong u) { return b | a | (long)s; }
    public ulong Sign2(sbyte s, uint x) => x | (ulong)s;
    public void Catch() { try { Neg([], []); } catch (Exception) { } catch { } }
    public void Filter() { try { } catch (Exception) when (true) { } try { } catch (Exception) when (false) { } try { } catch when (1 == 1) { } }
    public string? DefNull<T>() where T : class => default(T)!.ToString();
    public string? DefNull2() => default(string).ToString();
    public bool IsDyn(object o) => o is dynamic;
    public void Date(DateTime d, Guid g) { if (d == null) { } if (g != null) { } }
    public void Interp(int n) { Console.WriteLine($"{n,1000000}"); }
    public (int A, int B) Tup(int x) { (int A, int B) t = (C: x, B: 2); return (D: 1, 2); }
    public int Sw(Color c) => c switch { Color.Red => 1, Color.Green => 2 };
    public int Sw2(int c) => c switch { 1 => 1, 2 => 2 };
    public int Sw3(string? c) => c switch { { Length: 1 } => 1, not null => 2 };
    public int Sw4(Color c) => c switch { Color.Red => 1 };
    public int Sw5(bool a, bool? b) => (a, b) switch { (true, _) => 1, (false, true) => 2 };
    public int Sw6(int n) => n switch { > 1 => 1, < 0 => 2, 0 when n > 5 => 5, 1 => 2 };
    public bool Pat(int n) => n is int and (> 5 or <= 5);
    public bool Pat2() => 5 is 5 or 6;
    public bool Pat3() => 5 is 6;
    public void Goto(char c) { switch (c) { case 'a': goto case 98; case 'b': break; } }
    public async IAsyncEnumerable<int> Iter(CancellationToken t) { await Task.Yield(); yield return 1; }
    public async Task<int> NoTok([EnumeratorCancellation] CancellationToken t) { await Task.Yield(); return 1; }
    public void Deref(int? n) { lock ((object)new Lock()) { } }
    public void Dyn(dynamic d) { Cond(d); }
    [Conditional("X")] public static void Cond(string s) { }
    public static bool operator true(A1 a) => true; public static bool operator false(A1 a) => false;
    public unsafe void Man(string* p) { List<int>* q = null; Console.WriteLine((long)q + sizeof(DateTime)); }
}
public enum Color { Red, Green }
public class Prim(int unread, string cap, int both) : PrimBase(both) { public int X => both; public string C = cap; }
public class PrimBase(int b) { public int B => b; }
public class Expl : IOpt { void IOpt.F(int a = 1) { } }
public interface IOpt { void F(int a = 1); }
public class Req { public required int R; }
public class ReqH : Req { }
public class Targ { public int A; public int B; public int C { get => 1; } }
public class Ext { public extern Ext(); public extern void Q(); }
public record Rec(int A) { public virtual bool Equals(Rec? o) => true; }
public record struct RecS(int A) { public readonly bool Equals(RecS o) => true; }
public struct Ro { public int X; public readonly int G() => H(); public int H() => X++; }
public class Self { public Self S { get; } = null!; public event Action? E { add { } remove { } } }
/// <summary><see cref="Nope"/> <see cref="A1.Neg("/> <see cref="Over.F"/> <paramref name="zz"/> <typeparamref name="ZZ"/></summary>
/// <typeparam name="T">a</typeparam><typeparam name="T">b</typeparam><typeparam name="Q">b</typeparam>
public class Doc<T, U> { }
/// <summary/>
public class Over { public void F(int a) { } public void F(string a) { } /** <include file='nope.xml' path='x'/> */ public void I() { } }
public class RefRo { static void In(in int x) { } static void RR(ref readonly int x) { } public void F() { int v = 1; In(in v); RR(in v); RR(5); RR(ref v); In(5); } public void G(in int p) { RR(in p); } }
public class Lam { public void F() { var f = (int x = 1) => x; Func<int, int> g = (int x = 1) => x; Action<int[]> h = (params int[] x) => { }; } }
public class Fld { public int P { get => field; set; } public string Q { get => field ??= "x"; } private int field; public int Z { get { return field; } } }
[InlineArray(4)] public struct Buf { private int _e; public int this[int i] => i; public Span<int> Slice(int a, int b) => default; }
public class Shadow { public void F<record>() { } public void G<T>(T t) where T : notnull { } }
public class Awt { public async Task Adr() { unsafe { int x = 1; int* p = &x; Console.WriteLine(*p); } await Task.Yield(); } }
