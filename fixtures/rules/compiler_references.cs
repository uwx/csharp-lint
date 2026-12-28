// rules: CS0197 CS0420 CS0436 CS0440 CS0473 CS0728 CS1030 CS1690 CS4024 CS4025 CS4026 CS7023 CS7035 CS7080 CS7081 CS7082 CS8383 CS8387 CS8512 CS8513 CS8608 CS8612 CS8615 CS8633 CS8643 CS8670 CS8770 CS8825 CS8847 CS8897 CS8898 CS8907 CS8960 CS8961 CS8962 CS8963 CS8965 CS8966 CS8974 CS9080 CS9081 CS9088 CS9091 CS9124 CS9179 CS9183 CS9184 CS9196 CS9197 CS9198 CS9200 CS9256 CS9265 CS9266 CS9336
#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using global = System.Text; //~ CS0440
using unsafe Ptr = int*;
namespace d1;
#pragma warning disable 0
#pragma warning restore CS1591
#pragma warning disable CS00001
public static class Prog { public static void Main() { } public static async Task Main(string[] a) { await Task.Yield(); } }
/// <summary><see cref="F(Nope)"/><see cref="operator Nope(int)"/><see cref="T"/><see cref="explicit operator Nope(Dc{T})"/></summary>
/** <include/> */ /** <include file='A.cs' path='x['/> */
public class Dc<T> { public void F(int a) { } }
public class Mr : MarshalByRefObject { public int I; static void R(ref int a) { } static void T(Mr m) { R(ref m.I); } } //~ CS0197
public interface IG<T> { void F(T a); void F(int a); } public class Gi : IG<int> { void IG<int>.F(int a) { } public void F(int a) { } } //~ CS0473
public interface IE2 { event Action<string?> E; event Action<string> F; } public class Ei : IE2 { public event Action<string> E { add { } remove { } } public event Action<string?> F { add { } remove { } } } public abstract class Eb { public abstract event Action<string?> E; } public class Ed : Eb { public override event Action<string> E { add { } remove { } } } public class Ee : IE2 { event Action<string> IE2.E { add { } remove { } } event Action<string?> IE2.F { add { } remove { } } } //~ CS8612 CS8615
public static class St { } public class Isst { public void F(object o) { Console.WriteLine(o is St); } } //~ CS7023
public class Us { public void F() { using (var a = new System.IO.MemoryStream()) { } } [field: Obsolete] public int P { get; } static void Fr(ref System.IO.MemoryStream m) { } }
public class Und { public void F(object o, int _x) { switch (o) { case string _: break; } } public class _U { } }
public class Dis { [DisallowNull] public string? P { get; set; } public void F(string? s) { P = s; P = null; Dn(s); } void Dn([DisallowNull] string? s) { } public T Mk<T>() => default!; }
public class Cst<T> where T : class? { } public interface IC1 { void F<T>() where T : class?; void G<T>() where T : notnull; } public class Ic1 : IC1 { public void F<T>() where T : class { } public void G<T>() { } } public class Ic2 : IC1 { void IC1.F<T>() where T : class { } void IC1.G<T>() { } } //~ CS8633
public class Nr { public string? A; [DoesNotReturn] public virtual void X() => throw new Exception(); } public class Nr2 : Nr { public override void X() { } } //~ CS8770
public class Cie { public void F([CallerMemberName] string a = "") { } } public interface ICi { void F(string a); } public class Ci2 : ICi { void ICi.F([CallerMemberName] string a = "") { } int this[[CallerLineNumber] int a = 1] => 1; } //~ CS4026
public class Prec { public void F(object o, bool a, bool b) { var t = o is string and not null or int; if (o is not string or null) { } if (o is not 1 or 2) { } } } //~ CS9336
public class Nul { public void F(string s) { var a = s! is string; var b = s! is null; Console.WriteLine($"{a}{b}"); } public void G(Nul? n) { _ = n?.ToString()!.Length; } }
public record Rx { protected virtual bool PrintMembers(System.Text.StringBuilder b) => true; public string ToString(int a) => ""; } public record Hid(int A) { public void Deconstruct(out int a) { a = 1; } }
public struct Sp { public int A; public int B { get; set; } public Sp(int a) { A = a; } public Sp() { Console.WriteLine(A); this.F(); } void F() { } public Sp(string q) { B++; } } public class Sq { Sp _s = default; public Sp P => new(); Sp[] a = [default]; void F(Sp s = default) { var x = new Sp(); } }
public class Df { public Df(int a) { } public void F(Df2 x) { Df2 y = default; Df2 z = new(); Console.WriteLine($"{y.A}{z.A}"); } } public struct Df2(int a) { public int A = a; } public struct Df3 { public int A = 1; public Df3(int q) { } } public class Us3 { void F() { var a = new Df3(); var b = new Df2(); } }
public class Dl { public void F() { var f = () => 1; Func<int> g = f; object o = () => 1; var h = [Obsolete] (int a = 1) => a; f += () => 2; Expression(); } void Expression() { System.Linq.Expressions.Expression<Func<int>> e = () => 1; e.Compile()(); } }
public ref struct Rf { public ref int R; public Span<int> S; public Rf(ref int a) { R = ref a; } public static Span<int> G(ref int a) { return MemoryMarshal.CreateSpan(ref a, 1); } } public class Uns { public unsafe Span<int> F() { int a = 1; Span<int> s = stackalloc int[1]; int* p = &a; return new Span<int>(p, 1); } public unsafe ref int G(int a) { return ref *(&a); } public unsafe Span<int> H() { Span<int> s = stackalloc int[2]; return s; } public unsafe ref int I() { int a = 1; return ref a; } public unsafe void J(scoped ref int q) { int l = 1; ref int r = ref l; Span<int> o = default; o = stackalloc int[1]; int z; Out(out z); } static void Out(out int q) => q = 1; public unsafe Rf K() { int a = 1; return new Rf(ref a); } public unsafe ref int L(scoped ref int a) { return ref a; } public unsafe Rf M(scoped Rf a) => a; } //~ CS9080 CS9081 CS9088 CS9091
public interface IRf { void F(ref readonly int a); void G(in int a); } public class Rfi : IRf { public void F(in int a) { } public void G(ref readonly int a) { } } public class Rfb { public virtual void F(ref readonly int a) { } public virtual void G(in int a) { } public void Dg() { D d = Tr; } delegate void D(in int a); static void Tr(ref readonly int a) { } } public class Rfd : Rfb { public override void F(in int a) { } public override void G(ref readonly int a) { } public void Def(ref readonly int a = 1) { } } //~ CS9196 CS9198 CS9200
public class Pr1(int a) { int a = a; public int B() => a; } public class Pr2(string s) { public string S { get; } = s; public string T() => s; } public class Pr3(int q) { int _q = q; void F() { q++; } public int Q => _q; } public class Pr4 : Pr3b { public Pr4(int r) : base(r) { } } public class Pr3b(int r) { protected int R = r; } public class Pr5(int R0) : Pr3b(R0) { } //~ CS9124
public class Fk { public string? A { get => field; init; } public int B { set => field = value; } public string C { get => field ??= "a"; set; } public int D { get; set { } } public string? E { get { return field; } } = ""; public int F { get => 1; set; } public int G { get => field; } public static string H { get => field; set => field = value; } = ""; public int I { get { return field; } set { } } } //~ CS9266
public class Awx { public async Task F(Task<int>[] t) { await Task.WhenAll(t); foreach (var a in t) await a; } public IEnumerable<int> It() { unsafe { int* p = null; } yield return 1; } public async Task Lk() { lock (this) { } await Task.Yield(); } }
[InlineArray(3)] public struct Ia { int _a; public static bool operator ==(Ia a, Ia b) => true; public static bool operator !=(Ia a, Ia b) => true; } public class Iax { void F(Ia a) { foreach (var x in a) { } var s = a[1..2]; } } public class Lst { [OverloadResolutionPriority(1)] public void F(int a) { } public void F(long a) { } public void Use() { var s = "a"u8; F(1); } }
