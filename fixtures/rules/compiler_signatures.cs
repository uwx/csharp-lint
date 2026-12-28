// rules: CS0197 CS0420 ByRefArgumentIsVolatileField CS0436 CS0440 CS0473 CS0728 CS1030 CS1690 CS4024 CS4025 CS4026 CS7023 CS7035 CS7080 CS7081 CS7082 CS8383 CS8387 CS8512 CS8513 CS8608 CS8612 CS8615 CS8633 CS8643 CS8670 CS8770 CS8825 CS8847 CS8897 CS8898 CS8907 CS8960 CS8961 CS8962 CS8963 CS8965 CS8966 CS8974 CS9080 CS9081 CS9088 CS9091 CS9124 CS9179 CS9183 CS9184 CS9196 CS9197 CS9198 CS9200 CS9256 CS9265 CS9266 CS9336
#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
[assembly: AssemblyVersion("1.2.3.4")] [assembly: AssemblyFileVersion("x.y")] [assembly: AssemblyInformationalVersion("q")] [assembly: AssemblyCulture("")] //~ CS7035
#warning hi //~ CS1030
namespace c9;
public static class Prog { public static void Main() { } }
public class Marsh : MarshalByRefObject { public int I; public Point2 P; } public struct Point2 { public int X; public override string ToString() => ""; }
public class A1
{
    static void Mb(Marsh m, ref int r) { m.P.ToString(); Console.WriteLine(m.I); Console.WriteLine(m.P.X); } //~ CS1690
    public void Pat(IEnumerable e, Col1 c, Col2 d) { foreach (var x in c) { } foreach (var y in d) { } }
    public void Cond(int n) { object o = n; bool b = o == (object)n; Console.WriteLine(typeof(int) == null); var u = default(int?) is null; if (n == null) { } }
    public void Dead() { while (true) { } } public void Rf() { int x = 1; ref int y = ref x; Span<int> s = stackalloc int[1]; Console.WriteLine(y + s.Length); }
    public void Lam() { var a = (int x) => { }; Delegate d = Lam; object o = Lam; Console.WriteLine($"{a}{d}{o}"); Func<int> f = static () => 1; f(); } //~ CS8974
    public void Inter(int n) { string s = $"{n}"; Console.WriteLine(s); }
    public async Task Aw() { } public async void Av() { } public async Task<int> Ai() { return 1; } public void Un() { Ai(); Task.Delay(1); } 
    public void Coll() { HashSet<int> h = [with(1), 1]; List<int> l = [with(capacity: 3), 1]; Console.WriteLine($"{h}{l}"); }
    public void Volat() { Interlocked.Increment(ref _v); Fo(ref _v); } volatile int _v; static void Fo(ref int a) { } //~ CS0420 ByRefArgumentIsVolatileField
    public void Chk(object o) { if (o is int i && i is long) { } var x = o as string is null; Console.WriteLine(x); } public void Tp((int a, int b) t) { var (c, _) = t; if (t == (a: 1, z: 2)) { } if ((x: 1, y: 2) == (p: 1, 2)) { } } //~ CS8383
    public void Nm(int[] a) { a.Contains(1); foreach (ref int q in a.AsSpan()) q = 1; } public int Swt(object o) { switch (o) { case string s: return 1; case int: return 2; default: return 3; } }
    public void Finalize() { } public void Wh() { lock (this) { } lock ("a") { } } public unsafe void Fx() { int* p = stackalloc int[2]; p[0] = 1; }
}
public class Col1 { public IEnumerator<int> GetEnumerator() => null!; } public class Col2 : IEnumerable<int>, IEnumerable<string> { IEnumerator<int> IEnumerable<int>.GetEnumerator() => null!; IEnumerator<string> IEnumerable<string>.GetEnumerator() => null!; IEnumerator IEnumerable.GetEnumerator() => null!; public IEnumerator<long> GetEnumerator() => null!; }
public interface IA { void F(); void Dispose(); } public class Ov { public virtual void F(int a) { } public virtual void F(params int[] a) { } } public class Ov2 : Ov { public override void F(int a) { } }
public class Unm { [UnmanagedCallersOnly] public static void U() { } public static async Task Uc() { await Task.Yield(); } [ModuleInitializer] internal static void Mi() { } }
[AsyncMethodBuilder(typeof(string))] public class MyT { } [CollectionBuilder(typeof(Cb), "Create")] public class Cb1 : List<int> { } public static class Cb { public static Cb1 Create(ReadOnlySpan<int> s) => new(); }
public record Cp(int A) { protected Cp(Cp o) { A = 1; } } public record Cp2(int A) : Cp(A) { } public record struct Rs(int A) { public int B; } public record P3(int X) { public int Y { get; } public int X { get; } = 1; } //~ CS8907
public class Ob { [Obsolete("x")] public virtual void F() { } } public class Ob2 : Ob { public override void F() { } } public class Ob3 { [Obsolete] public int A { get; set; } } public interface IOb { [Obsolete] void G(); } public class Ob4 : IOb { public void G() { } }
public class Req { [SetsRequiredMembers] public Req() { } public required string A; [Obsolete] public required string B; } public class Hid { public int A; } public class Hid2 : Hid { public required new int A; }
public class Init { public string A { get; init; } = ""; public int this[int i] { get => 1; set { } } }
public class Scp { public ref int F(scoped ref int a, ref int b) => ref b; public Span<int> G(Span<int> a) => a; } public ref struct Rst { public int F; public ref int G; }
public class Exp { [Experimental("EXP001")] public void F() { } } public class Op1 { public static bool operator ==(Op1 a, Op1 b) => true; public static bool operator !=(Op1 a, Op1 b) => false; } public class Op2 { public override bool Equals(object? o) => true; }
public class Gen<T> { public class In<T> { } public void M<T>() { } } public class Ca { public void I([CallerArgumentExpression("zz")] string a = "") { } public void J([CallerArgumentExpression("a")] string a = "") { } public void K(int b, [CallerFilePath][CallerMemberName] string a = "") { } public void L(int b, [CallerFilePath][CallerArgumentExpression("b")] string a = "") { } public void M(int b, [CallerMemberName][CallerArgumentExpression("b")] string a = "") { } } //~ CS7080 CS8961 CS8962 CS8963 CS8965
public partial class Pex { public partial int P { get; set; } public partial int P { get => 1; set { } } public partial string? Q { get; } public partial string Q => ""; } public class Aeq { public bool Equals(int a) => true; public int GetHashCode(int a) => 1; } //~ CS9256
