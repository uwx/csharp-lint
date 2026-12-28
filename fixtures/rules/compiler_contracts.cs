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
namespace System.Text { public class StringBuilder { public int Q; } }
namespace d2 {
public static class Prog { public static void Main() { } }
public class In1 { public In1? P { get; set; } public int A { get; set; } public List<int>? L { get; set; } void F() { var a = new In1 { P = { A = 1 }, L = { 1 } }; Console.WriteLine(a); } } //~ CS8670
public interface IG<T> { void F(T a); } public class Ex1 : IG<string> { void IG<string?>.F(string? a) { } } public class Bx { public void F(string a) { } } public class Dx : Bx, IG<string?> { } //~ CS8643
public class Cn { public void F() { var a = unchecked((nint)0xFFFFFFFFFF); nint b = (nint)int.MaxValue + 1; const nint c = 5; Console.WriteLine(a + b + c); } }
public class Nn { [return: NotNullIfNotNull(nameof(a))] public string? F(string? a) { return null; } public void G(string? a, [NotNullIfNotNull(nameof(a))] out string? b) { b = null; } [return: NotNullIfNotNull(nameof(a))] public string? H(string a) => null; [return: NotNullIfNotNull(nameof(a))] public string? I(string? a) { if (a != null) return null; return a; } } //~ CS8825
public class Sw { public int F(string? s, bool b) => s switch { null when b => 1, not null => 2 }; public int G(object? o) { return o switch { string => 1, null when o == null => 2, not null => 3 }; } } //~ CS8847
public static class St { } public interface ISt { void F(St s); St G(); } //~ CS8897 CS8898
public class Ca1 { public void N(int b, [CallerLineNumber][CallerArgumentExpression("b")] object? a = null) { } public void O(int b, [CallerLineNumber][CallerMemberName][CallerFilePath] object? a = null) { } public void P(int b, [CallerMemberName][CallerFilePath] object? a = null) { } } public interface ICa { void F(int b, string a); } public class Ca2 : ICa { void ICa.F(int b, [CallerArgumentExpression("b")] string a = "") { } } //~ CS7080 CS7081 CS7082 CS8960 CS8966
public ref struct Rs { public ref int F; } public ref struct Rs2 { ref int _f; public int G() => _f; } public class Sb { public virtual void F(scoped Rs a) { } public virtual void G(Rs a) { } } public class Sd : Sb { public override void F(Rs a) { } public override void G(scoped Rs a) { } } //~ CS9265
public class Bb { public int a; public string? Name { get; set; } } public class Pm(int a, string Name) : Bb { public int F() => a; public string N => Name; } //~ CS9179
[InlineArray(3)] public struct Ia { int _a; public static implicit operator Span<int>(Ia a) => default; public static implicit operator ReadOnlySpan<int>(Ia a) => default; } [InlineArray(3)] public struct Ia2 { ref struct Q { } unsafe int* _a; } [InlineArray(3)] public struct Ia3<T> { T _a; } //~ CS9183 CS9184
public class Rh { public void F(ref readonly int a) { } public void G(in int a) { } } public class Rh2 : Rh { public new void F(in int a) { } public new void G(ref readonly int a) { } } public class Rh3 : Rh { public void F(in int a) { } public void G(ref readonly int a) { } } //~ CS9197
public class Lf { public void F<T>() { void G<T>() { } G<int>(); } public void H(int a) { void K(int a) { } K(a); Func<int, int> f = a => a; f(1); } } //~ CS8387
public class _ { } public class Un { const int _ = 1; public void F(object o, int n) { switch (n) { case _: break; } var a = n switch { _ => 1 }; Console.WriteLine(o is _); Console.WriteLine(n is _); Console.WriteLine(a); } } //~ CS8512 CS8513
public class Us { public void F(IDisposable d, object o) { using (d) { d = null!; } lock (o) { o = new object(); } using (var s = new System.IO.MemoryStream()) { } } } //~ CS0728
public class Tb { public void F() { var b = new System.Text.StringBuilder(); b.Q = 1; System.Text.StringBuilder c = b; Console.WriteLine(c); } } public class Tq : System.Text.StringBuilder { } //~ CS0436
public class Pa { public void F(int n, string? s, object? o) { Console.WriteLine(n is > 5 or > 7); Console.WriteLine(n is < 5 and < 3); Console.WriteLine(s is not null and not ""); Console.WriteLine(s is not null or "a"); Console.WriteLine(o is not string and not int); Console.WriteLine(o is not int or string); Console.WriteLine(o is not (int or string)); Console.WriteLine(n is not 1 or 2 or 3); Console.WriteLine(o is not null or 1); var x = n switch { not 1 or 2 => 1, _ => 2 }; switch (o) { case not string or int: break; } Console.WriteLine(x); Console.WriteLine(s is not "a" or null); Console.WriteLine(n is 1 or 1); } } //~ CS9336
public class Dr<T> { [DisallowNull] public T? P { get; set; } public void F(T? t) { P = t; P = default; } } public class Gx<T> { public void F(T? a) { T b = a; T c = default; object d = a; Console.WriteLine($"{b}{c}{d}"); } }
public class Fa { public string? this[int i] { get => null; } public int P { set { } } public int Q { get { return field; } set; } [field: NonSerialized] public int R => 1; [field: Obsolete] public int S { get => field; set => field = value; } }
public abstract class Ev { public abstract event Action<string?> E; public virtual event Action<List<string?>>? G; } public class Ev2 : Ev { public override event Action<string> E { add { } remove { } } public override event Action<List<string>>? G; } //~ CS8608
public class Cl { public void F() { ReadOnlySpan<int> a = [1, 2]; Span<string> b = ["a", "b"]; foreach (var x in b) { } IEnumerable<int> c = [.. a]; Console.WriteLine(c); } public Span<int> G() { Span<int> a = [1]; return default; } }
}
