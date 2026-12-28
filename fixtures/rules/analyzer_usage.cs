// rules: CA1005 CA1060 CA1061 CA1419 CA1501 CA1502 CA1511 CA1855 CA1856 CA1863 CA1871 CA2207 CA2216 CA2246 CA2252 CA2256 CA2257 CA2260 CA2261
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Numerics;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
using System.Security;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
namespace A4;

public class Many<T1, T2, T3> { public T1? A { get; set; } public T2? B { get; set; } public T3? C { get; set; } } //~ CA1005
public class Eq { public int V { get; set; } public static bool operator ==(Eq a, Eq b) => true; public static bool operator !=(Eq a, Eq b) => false; public override bool Equals(object? obj) => true; public override int GetHashCode() => 1; }
public class Pinv { [DllImport("user32.dll", CharSet = CharSet.Unicode)] [DefaultDllImportSearchPaths(DllImportSearchPath.System32)] private static extern int MessageBox(IntPtr h, string t, string c, uint u); public static void F() { _ = MessageBox(0, "", "", 0); } } //~ CA1060
public class Base1 { public void Hide(string s) { Console.WriteLine(s); } public void Hide2(string s, int n) { Console.WriteLine(s + n); } }
public class Der1 : Base1 { public void Hide(object s) { Console.WriteLine(s); } public void Hide2(object s, int n) { Console.WriteLine($"{s}{n}"); } } //~ CA1061
/// <summary><see cref="T:System.String"/> and <see cref="M:A4.Pinv.F"/> and <see cref="string"/></summary>
public class Doc { }
[SupportedOSPlatform("windows")] public static class Win { public static void Go() { } [UnsupportedOSPlatform("windows10.0")] public static void No() { } }
[ObsoletedOSPlatform("ios12.0")] public static class Obs { public static void Go() { } }
public static class Plat
{
    public static void A() { Win.Go(); }
    public static void B() { if (OperatingSystem.IsWindows()) { Win.Go(); } }
    [SupportedOSPlatform("windows")] public static void C() { Win.Go(); }
    [SupportedOSPlatform("linux")] public static void D() { Win.Go(); }
    public static void E() { if (!OperatingSystem.IsWindows()) { return; } Win.Go(); }
    [SupportedOSPlatform("ios13.0")] public static void F() { Obs.Go(); }
    public static void G() { Console.Beep(100, 100); var x = RSA.Create(); x.Dispose(); }
}
public sealed class Handle1 : SafeHandle { private Handle1() : base(IntPtr.Zero, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; } //~ CA1419
public sealed class Handle2 : SafeHandle { public Handle2(int n) : base(n, true) { } public override bool IsInvalid => true; protected override bool ReleaseHandle() => true; }
public static class Guards
{
    public static void A(string s, int n, object o)
    {
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("", nameof(s)); //~ CA1511
        if (string.IsNullOrWhiteSpace(s)) throw new ArgumentException("x", nameof(s));
        if (n < 0) throw new ArgumentOutOfRangeException(nameof(n));
        int? q = n; ArgumentNullException.ThrowIfNull(q); ArgumentNullException.ThrowIfNull(n); //~ CA1871
        Console.WriteLine(o);
    }
}
public static class Tasks
{
    public static async Task A(Task t, Task<int> u) { await Task.WhenAll(t).ConfigureAwait(false); Task.WaitAll(t); await Task.WhenAll(t, u).ConfigureAwait(false); Task.WaitAny(t);
        await u.ConfigureAwait(ConfigureAwaitOptions.SuppressThrowing); await t.ConfigureAwait(ConfigureAwaitOptions.SuppressThrowing); } //~ CA2261
    public static void Enm(IEnumerable<int> e) { Console.WriteLine(e.Count()); Console.WriteLine(e.First()); foreach (var x in e) { Console.WriteLine(x); } }
    public static void Enm2(IEnumerable<int> e) { var q = e.Where(x => x > 1); foreach (var x in q) { } foreach (var x in q) { } }
    public static void Enm3(IEnumerable<int> e) { var l = e.ToList(); foreach (var x in l) { } foreach (var x in l) { } }
}
public static class Spans
{
    public static void A(Span<int> s, Span<byte> b, StringBuilder sb, string t)
    {
        s.Fill(0); s.Fill(default); b.Fill(0); s.Fill(1); //~ CA1855
        ArgumentNullException.ThrowIfNull(sb); ArgumentNullException.ThrowIfNull(t);
        Console.WriteLine(t.StartsWith("a", StringComparison.Ordinal)); Console.WriteLine(t.EndsWith("a", StringComparison.InvariantCulture)); Console.WriteLine(t.IndexOf("a", StringComparison.Ordinal)); Console.WriteLine(t.Contains("a", StringComparison.Ordinal));
        Console.WriteLine(string.Format(CultureInfo.InvariantCulture, "{0}", t)); sb.AppendFormat(CultureInfo.InvariantCulture, "{0}", t);
        Console.WriteLine(Regexp(b));
    }
    static int Regexp(ReadOnlySpan<byte> b) => b.Length;
    public static void Ce([ConstantExpected(Min = 5, Max = 1)] int a, [ConstantExpected(Min = "x")] int b, [ConstantExpected] object c) { Console.WriteLine($"{a}{b}{c}"); } //~ CA1856
    static readonly string Fmt = "{0}";
    public static string Fm(int n) => string.Format(CultureInfo.InvariantCulture, Fmt, n); //~ CA1863
    public static void J(string s) { var d = JsonDocument.Parse(s); Console.WriteLine(d.RootElement); var e = JsonDocument.Parse(s).RootElement; Console.WriteLine(e); }
    public static async Task Rs(StreamReader r) { while (!r.EndOfStream) { Console.WriteLine(await r.ReadLineAsync().ConfigureAwait(false)); } }
}
public class Holder : IDisposable { private readonly MemoryStream _a = new(); private readonly MemoryStream _b = new(); private Stream? _c; public Holder(Stream c) { _c = c; } public void Set() { _c = new MemoryStream(); } public void Dispose() { _a.Dispose(); GC.SuppressFinalize(this); } public void Use() { Console.WriteLine(_b); } }
public class Native1 : IDisposable { private IntPtr _p; public Native1() { _p = Alloc(); } public void Dispose() { Console.WriteLine(_p); GC.SuppressFinalize(this); } [DllImport("x")] [DefaultDllImportSearchPaths(DllImportSearchPath.System32)] private static extern IntPtr Alloc(); } //~ CA1060 CA2216
public class NotDisp { public void A() { var m = new MemoryStream(); m.WriteByte(1); } public Stream B() { var m = new MemoryStream(); return m; } public void C() { using var m = new MemoryStream(); m.WriteByte(1); } public void D() { new MemoryStream().WriteByte(1); } }
public struct StatStruct { public static readonly int A; static StatStruct() { A = 1; } public int B; } //~ CA2207
public class SelfSet { public SelfSet? Next { get; set; } public static void F(SelfSet a, SelfSet b) { ArgumentNullException.ThrowIfNull(a); a.Next = a = b; a = a.Next = b; Console.WriteLine(a); } } //~ CA2246
public class Cmp : IComparable<Cmp> { public int CompareTo(Cmp? other) => 0; public static bool operator <(Cmp a, Cmp b) => true; public static bool operator >(Cmp a, Cmp b) => true; }
[RequiresPreviewFeatures] public class Prev { public static void Go() { } }
public class UsePrev { public static void A() { Prev.Go(); } } //~ CA2252
[DynamicInterfaceCastableImplementation] public interface IDyn { void M(); static int S() => 1; int P { get; } } //~ CA2257
public interface IDynBase { void M(); }
[DynamicInterfaceCastableImplementation] public interface IDyn2 : IDynBase { } //~ CA2256
[DynamicInterfaceCastableImplementation] public interface IDyn3 : IDynBase { void IDynBase.M() { } void Extra(); } //~ CA2257
public readonly struct Num : IAdditionOperators<Num, Num, Num>, IParsable<int> { public static Num operator +(Num l, Num r) => l; public static int Parse(string s, IFormatProvider? p) => 1; public static bool TryParse(string? s, IFormatProvider? p, out int r) { r = 1; return true; } } //~ CA2260
public static class Hashing { public static void A() { Rfc2898DeriveBytes.Pbkdf2("a", new byte[1], 1, HashAlgorithmName.SHA256, 1); } }
[ModuleInitializerHolder] public class ModI { [ModuleInitializer] internal static void Init() { } }
[AttributeUsage(AttributeTargets.All)] public sealed class ModuleInitializerHolderAttribute : Attribute { }
public static class Cors { [HandleProcessCorruptedStateExceptions2] public static void A() { try { Console.WriteLine(); } catch (Exception) { } } }
[AttributeUsage(AttributeTargets.All)] public sealed class HandleProcessCorruptedStateExceptions2Attribute : Attribute { }
public class D1 { } public class D2 : D1 { } public class D3 : D2 { } public class D4 : D3 { } public class D5 : D4 { } public class D6 : D5 { } public class D7 : D6 { } //~ CA1501
public static class Complex1 { public static int F(int a, int b) { //~ CA1502
 int r = 0;
 if (a == 1 && b == 1) r++; if (a == 2 && b == 1) r++; if (a == 3 && b == 1) r++; if (a == 4 && b == 1) r++; if (a == 5 && b == 1) r++; if (a == 6 && b == 1) r++; if (a == 7 && b == 1) r++;
 if (a == 1 || b == 1) r++; if (a == 2 || b == 1) r++; if (a == 3 || b == 1) r++; if (a == 4 || b == 1) r++; if (a == 5 || b == 1) r++; if (a == 6 || b == 1) r++; if (a == 7 || b == 1) r++;
 return r; } }
public sealed class Sealed1 { protected int A { get; set; } protected void F() { } }
