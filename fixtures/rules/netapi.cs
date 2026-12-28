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
        _ = s.ToLower(); //~ CA1304 CA1311
        _ = s.ToUpper(); //~ CA1304 CA1311
        _ = s.ToLowerInvariant(); //~ CA1308
        _ = s.ToLower(ci);
        _ = char.ToUpper(c); //~ CA1304
        _ = string.Compare(s, t, CultureInfo.InvariantCulture, CompareOptions.None); //~ CA1309
        _ = string.Compare(s, t, StringComparison.InvariantCultureIgnoreCase); //~ CA1309
        _ = s.Equals(t, StringComparison.InvariantCulture); //~ CA1309
        _ = s.ToLower() == t; //~ CA1304 CA1311 CA1862
        _ = s.ToUpperInvariant() == t.ToUpperInvariant(); //~ CA1862
        _ = s.ToLower().Contains(t, StringComparison.Ordinal); //~ CA1304 CA1311
        sb.Append(s.Substring(i)); //~ CA1846
        sb.Append(s.Substring(0, i)); //~ CA1846
        _ = int.Parse(s.Substring(1), CultureInfo.InvariantCulture); //~ CA1846
        _ = s.Substring(1) + t; //~ CA1845
        _ = string.Concat(s.Substring(1), t);
        _ = string.Concat(s.Substring(1), t.Substring(2), "x");
        _ = s.IndexOf("a", StringComparison.Ordinal) == 0; //~ CA1858 CA1865
        _ = s.IndexOf(t, StringComparison.Ordinal) == 0; //~ CA1858
        _ = s.IndexOf(t, StringComparison.Ordinal) >= 0; //~ CA2249
        _ = s.IndexOf('a') == -1; //~ CA1307 CA2249
        _ = s.IndexOf('a') != 0; //~ CA1307 CA1858
        _ = s.StartsWith("a", StringComparison.Ordinal); //~ CA1865
        _ = s.EndsWith("a"); //~ CA1310 CA1866
        _ = s.StartsWith("a"); //~ CA1310 CA1866
        _ = s.StartsWith("ab", StringComparison.Ordinal);
        _ = s.Split(new[] { 'a' }, StringSplitOptions.None); //~ CA1861
        _ = s.Length == 0 || s == ""; //~ CA1820
        _ = s != ""; //~ CA1820
        _ = string.Format(CultureInfo.InvariantCulture, "{0} {1}", s); //~ CA2241
        _ = string.Format(CultureInfo.InvariantCulture, "{0", s); //~ CA2241
        sb.AppendFormat(CultureInfo.InvariantCulture, "{1}", s); //~ CA2241
        Console.WriteLine("{0} {2}", s, t); //~ CA1303 CA2241
        _ = i.ToString().Length; //~ CA1305
        _ = string.Join("", s.ToCharArray());
        _ = Encoding.UTF8.GetBytes(s).Length;
        _ = Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(s)));
        _ = BitConverter.ToString(new byte[1]).Replace("-", ""); //~ CA1307 CA1872
    }
}

internal sealed class Collections //~ CA1812
{
    private readonly Dictionary<string, int> _d = new();
    private readonly List<int> _l = new();
    private readonly HashSet<int> _h = new();
    private static readonly int[] s_values = { 1 }; //~ CA1823
    public void M(int[] a, List<int> l, ImmutableArray<int> im, string s, HashSet<int> set, IDictionary<string, int> id)
    {
        foreach (var k in _d.Keys) { _ = _d[k]; }
        _ = _d.Keys.Contains("a"); //~ CA1841
        _ = _d.Values.Contains(1); //~ CA1841
        _ = im.ToArray().Length;
        _ = l.Any(x => x > 1);
        _ = l.Where(x => x > 1).First();
        _ = l.Count(x => x > 1) == 0; //~ CA1827
        _ = l.Count() == 0; //~ CA1829
        _ = im.Count(); //~ CA1829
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
        if (!set.Contains(1)) set.Add(1); //~ CA1868
        if (set.Contains(2)) { set.Remove(2); } //~ CA1868
        if (!id.ContainsKey("a")) id.Add("a", 1);
        if (id.ContainsKey("a")) id.Remove("a"); //~ CA1853
        if (_d.ContainsKey("b")) _ = _d["b"]; //~ CA1854
        _ = s.IndexOfAny(new[] { 'a', 'b', 'c', 'd', 'e', 'f' }); //~ CA1861 CA1870
        _ = s.IndexOfAny(['a', 'b', 'c']);
        _ = Array.Empty<int>().Length;
        _ = new int[0]; //~ CA1825
        Use(new[] { 1, 2, 3 }); //~ CA1861
        Use(new[] { 1, 2, 3 }); //~ CA1861
        _ = Enumerable.Range(0, 3).ToArray().ToList();
        _ = l.ToList().Where(x => x > 0).ToList();
        _ = l.OrderBy(x => x).Where(x => x > 0).ToList();
        _ = l.ToArray().Select(x => x);
        _ = l.Select(x => x).ToArray().Length;
        _ = l.Where(x => x > 0).Count() > 0; //~ CA1827
        _ = _l.ToImmutableList().Count;
        _ = _h.ToFrozenSet();
    }
    private static void Use(int[] x) { }
}

internal static class Guards
{
    public static void M(object o, string s, int i, IDisposable d, bool disposed)
    {
        if (o == null) throw new ArgumentNullException(nameof(o)); //~ CA1510
        if (s is null) { throw new ArgumentNullException("s"); } //~ CA1507 CA1510
        if (string.IsNullOrEmpty(s)) throw new ArgumentException("x", nameof(s));
        if (string.IsNullOrWhiteSpace(s)) throw new ArgumentException("x", nameof(s));
        if (i == 0) throw new ArgumentOutOfRangeException(nameof(i)); //~ CA1512
        if (i < 0) throw new ArgumentOutOfRangeException(nameof(i)); //~ CA1512
        if (i > 10) throw new ArgumentOutOfRangeException(nameof(i)); //~ CA1512
        if (i > 0) throw new ArgumentOutOfRangeException(nameof(i)); //~ CA1512
        if (i >= 0) throw new ArgumentOutOfRangeException(nameof(i)); //~ CA1512
        if (i < -1) throw new ArgumentOutOfRangeException(nameof(s)); //~ CA1512
        ObjectDisposedException.ThrowIf(disposed, d);
        if (disposed) throw new ObjectDisposedException(nameof(d)); //~ CA1513
        throw new ArgumentNullException("nothing", "message"); //~ CA2208
    }
    public static void Mixed(ulong value)
    {
        if (value > 0) throw new ArgumentOutOfRangeException(nameof(value)); //~ CA1512
        if (value == 0) throw new ArgumentOutOfRangeException(nameof(value)); //~ CA1512
    }
    public static void N(string first, string second)
    {
        if (first == second) throw new ArgumentException("first", "bad"); //~ CA2208
        if (first is "") throw new ArgumentException("second"); //~ CA2208
        if (second is "") throw new ArgumentException("Some message.", "second"); //~ CA1507
        throw new ArgumentNullException("first is wrong"); //~ CA2208
    }
}

internal sealed class Async //~ CA1812
{
    public async Task M(Stream s, byte[] b, CancellationToken token, Task<int> t, ValueTask<int> v, StreamReader r, SemaphoreSlim gate) //~ CA1068 CA1822
    {
        _ = await s.ReadAsync(b, 0, b.Length, token); //~ CA1835 CA2007
        await s.WriteAsync(b, 0, b.Length, token); //~ CA1835 CA2007
        _ = await s.ReadAsync(b, token); //~ CA2007
        await s.ReadAsync(b, token); //~ CA2007 CA2022
        await s.ReadExactlyAsync(b, token); //~ CA2007
        _ = s.Read(b, 0, b.Length); //~ CA1849
        s.Read(b, 0, b.Length); //~ CA1849 CA2022
        await Task.Delay(1); //~ CA2007
        await s.CopyToAsync(s); //~ CA2007
        _ = await v; //~ CA2007
        _ = await v; //~ CA2007
        _ = v.Result;
        await Task.WhenAll(t); //~ CA2007
        await Task.WhenAll(new[] { t }); //~ CA2007
        Task.WaitAll(t);
        _ = await Task.WhenAny(t); //~ CA2007
        await gate.WaitAsync(); //~ CA2007
        await Task.Factory.StartNew(() => { }); //~ CA2007 CA2008
        _ = t.ContinueWith(_ => { }); //~ CA2008
        while (!r.EndOfStream) { } //~ CA2024
        _ = r.EndOfStream; //~ CA2024
    }
}

internal sealed class Misc //~ CA1812
{
    private static readonly object s_gate = new();
    private int _x;
    private string _name = "";
    [ThreadStatic] private static int t_value = 1; //~ CA1823 CA2019
    [ThreadStatic] private int _instance; //~ CA1823 CA2259
    public unsafe void M(int n, int[] a, Span<int> span, string s, object o, IntPtr p, nint q, Type type, uint u)
    {
        for (var i = 0; i < n; i++) { Span<byte> buffer = stackalloc byte[16]; } //~ CA2014
        lock (this) { } //~ CA2002
        lock (typeof(Misc)) { } //~ CA2002
        lock (_name) { } //~ CA2002
        lock (s_gate) { }
        lock ("lock") { } //~ CA2002
        a[0] = a[0];
        _x = +_x;
        var i2 = 0; i2 = i2++;
        int x1 = 0, x2; x1 = x2 = x1;
        _ = o.GetType() == typeof(Misc);
        _ = type.GetType();
        _ = typeof(Misc).GetType();
        GC.SuppressFinalize(this); //~ CA1816
        GC.Collect();
        Thread.Sleep(0);
        _ = Unsafe.SizeOf<int>();
        _ = (IntPtr)n;
        _ = (int)p; //~ CA2020
        _ = u >> 1;
        _ = (int)q >> (int)40;
        _ = n << 32;
        _ = n >> 33;
        _ = (long)n << 64;
        _ = DayOfWeek.Monday.HasFlag(AttributeTargets.All); //~ CA2248
        _ = AttributeTargets.All.HasFlag(AttributeTargets.Class);
        _ = Guid.NewGuid() == new Guid();
        _ = new Guid();
        _ = new DateTime(2000, 1, 1).Kind;
        _ = double.NaN == n; //~ CA2242
        _ = n / 1.0 != double.NaN; //~ CA2242
        _ = (double)n == float.NaN; //~ CA2242
        _ = Environment.GetEnvironmentVariable("x");
        _ = System.Diagnostics.Process.GetCurrentProcess().Id; //~ CA1837
        _ = System.Diagnostics.Process.GetCurrentProcess().MainModule!.FileName; //~ CA1839
        _ = Environment.CurrentManagedThreadId + Thread.CurrentThread.ManagedThreadId; //~ CA1840
        var list = new List<int>();
        _ = Regex.IsMatch(s, "a*b");
        _ = new Regex("x");
        _ = JsonSerializer.Serialize(o, new JsonSerializerOptions { WriteIndented = true }); //~ CA1869
        var options = new JsonSerializerOptions(); //~ CA1869
        _ = JsonSerializer.Serialize(o, options);
        Buffer.BlockCopy(a, 0, a, 0, a.Length); //~ CA2018
        _ = new Random().Next(); //~ CA5394
        _ = Random.Shared.Next(); //~ CA5394
    }
    public void N(string name, params object[] args) //~ CA1822
    {
        _ = name.Contains("x", StringComparison.Ordinal); //~ CA1847
        using var sha = SHA256.Create();
        _ = sha.ComputeHash(new byte[1]); //~ CA1850
        _ = sha.ComputeHash(new byte[2], 0, 2); //~ CA1850
        _ = RandomNumberGenerator.GetBytes(4);
    }
}

[Flags]
internal enum Bits { None = 0, A = 1, B = 2 }

internal sealed class Ops : IComparable<Ops>, IEquatable<Ops> //~ CA1067 CA1812
{
    public int CompareTo(Ops? other) => 0;
    public bool Equals(Ops? other) => false;
    public static bool operator ==(Ops a, Ops b) => true;
    public static bool operator !=(Ops a, Ops b) => false;
}

internal struct Vec //~ CA1066
{
    public int X;
    public static Vec operator +(Vec a, Vec b) => a;
    public override bool Equals(object? obj) => false;
    public override int GetHashCode() => 0;
}

internal class Disposer : IDisposable
{
    public void Dispose() { GC.SuppressFinalize(this); }
}
internal class Derived : Disposer //~ CA1812 CA1852
{
    public new void Dispose() { }
}
internal class Res : IDisposable
{
    protected virtual void Dispose(bool disposing) { }
    public void Dispose() { Dispose(true); }
}
internal sealed class Res2 : Res //~ CA1812
{
    protected override void Dispose(bool disposing) { } //~ CA2215
}
internal static class Init
{
    [ModuleInitializer] //~ CA2255
    public static void Run() { }
}
internal static partial class Native
{
    [DllImport("x", CharSet = CharSet.Unicode)] internal static extern void A(StringBuilder s); //~ CA1838 CA5392
    [DllImport("x")] internal static extern void B(string s); //~ CA2101 CA5392
    [DllImport("x")] internal static extern void C([In, Out] string s); //~ CA1417 CA2101 CA5392
    [DllImport("x", CharSet = CharSet.Auto)] internal static extern void D(string s); //~ CA2101 CA5392
    [DllImport("x", CharSet = CharSet.Unicode)] internal static extern void E(string s); //~ CA5392
}

public class PublicRes : IDisposable { public void Dispose() { } } //~ CA1063 CA1816
internal class InternalRes : IDisposable { public void Dispose() { } } //~ CA1812 CA1852
internal sealed class SealedRes : IDisposable { public void Dispose() { } } //~ CA1812
public class PublicRes2 : IDisposable { protected virtual void Dispose(bool b) { } public void Dispose() { Dispose(true); } } //~ CA1816
internal class InternalRes2 : IDisposable { protected virtual void Dispose(bool b) { } public void Dispose() { Dispose(true); } } //~ CA1812
