// rules: CS0251 NegativeIndex CS0282 CS0458 CS0464 CS0469 CS0657 CS0658 CS0675 CS0824 CS1058 CS1066 CS1633 CS1634 CS1695 CS1696 CS1974 CS1981 CS7095 CS8073 CS8094 CS8123 CS8359 CS8360 CS8424 CS8500 CS8509 CS8519 CS8520 CS8524 CS8655 CS8656 CS8793 CS8794 CS8846 CS8851 CS8860 CS8981 CS9099 CS9100 CS9107 CS9113 CS9123 CS9181 CS9182 CS9191 CS9192 CS9193 CS9195 CS9216 CS9258
#nullable enable
#pragma warning //~ CS1634
#pragma warning disable CS9999
#pragma warning restore CS9999, foo, 5
#pragma warning disable CS9998 CS9999 //~ CS1696
#pragma checksum "a.cs" "{406EA660-64CF-4C82-B6F0-42D48172A799}" "ab"
#pragma //~ CS1633
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
using small = System.Int32; //~ CS8981
namespace c2;
public static class Prog { public static void Main() { } }
public enum abc { A } public delegate void def(); public interface ghi { } public class a1 { } public class _x { } public class Tp<t> { } public class @klm { } public class äb { } //~ CS8981
public partial struct P1 { public int A; } public partial struct P1 { public static int B; public int C { get; set; } } public partial struct P2 { public const int A = 1; } public partial struct P2 { public int B; public int D; } //~ CS0282
public struct Dt { public static bool operator ==(Dt a, Dt b) => true; public static bool operator !=(Dt a, Dt b) => false; public override bool Equals(object? o) => true; public override int GetHashCode() => 1; }
public enum E1 { A, B } [Flags] public enum E2 { A = 1, B = 2 }
public class V
{
    const int Neg = -3; const bool T = true;
    public void Idx(int[] a, int[,] m, Span<int> s) { a[Neg] = 1; Console.WriteLine(m[0, -1]); Console.WriteLine(s[-1]); a[0] = 2; } //~ CS0251 NegativeIndex
    public void Nul(int? q, bool? b, long l) { q += null; q = +q; var x = b & null; var y = b | null; var z = q == null; var w = null <= q; var v = l - null; var u = q << null; Console.WriteLine($"{x}{y}{z}{w}{v}{u}"); var t = ~(int?)null; var r = !(bool?)null; var dd = q + default(int?); Console.WriteLine($"{t}{r}{dd}"); } //~ CS0458 CS0464
    public void Se(int a, uint b, long c, short d, byte e, sbyte f) { long r = c | a; r |= a; uint k = b | (uint)d; int j = a | d; int i = a | e; ulong n = (ulong)a | b; r = (long)a | (uint)d; long g = c | (long)(uint)a; long h = c | 5; r = c ^ a; Console.WriteLine($"{r}{k}{j}{i}{n}{g}{h}{f | 1L}{(uint)f | b}"); } //~ CS0675
    public void Ca() { try { } catch { } try { } catch (Exception e) when (e.Message == "") { } catch { } try { } catch (ArgumentException) { } catch { } try { } catch (Exception) when (T) { } try { } catch (Exception) when (!T) { } catch { } try { } catch (Exception) when (false) { } finally { } } //~ CS7095 CS8359
    public bool Dyn(object o, dynamic d) => o is dynamic && d is object; //~ CS1981
    public void Dn(Dt d, Dt? n, int i, TimeSpan t, E1 e, (int, int) tu) { Console.WriteLine($"{d == null}{null != d}{n == null}{i == null}{t == null}{e == null}{t < null}{d != default}"); } //~ CS0464 CS8073
    public void Al(int n) { Console.WriteLine($"{n,32767}{n,-32768}{n,40000}"); } //~ CS8094
    public void Tu(int A, int B) { (int A, int B) t = (A, B); t = (B, A); t = (A: 1, B: 2); (long X, int) u = (Z: 1, 2); M((Q: 1, 2)); (int, int) v = (R: 1, S: 2); var w = (T: 1, 2); foreach (var (a, b) in new[] { (C: 1, D: 2) }) { } List<(int A, int B)> l = [(X: 1, 2)]; l.Add((Y: 1, B: 2)); Console.WriteLine($"{t}{u}{v}{w}"); } //~ CS8123
    private void M((int A, int B) p) { }
    public int S1(E2 c) => c switch { E2.A => 1, E2.B => 2 }; //~ CS8524
    public int S2(bool b) => b switch { true => 1 }; //~ CS8509
    public int S3(bool b) => b switch { true => 1, false => 2 };
    public int S4(object o) => o switch { string => 1, int n => n }; //~ CS8509
    public int S5(bool? b) => b switch { true => 1, false => 2 }; //~ CS8655
    public int S6(E1? b) => b switch { E1.A => 1, E1.B => 2 }; //~ CS8524
    public int S7(E1? b) => b switch { E1.A => 1, E1.B => 2, null => 3 }; //~ CS8524
    public int S8(string s) => s switch { "a" => 1, not null => 2 }; //~ CS8655
    public int S9(string? s) => s switch { "a" => 1, "b" => 2 }; //~ CS8509
    public int S10(int n) => n switch { > 5 => 1, <= 5 => 2 };
    public int S11(byte n) => n switch { > 5 => 1, < 5 => 2 }; //~ CS8509
    public int S12(E1 c, E1 d) => (c, d) switch { (E1.A, _) => 1, (_, E1.B) => 2 }; //~ CS8509
    public int S13(object? o) => o switch { { } => 1 }; //~ CS8655
    public int S14(E1 c, bool b) => c switch { E1.A when b => 1, E1.B => 2 }; //~ CS8524
    public int S15(E1 c, bool b) => c switch { E1.A when b => 1, E1.B => 2, _ when b => 3 }; //~ CS8846
    public int S16(E1 c) => c switch { E1.A or E1.B => 2 }; //~ CS8524
    public int S17(E1 c) => c switch { not E1.A => 2 }; //~ CS8509
    public int S18(V? v) => v switch { V => 2 }; //~ CS8655
    public int S19(char c) => c switch { 'a' => 1 }; //~ CS8509
    public int S20(E1 c) => c switch { E1.A => 1, var x when x == E1.B => 2 }; //~ CS8846
    public void Pt(int n, object? o, string s, E1 e, List<int> l) { Console.WriteLine(n is int); Console.WriteLine(n is var q); Console.WriteLine(o is { } or null); Console.WriteLine(s is string or null); Console.WriteLine(3 is 3); Console.WriteLine(3 is > 4); if (n is > 3 or < 5) { } Console.WriteLine(n is > 3 or not > 3); Console.WriteLine("a" is "a"); Console.WriteLine(l is not null or null); Console.WriteLine(e is E1 or 0); switch (3) { case 4: break; case 3: break; } } //~ CS8519 CS8520 CS8794
    public void Gc(int c, long d, char e) { switch (c) { case 1: goto case 1L; case 2: goto case 'a'; case 97: break; } switch (d) { case 1: goto case 1; } switch (e) { case 'b': goto case 98; } } //~ CS0469
    public async Task<int> Ec([EnumeratorCancellation] CancellationToken t, int x) { await Task.Yield(); return x; } //~ CS8424
    public async IAsyncEnumerable<int> Ed([EnumeratorCancellation] int t) { await Task.Yield(); yield return t; } //~ CS8424
    public IAsyncEnumerable<int> Ef([EnumeratorCancellation] CancellationToken t) => Ed(1); //~ CS8424
    public void Lk(Lock l) { object o = l; Mo(l); Mg(l); var x = (object)l; lock (l) { } Monitor.Enter(l); Console.WriteLine($"{o}{x}{l}"); bool b = l == null; } //~ CS9216
    private void Mo(object o) { } private void Mg<T>(T t) { }
    public unsafe void Sz<T>(T t, V v) { Console.WriteLine(sizeof(T)); Console.WriteLine(sizeof(V)); T* p = &t; fixed (string* q = new string[1]) { } delegate*<string, void> f = null; } //~ CS8500
}
public class U1(int a, string b, int c) { private int _c = c; public void F(int a) => Console.WriteLine(a); } //~ CS9113
public class U2(int a) : U1(a, "", a) { public int A = a; }
public class U3(int a, int b) : U1(a + 1, $"{b}", b) { public int G() => a + b; } //~ CS9107
public struct U4(int a) { } public record U5(int A) { } public class U6(int _, int a) { } //~ CS9113
public class U7(int a) : U1(a, "", 1) { public int G() => a; public int H => a++; } //~ CS9107
public class In1 { static void In(in int x) { } static void RR(ref readonly int x) { } int _f; readonly int _r; public void F(ref int a, in int b, ref readonly int c) { In(ref a); In(ref _f); RR(a); RR(_f); RR(_r); RR(a + 1); RR(ref a); RR(in a); RR(b); In(b); RR(c); In(in c); RR(new int()); } } //~ CS9191 CS9192 CS9193 CS9195
public interface IQ { static abstract void Z(int a = 1); int this[int a = 1] { get; } } public class Q2 : IQ { static void IQ.Z(int a = 1) { } int IQ.this[int a = 1] => 1; public static Q2 operator +(Q2 a, int b = 2) => a; } //~ CS1066
public record Re1 { public virtual bool Equals(Re1? o) => true; public override int GetHashCode() => 1; } public sealed record Re2 { public bool Equals(Re2? o) => true; } //~ CS8851
public struct Rs { int _x; public int Pp { get => _x++; } public int Au { get; set; } public readonly int Rr { get; } public readonly void F() { Console.WriteLine(Pp + Au + Rr); this.G(); G(); ToString(); Base(this); var t = this; t.G(); H(); } public void G() { } public readonly void H() { } static void Base(Rs r) { } public readonly int I { get { G(); return 1; } } public int J { readonly get { G(); return 1; } set { G(); } } public override string ToString() => ""; } //~ CS8656
public class L1 { delegate void D1(int x = 1); delegate void D2(int x); delegate void D3(params int[] x); public void F() { D1 a = (int x = 2) => { }; D2 b = (int x = 2) => { }; D3 c = (int[] x) => { }; D1 d = (int x) => { }; D3 e = (params int[] x) => { }; Action<int> g = x => { }; } } //~ CS9099
public class At1 { [property: MaybeN] public int A { get; set; } [field: MaybeN] public int B { get; set; } [event: MaybeN] public event Action? E1; [method: MaybeN] public event Action? E2; [field: NonSerialized] public event Action? E3; [return: MaybeN] void F() { } [param: MaybeN] void G() { } void H([param: CallerMemberName] string s = "") { } [type: MaybeN] void I() { } [assembly: MaybeN] class N { } [MaybeN] [module: MaybeN] enum M { } int P { [return: MaybeN] get => 1; [param: MaybeN] set { } } } //~ CS0657
public class MaybeN : Attribute { }
public class record { } public class Al2<record> { } public class field { } //~ CS8860 CS8981
public class Ex2 { extern Ex2(int a); static extern int F(); extern int P { get; } } //~ CS0824
public class As1 { int _f; public async Task F(int p) { unsafe { int* a = &p; } await Task.Yield(); Action z = async () => { int q = 1; unsafe { int* b = &q; } await Task.Yield(); }; } public unsafe void G() { int p = 1; int* a = &p; } } //~ CS9123
public class Dy { public void F(dynamic d) { C(d); this.C(d, 1); Console.WriteLine(d); D(d); System.Diagnostics.Debug.WriteLine(d); } [System.Diagnostics.Conditional("X")] void C(string s) { } void C(int s, int t) { } [System.Diagnostics.Conditional("X")] void D(int s) { } [System.Diagnostics.Conditional("X")] void D(string s) { } } //~ CS1974
[InlineArray(2)] public struct Bf { int _a; public int this[Index i] => 1; public int this[Range i] => 1; public int this[string i] => 1; public Span<int> Slice(int a, int b) => default; public Span<int> Slice(int a) => default; public int Length => 1; } //~ CS9181 CS9182
