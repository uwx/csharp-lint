// rules: CA1063 CA1066 CA1067 CA1068 CA1303 CA1304 CA1305 CA1307 CA1308 CA1309 CA1310 CA1311 CA1417 CA1507 CA1510 CA1512 CA1513 CA1812 CA1816 CA1820 CA1822 CA1823 CA1825 CA1827 CA1829 CA1835 CA1837 CA1838 CA1839 CA1840 CA1841 CA1845 CA1846 CA1847 CA1849 CA1850 CA1852 CA1853 CA1854 CA1858 CA1861 CA1862 CA1865 CA1866 CA1868 CA1869 CA1870 CA1872 CA2002 CA2007 CA2008 CA2014 CA2018 CA2019 CA2020 CA2022 CA2024 CA2101 CA2208 CA2215 CA2241 CA2242 CA2248 CA2249 CA2255 CA2259 CA5392 CA5394
using System;
using System.Buffers;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Collections.Frozen;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;

namespace Probe;

internal static class Strings
{
    public static void M(string s, string t, char c, StringBuilder sb, int i, CultureInfo ci)
    {
        _ = s.ToLowerInvariant();
        _ = s.ToUpperInvariant();
        _ = s.ToLowerInvariant();
        _ = s.ToLower(ci);
        _ = char.ToUpper(c);
        _ = string.Compare(s, t, CultureInfo.InvariantCulture, CompareOptions.None);
        _ = string.Compare(s, t, StringComparison.OrdinalIgnoreCase);
        _ = s.Equals(t, StringComparison.Ordinal);
        _ = s.Equals(t, StringComparison.CurrentCultureIgnoreCase);
        _ = s.Equals(t, StringComparison.OrdinalIgnoreCase);
        _ = s.ToLowerInvariant().Contains(t, StringComparison.Ordinal);
        sb.Append(s.AsSpan(i));
        sb.Append(s.AsSpan(0, i));
        _ = int.Parse(s.AsSpan(1), CultureInfo.InvariantCulture);
        _ = string.Concat(s.AsSpan(1), (t).AsSpan());
        _ = string.Concat(s.Substring(1), t);
        _ = string.Concat(s.Substring(1), t.Substring(2), "x");
        _ = s.StartsWith('a');
        _ = s.StartsWith(t, StringComparison.Ordinal);
        _ = s.Contains(t, StringComparison.Ordinal);
        _ = !s.Contains('a');
        _ = !s.StartsWith('a');
        _ = s.StartsWith('a');
        _ = s.EndsWith('a');
        _ = s.StartsWith('a');
        _ = s.StartsWith("ab", StringComparison.Ordinal);
        _ = s.Split(new[] { 'a' }, StringSplitOptions.None);
        _ = s.Length == 0 || string.IsNullOrEmpty(s);
        _ = !string.IsNullOrEmpty(s);
        _ = string.Format(CultureInfo.InvariantCulture, "{0} {1}", s);
        _ = string.Format(CultureInfo.InvariantCulture, "{0", s);
        sb.AppendFormat(CultureInfo.InvariantCulture, "{1}", s);
        Console.WriteLine("{0} {2}", s, t);
        _ = i.ToString().Length;
        _ = string.Join("", s.ToCharArray());
        _ = Encoding.UTF8.GetBytes(s).Length;
        _ = Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(s)));
        _ = Convert.ToHexString(new byte[1]);
    }
}

internal sealed class Collections
{
    private readonly Dictionary<string, int> _d = new();
    private readonly List<int> _l = new();
    private readonly HashSet<int> _h = new();
    private static readonly int[] s_values = { 1 };
    public void M(int[] a, List<int> l, ImmutableArray<int> im, string s, HashSet<int> set, IDictionary<string, int> id)
    {
        foreach (var k in _d.Keys) { _ = _d[k]; }
        _ = _d.ContainsKey("a");
        _ = _d.ContainsValue(1);
        _ = im.ToArray().Length;
        _ = l.Any(x => x > 1);
        _ = l.Where(x => x > 1).First();
        _ = !l.Any(x => x > 1);
        _ = l.Count == 0;
        _ = im.Length;
        _ = im.First();
        _ = l.First();
        _ = l.Last();
        _ = l.FirstOrDefault();
        _ = l.ElementAt(0);
        _ = a.First();
        _ = l.Min();
        _ = a.Max();
        _ = l.Find(x => x > 0);
        _ = l.FirstOrDefault(x => x > 0);
        _ = a.FirstOrDefault(x => x > 0);
        _ = l.Any(x => x == 1);
        _ = a.All(x => x > 0);
        set.Add(1);
        set.Remove(2);
        if (!id.ContainsKey("a")) id.Add("a", 1);
        id.Remove("a");
        if (_d.TryGetValue("b", out var value1)) _ = value1;
        _ = s.AsSpan().IndexOfAny(values);
        _ = s.IndexOfAny(['a', 'b', 'c']);
        _ = Array.Empty<int>().Length;
        _ = Array.Empty<int>();
        Use(new[] { 1, 2, 3 });
        Use(new[] { 1, 2, 3 });
        _ = Enumerable.Range(0, 3).ToArray().ToList();
        _ = l.ToList().Where(x => x > 0).ToList();
        _ = l.OrderBy(x => x).Where(x => x > 0).ToList();
        _ = l.ToArray().Select(x => x);
        _ = l.Select(x => x).ToArray().Length;
        _ = l.Where(x => x > 0).Any();
        _ = _l.ToImmutableList().Count;
        _ = _h.ToFrozenSet();
    }
    private static void Use(int[] x) { }
    private static readonly System.Buffers.SearchValues<char> values = System.Buffers.SearchValues.Create(new[] { 'a', 'b', 'c', 'd', 'e', 'f' });

}

internal static class Guards
{
    public static void M(object o, string s, int i, IDisposable d, bool disposed)
    {
        ArgumentNullException.ThrowIfNull(o);
        ArgumentNullException.ThrowIfNull(s);
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("x", nameof(s));
        if (string.IsNullOrWhiteSpace(s)) throw new ArgumentException("x", nameof(s));
        ArgumentOutOfRangeException.ThrowIfZero(i);
        ArgumentOutOfRangeException.ThrowIfNegative(i);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(i, 10);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(i, 0);
        ArgumentOutOfRangeException.ThrowIfGreaterThanOrEqual(i, 0);
        if (i < -1) throw new ArgumentOutOfRangeException(nameof(s));
        ObjectDisposedException.ThrowIf(disposed, d);
        if (disposed) throw new ObjectDisposedException(nameof(d));
        throw new ArgumentNullException("nothing", "message");
    }
    public static void Mixed(ulong value)
    {
        if (value > 0) throw new ArgumentOutOfRangeException(nameof(value));
        ArgumentOutOfRangeException.ThrowIfZero(value);
    }
    public static void N(string first, string second)
    {
        if (first == second) throw new ArgumentException("bad", nameof(first));
        if (first is "") throw new ArgumentException("second");
        if (second is "") throw new ArgumentException("Some message.", nameof(second));
        throw new ArgumentNullException("first is wrong");
    }
}

internal sealed class Async
{
    public async Task M(Stream s, byte[] b, CancellationToken token, Task<int> t, ValueTask<int> v, StreamReader r, SemaphoreSlim gate)
    {
        _ = await s.ReadAsync(global::System.MemoryExtensions.AsMemory(b, 0, b.Length), token).ConfigureAwait(false);
        await s.WriteAsync(global::System.MemoryExtensions.AsMemory(b, 0, b.Length), token).ConfigureAwait(false);
        _ = await s.ReadAsync(b, token).ConfigureAwait(false);
        await s.ReadAsync(b, token).ConfigureAwait(false);
        await s.ReadExactlyAsync(b, token).ConfigureAwait(false);
        _ = await s.ReadAsync(global::System.MemoryExtensions.AsMemory(b, 0, b.Length), token).ConfigureAwait(false);
        await s.ReadAsync(global::System.MemoryExtensions.AsMemory(b, 0, b.Length), token).ConfigureAwait(false);
        await Task.Delay(1).ConfigureAwait(false);
        await s.CopyToAsync(s).ConfigureAwait(false);
        _ = await v.ConfigureAwait(false);
        _ = await v.ConfigureAwait(false);
        _ = v.Result;
        await Task.WhenAll(t).ConfigureAwait(false);
        await Task.WhenAll(new[] { t }).ConfigureAwait(false);
        Task.WaitAll(t);
        _ = await Task.WhenAny(t).ConfigureAwait(false);
        await gate.WaitAsync().ConfigureAwait(false);
        await Task.Factory.StartNew(() => { }).ConfigureAwait(false);
        _ = t.ContinueWith(_ => { });
        while (!r.EndOfStream) { }
        _ = r.EndOfStream;
    }
}

internal sealed class Misc
{
    private static readonly object s_gate = new();
    private int _x;
    private string _name = "";
    public unsafe void M(int n, int[] a, Span<int> span, string s, object o, IntPtr p, nint q, Type type, uint u)
    {
        for (var i = 0; i < n; i++) { Span<byte> buffer = stackalloc byte[16]; }
        lock (this) { }
        lock (typeof(Misc)) { }
        lock (_name) { }
        lock (s_gate) { }
        lock ("lock") { }
        a[0] = a[0];
        _x = +_x;
        var i2 = 0; i2 = i2++;
        int x1 = 0, x2; x1 = x2 = x1;
        _ = o.GetType() == typeof(Misc);
        _ = type.GetType();
        _ = typeof(Misc).GetType();
        GC.SuppressFinalize(this);
        GC.Collect();
        Thread.Sleep(0);
        _ = Unsafe.SizeOf<int>();
        _ = (IntPtr)n;
        _ = (int)p;
        _ = u >> 1;
        _ = (int)q >> (int)40;
        _ = n << 32;
        _ = n >> 33;
        _ = (long)n << 64;
        _ = DayOfWeek.Monday.HasFlag(AttributeTargets.All);
        _ = AttributeTargets.All.HasFlag(AttributeTargets.Class);
        _ = Guid.NewGuid() == new Guid();
        _ = new Guid();
        _ = new DateTime(2000, 1, 1).Kind;
        _ = double.IsNaN(n);
        _ = !double.IsNaN(n / 1.0);
        _ = double.IsNaN((double)n);
        _ = Environment.GetEnvironmentVariable("x");
        _ = System.Environment.ProcessId;
        _ = System.Environment.ProcessPath;
        _ = Environment.CurrentManagedThreadId + System.Environment.CurrentManagedThreadId;
        var list = new List<int>();
        _ = Regex.IsMatch(s, "a*b");
        _ = new Regex("x");
        _ = JsonSerializer.Serialize(o, new JsonSerializerOptions { WriteIndented = true });
        var options = new JsonSerializerOptions();
        _ = JsonSerializer.Serialize(o, options);
        Buffer.BlockCopy(a, 0, a, 0, a.Length);
        _ = new Random().Next();
        _ = Random.Shared.Next();
    }
    public void N(string name, params object[] args)
    {
        _ = name.Contains('x', StringComparison.Ordinal);
        using var sha = SHA256.Create();
        _ = SHA256.HashData(new byte[1]);
        _ = sha.ComputeHash(new byte[2], 0, 2);
        _ = RandomNumberGenerator.GetBytes(4);
    }
}

[Flags]
internal enum Bits { None = 0, A = 1, B = 2 }

internal sealed class Ops : IComparable<Ops>, IEquatable<Ops>
{
    public int CompareTo(Ops? other) => 0;
    public bool Equals(Ops? other) => false;
    public static bool operator ==(Ops a, Ops b) => true;
    public static bool operator !=(Ops a, Ops b) => false;

    public override bool Equals(object obj) => obj is Ops other && Equals(other);
}

internal struct Vec : System.IEquatable<Vec>
{
    public int X;
    public static Vec operator +(Vec a, Vec b) => a;
    public override bool Equals(object? obj) => false;
    public override int GetHashCode() => 0;

    public bool Equals(Vec other) => Equals((object)other);
}

internal class Disposer : IDisposable
{
    public void Dispose() { GC.SuppressFinalize(this); }
}
internal sealed class Derived : Disposer
{
    public new void Dispose() { }
}
internal class Res : IDisposable
{
    protected virtual void Dispose(bool disposing) { }
    public void Dispose() { Dispose(true); }
}
internal sealed class Res2 : Res
{
    protected override void Dispose(bool disposing) { }
}
internal static class Init
{
    [ModuleInitializer]
    public static void Run() { }
}
internal static partial class Native
{
    [DllImport("x", CharSet = CharSet.Unicode)] internal static extern void A(StringBuilder s);
    [DllImport("x", CharSet = System.Runtime.InteropServices.CharSet.Unicode)] internal static extern void B(string s);
    [DllImport("x", CharSet = System.Runtime.InteropServices.CharSet.Unicode)] internal static extern void C([In, Out] string s);
    [DllImport("x", CharSet = CharSet.Auto)] internal static extern void D(string s);
    [DllImport("x", CharSet = CharSet.Unicode)] internal static extern void E(string s);
}

public class PublicRes : IDisposable { public void Dispose() { } }
internal sealed class InternalRes : IDisposable { public void Dispose() { } }
internal sealed class SealedRes : IDisposable { public void Dispose() { } }
public class PublicRes2 : IDisposable { protected virtual void Dispose(bool b) { } public void Dispose() { Dispose(true); } }
internal class InternalRes2 : IDisposable { protected virtual void Dispose(bool b) { } public void Dispose() { Dispose(true); } }
