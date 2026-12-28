// rules: CA1005 CA1060 CA1061 CA1419 CA1501 CA1855 CA1856 CA1863 CA1871 CA1876 CA1877 CA2027 CA2028 CA2207 CA2216 CA2246
#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
namespace A6;

public interface IMany<T1, T2, T3> { T1 A(T2 b, T3 c); } //~ CA1005
public delegate T1 DMany<T1, T2, T3>(T2 a, T3 b); //~ CA1005
public class HasM { public void F<T1, T2, T3>(T1 a, T2 b, T3 c) { Console.WriteLine($"{a}{b}{c}"); } }
internal sealed class IntMany<T1, T2, T3> { public T1? A; public T2? B; public T3? C; }
internal static class NativeMethods { [DllImport("x")] internal static extern int F(); }
internal static class SafeNativeMethods { [DllImport("x")] internal static extern int F(); }
internal static class Other { [DllImport("x")] internal static extern int F(); } //~ CA1060
public static class Callers { public static void F() { _ = NativeMethods.F() + SafeNativeMethods.F() + Other.F(); } }
public class B1 { public void A(string s, int n) { Console.WriteLine(s + n); } protected void P(string s) { Console.WriteLine(s); } public virtual void V(string s) { } public static void St(string s) { } public int R(string s) => s.Length; public void Itf(List<int> l) { Console.WriteLine(l); } public void Two(string a, string b) { Console.WriteLine(a + b); } private void Pr(string s) { Console.WriteLine(s); } }
public class B2 : B1 { public void A(object s, int n) { Console.WriteLine($"{s}{n}"); } protected void P(object s) { Console.WriteLine(s); } public void V(object s) { Console.WriteLine(s); } public static void St(object s) { } public string R(object s) => $"{s}"; public void Itf(IEnumerable<int> l) { Console.WriteLine(l); } public void Two(object a, string b) { Console.WriteLine($"{a}{b}"); } public void Pr(object s) { Console.WriteLine(s); } } //~ CA1061
public class B3 : B2 { public void Two(object a, object b) { Console.WriteLine($"{a}{b}"); } } //~ CA1061
public sealed class H1 : SafeHandle { public H1() : base(0, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; }
public sealed class H2 : SafeHandle { internal H2() : base(0, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; } //~ CA1419
internal sealed class H3 : SafeHandle { internal H3() : base(0, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; }
internal sealed class H4 : SafeHandle { private H4() : base(0, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; } //~ CA1419
public abstract class H5 : SafeHandle { protected H5(int n) : base(n, true) { } }
public class D1 { } public class D2 : D1 { } public class D3 : D2 { } public class D4 : D3 { } public class D5 : D4 { } public class D6 : D5 { } public class D7 : D6 { } public class D8 : D7 { } //~ CA1501
public class X1 : MemoryStream { } public class X2 : X1 { } public class X3 : X2 { } public class X4 : X3 { } public class X5 : X4 { } public class X6 : X5 { }
public static class G
{
    public static void A(string s, string t, int n)
    {
        if (string.IsNullOrEmpty(s)) { throw new ArgumentException("m", nameof(s)); }
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("m", "zz");
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("m");
        if (string.IsNullOrEmpty(s)) throw new ArgumentNullException(nameof(s));
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("m", nameof(t));
        if (string.IsNullOrEmpty(s)) { throw new ArgumentException("m", nameof(s)); } else { Console.WriteLine(); }
        if (string.IsNullOrEmpty(s)) { Console.WriteLine(); throw new ArgumentException("m", nameof(s)); }
        if (s is null || s.Length == 0) throw new ArgumentException("m", nameof(s));
        if (string.IsNullOrWhiteSpace(t)) throw new ArgumentException(null, nameof(t));
        if (string.IsNullOrWhiteSpace(t)) throw new ArgumentException("", nameof(t));
        string loc = t + s; if (string.IsNullOrWhiteSpace(loc)) throw new ArgumentException("m", nameof(loc));
        if (string.IsNullOrWhiteSpace(s) || n > 1) throw new ArgumentException("m", nameof(s));
    }
    public static void Sp(Span<int> a, Span<string?> b, Span<bool> c, Span<double> d, Span<DayOfWeek> e, Span<int?> f, Span<char> g, int[] h) { b.Fill(null); c.Fill(false); d.Fill(0); d.Fill(0.0); d.Fill(-0.0); e.Fill(0); e.Fill(DayOfWeek.Sunday); f.Fill(null); f.Fill(0); g.Fill('\0'); g.Fill(' '); h.AsSpan().Fill(0); a.Fill(default(int)); } //~ CA1855
    public static void Nt(int? n, DateTime? d, object o, Guid g, string s) { ArgumentNullException.ThrowIfNull(n); ArgumentNullException.ThrowIfNull(d, nameof(d)); ArgumentNullException.ThrowIfNull(o); ArgumentNullException.ThrowIfNull(g); Console.WriteLine(s); } //~ CA1871
}
public static class Consts
{
    public static void A([ConstantExpected] int a, [ConstantExpected(Min = 1, Max = 5)] byte b, [ConstantExpected(Min = 1, Max = 500)] byte c, [ConstantExpected] string d, [ConstantExpected] DateTime e, [ConstantExpected(Min = 'a', Max = 'z')] char f, [ConstantExpected(Max = -1)] uint g, [ConstantExpected(Min = "a")] string h, [ConstantExpected] DayOfWeek i, [ConstantExpected(Min = null)] int j, [ConstantExpected] int[] k, [ConstantExpected] bool l) { Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k}{l}"); } //~ CA1856
    public static void Ge<T>([ConstantExpected] T a) { Console.WriteLine(a); }
}
public static class Fmts
{
    static readonly string A = "{0}"; static string B = "{0}"; const string C = "{0}";
    static string Pp => "{0}";
    public static void F(string p, StringBuilder sb, object[] os)
    {
        ArgumentNullException.ThrowIfNull(sb); var l = "{0}"; var c = CultureInfo.InvariantCulture;
        Console.WriteLine(string.Format(c, A, 1)); Console.WriteLine(string.Format(c, B, 1)); Console.WriteLine(string.Format(c, C, 1)); Console.WriteLine(string.Format(c, l, 1)); Console.WriteLine(string.Format(c, p, 1)); Console.WriteLine(string.Format(c, Pp, 1)); Console.WriteLine(string.Format(A, 1)); sb.AppendFormat(c, A, 1); sb.AppendFormat(c, A, os); Console.WriteLine(string.Format(c, A, 1, 2, 3, 4)); sb.AppendFormat(c, $"{A}", 1); Console.WriteLine(A, 1); B = "x"; //~ CA1863
    }
}
public static class Mult
{
    public static void A(IEnumerable<int> e) { foreach (var x in e) { } Console.WriteLine(e.Any()); }
    public static void B(IEnumerable<int> e, bool b) { if (b) { Console.WriteLine(e.Any()); } else { Console.WriteLine(e.Count()); } }
    public static void C(IEnumerable<int> e) { for (int i = 0; i < 2; i++) { Console.WriteLine(e.Any()); } }
    public static void D(ICollection<int> e) { Console.WriteLine(e.Any()); Console.WriteLine(e.Any()); }
    public static void E(IEnumerable<int> e) { e = e.ToList(); Console.WriteLine(e.Any()); Console.WriteLine(e.Any()); }
    public static void F(IEnumerable<int> e) { var q = e.Select(x => x + 1); Console.WriteLine(e.Any()); Console.WriteLine(q.Any()); }
    public static void Gg(IEnumerable<int> e) { Use(e); Use(e); Console.WriteLine(string.Join(",", e)); }
    public static void Hh(IEnumerable e) { foreach (var x in e) { } foreach (var x in e) { } }
    public static void Ii(IEnumerable<int> e, bool b) { if (b) { Console.WriteLine(e.Any()); return; } Console.WriteLine(e.Count()); }
    public static void Jj(IQueryable<int> e) { Console.WriteLine(e.Any()); Console.WriteLine(e.Count()); }
    public static void Kk(IEnumerable<int> e) { if (e.Any()) { foreach (var x in e.Where(y => y > 1)) { Console.WriteLine(x); } } }
    public static void Ll(IEnumerable<int> e) { Console.WriteLine(e.First()); Action a = () => Console.WriteLine(e.Last()); a(); }
    static readonly IEnumerable<int> Fd = Enumerable.Range(1, 2); public static void Mm() { Console.WriteLine(Fd.Any()); Console.WriteLine(Fd.Any()); }
    public static void Nn(IEnumerable<int> e) { Console.WriteLine(e.ToArray().Length + e.ToList().Count); }
    public static void Oo(IOrderedEnumerable<int> e) { Console.WriteLine(e.Any()); Console.WriteLine(e.Any()); }
    static void Use(IEnumerable<int> e) { foreach (var x in e) { Console.WriteLine(x); } }
}
public struct Sa { public static int A = 1; static Sa() { Console.WriteLine(); } } public struct Sb { static Sb() { A = 1; B = 2; } public static readonly int A; public static readonly int B; } public class Sc { public static readonly int A; static Sc() { A = 1; } } public struct Sd { public static int C { get; } static Sd() { C = 1; } } //~ CA2207
public class F1 : IDisposable { private readonly MemoryStream _a = new(); private MemoryStream? _b; public MemoryStream? Cc { get; set; } = new(); private readonly MemoryStream _p; private static MemoryStream s_x = new(); public F1(MemoryStream p) { _p = p; _b = null; } public void S() { _b = File.OpenRead("a") is null ? null : new MemoryStream(); Console.WriteLine($"{_a}{_p}{s_x}"); } public void Dispose() { GC.SuppressFinalize(this); } }
public class F2 : IDisposable { private readonly MemoryStream _a = new(); private readonly CancellationTokenSource _t = new(); private readonly MemoryStream _q = new(); public void Dispose() { Dispose(true); GC.SuppressFinalize(this); } protected virtual void Dispose(bool d) { if (d) { _a?.Dispose(); _t.Cancel(); _q.Close(); } } }
public class F3 { private readonly MemoryStream _a = new(); public void F() { Console.WriteLine(_a); } }
public class F4 : IDisposable { private readonly MemoryStream _a = new(), _b = new(); public void Dispose() { Clean(); using (_b) { } GC.SuppressFinalize(this); } private void Clean() { _a.Dispose(); } }
public class F5 : IAsyncDisposable { private readonly MemoryStream _a = new(); private readonly MemoryStream _b = new(); public async ValueTask DisposeAsync() { await _a.DisposeAsync().ConfigureAwait(false); Console.WriteLine(_b); GC.SuppressFinalize(this); } }
public class F6 : F2 { private readonly MemoryStream _z = new(); public void Uu() { Console.WriteLine(_z); } }
public class U1 : IDisposable { private IntPtr _p; public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } } public class U2 : IDisposable { private IntPtr _p; public U2(IntPtr p) { _p = p; } public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } } public class U3 : IDisposable { private IntPtr _p = NativeP.G(); public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } }
public class U4 : IDisposable { private IntPtr _p; public U4() { _p = Marshal.AllocHGlobal(1); } public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } ~U4() { } } public class U5 : IDisposable { private IntPtr _p; public void Z() { _p = NativeP.G(); } public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } } public class U6 : IDisposable { private int _p; public void Z() { _p = NativeP.H(); } public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } } public class U7 { private IntPtr _p; public void Z() { _p = NativeP.G(); Console.WriteLine(_p); } } //~ CA2216
internal static class NativeP { [DllImport("x")] internal static extern IntPtr G(); [DllImport("x")] internal static extern int H(); } //~ CA1060
public class Ch { public Ch? N; public int V; public static void F(Ch a, Ch b, int i, int[] arr) { ArgumentNullException.ThrowIfNull(a); a.N = a = b; a.V = i = 1; a = b = a; arr[i] = i = 2; b.N!.N = b = a; a.N = b = a; Console.WriteLine($"{a}{b}{i}{arr}"); } } //~ CA2246
public static class Lst { public static void A(string p, IEnumerable<int> e, Regex r, string s, Task t) { foreach (var x in e.AsParallel()) { } foreach (var x in e.AsParallel().Where(y => y > 1)) { } foreach (var x in e.Where(y => y > 1).AsParallel()) { } //~ CA1876
  Console.WriteLine(Path.Combine(Path.Combine(p, "a"), "b")); Console.WriteLine(Path.Combine("a", Path.Combine(p, "a"))); Console.WriteLine(Path.Join(Path.Join(p, "a"), "b")); Console.WriteLine(Path.Join(Path.Combine(p, "a"), "b")); //~ CA1877
  if (r.IsMatch(s)) { var m = r.Match(s); Console.WriteLine(m); } if (Regex.IsMatch(s, "a")) { Console.WriteLine(Regex.Match(s, "a").Value); } } //~ CA2028
  public static async Task B(Task t) { await Task.WhenAny(t, Task.Delay(100)).ConfigureAwait(false); var d = Task.Delay(5); if (await Task.WhenAny(t, d).ConfigureAwait(false) == d) { Console.WriteLine(); } await Task.WhenAll(new[] { t }).ConfigureAwait(false); Task.WaitAll(new[] { t }); } //~ CA2027
  public static Task C() { using var m = new MemoryStream(); return Task.Run(() => m.WriteByte(1)); }
}
