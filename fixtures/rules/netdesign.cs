// rules: CA1001 CA1002 CA1024 CA1028 CA1030 CA1036 CA1062 CA1063 CA1065 CA1068 CA1305 CA1309 CA1310 CA1711 CA1712 CA1716 CA1720 CA1721 CA1724 CA1725 CA1727 CA1815 CA1822 CA1823 CA1826 CA1827 CA1830 CA1831 CA1832 CA1833 CA1848 CA1860 CA1861 CA1873 CA2002 CA2007 CA2017 CA2021 CA2201 CA2225 CA2231 CA2247 CA2251 CA2253 CA2254 CA2263 CS8425
using System;
using System.Buffers;
using System.Collections;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Linq.Expressions;
using System.Numerics;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.Extensions.Logging;

namespace Probe;

public static class Logs
{
    public static void M(ILogger log, string user, int n, Exception e)
    {
        log.LogInformation($"user {user}"); //~ CA1848 CA1873 CA2254
        log.LogInformation("user " + user); //~ CA1848 CA2254
        log.LogInformation("user {0}", user); //~ CA1848 CA1873 CA2253
        log.LogInformation("user {user} {n}", user); //~ CA1727 CA1848 CA1873 CA2017
        log.LogInformation("user {User}", user); //~ CA1848 CA1873
        log.LogInformation("user {User} {n}", user, n); //~ CA1727 CA1848 CA1873
        log.LogWarning("failed {Count}", ExpensiveCount()); //~ CA1848
        log.LogError(e, "x"); //~ CA1848
        log.Log(LogLevel.Debug, "y"); //~ CA1848
    }
    private static int ExpensiveCount() => 1;
}

public class Spans
{
    public void M(string s, int[] a, byte[] bytes, Stream stream, CancellationToken ct, StringBuilder sb, List<int> l, ImmutableArray<int> im, IReadOnlyList<int> ro, int[] a2) //~ CA1002 CA1068 CA1822
    {
        foreach (var x in s.Substring(1)) { } //~ CA1062
        _ = s.AsSpan().ToString() == "x";
        ReadOnlySpan<char> span = s.Substring(2);
        _ = a[1..]; //~ CA1062
        ReadOnlySpan<int> r = a[1..]; //~ CA1832
        Memory<int> m = a[..2]; //~ CA1833
        _ = a.AsSpan()[1..];
        ReadOnlySpan<char> r2 = s[1..]; //~ CA1831
        ReadOnlySpan<byte> rb = bytes.AsSpan(1, 2).ToArray();
        sb.Append(1.ToString()); //~ CA1062 CA1305 CA1830
        sb.Append(string.Join(",", a));
        sb.Append("a" + s);
        sb.Append($"{s}"); //~ CA1305
        sb.Append('x').Append(string.Format("{0}", s)); //~ CA1305
        sb.Append(s, 0, s.Length);
        _ = l.First();
        _ = im.FirstOrDefault();
        _ = ro.Last(); //~ CA1826
        _ = a.Any(); //~ CA1860
        _ = l.Count(x => x > 0) > 0; //~ CA1827
        _ = string.Join(",", l.ToArray()).Length; //~ CA1062
        _ = s.CompareTo("a") == 0; //~ CA1310
        _ = string.Compare(s, "a") == 0; //~ CA1309 CA1310 CA2251
        _ = string.Compare(s, "a", StringComparison.Ordinal) != 0; //~ CA2251
        _ = string.CompareOrdinal(s, "b") == 0; //~ CA2251
        _ = a.SequenceEqual(a2);
        _ = a == a2.AsSpan().ToArray();
        _ = string.Join(",", new string[] { s });
        _ = string.Concat(new[] { s });
        _ = Math.Min(Math.Max(1, 2), 3);
        var cf = CompositeFormat.Parse("{0}");
        _ = string.Format(CultureInfo.InvariantCulture, "{0}-{1}", s, s);
        _ = Enumerable.Range(0, 3).Cast<object>().OfType<string>();
        _ = new int[] { 1 }.OfType<string>(); //~ CA1861 CA2021
        _ = l.Cast<string>(); //~ CA2021
        _ = new[] { "a" }.OfType<int>(); //~ CA1861 CA2021
        _ = 0 <= l.Count;
        _ = l.ToArray().Length == 0;
        _ = bytes.Length >= 0; //~ CA1062
        stream.ReadExactlyAsync(bytes).AsTask().Wait(); //~ CA1062
        var dict = new Dictionary<string, int>();
        if (dict.TryGetValue(s, out var v)) { } else { dict[s] = 1; }
        _ = dict.Keys.Count(k => k == s);
        _ = dict.Where(p => p.Key == s).Count();
        _ = l.Select(x => x).Count(x => x > 0);
        _ = new Dictionary<string, int>(StringComparer.Ordinal);
        _ = new HashSet<string>(l.Select(x => x.ToString())); //~ CA1305
        Thread.VolatileWrite(ref a[0], 1);
        _ = Unsafe.Add(ref a[0], 1);
        _ = Marshal.SizeOf(typeof(int)); //~ CA2263
        var semaphore = new SemaphoreSlim(1);
        _ = semaphore.WaitAsync(ct);
    }
}

public class Tasks //~ CA1724
{
    public async Task M(CancellationToken token, Stream s, byte[] b, ValueTask<int> v, Task<int> t, List<Task> tasks) //~ CA1002 CA1068
    {
        await Task.Delay(100); //~ CA2007
        await s.WriteAsync(b); //~ CA1062 CA2007
        await s.FlushAsync(); //~ CA2007
        await s.CopyToAsync(Stream.Null); //~ CA2007
        await File.ReadAllTextAsync("x"); //~ CA2007
        await Other(token: default); //~ CA2007
        await Other(); //~ CA2007
        await Task.WhenAll(tasks); //~ CA2007
        Task.WaitAll(t);
        _ = v.GetAwaiter().GetResult();
        _ = await v; //~ CA2007
        await Task.WhenAny(t); //~ CA2007
        _ = new TaskCompletionSource(TaskContinuationOptions.RunContinuationsAsynchronously); //~ CA2247
        _ = new TaskCompletionSource<int>(TaskContinuationOptions.RunContinuationsAsynchronously); //~ CA2247
        lock (this) { } //~ CA2002
        await foreach (var x in Stream2()) { } //~ CA2007
    }
    private static Task Other(CancellationToken token = default) => Task.CompletedTask;
    private static async IAsyncEnumerable<int> Stream2(CancellationToken token = default) { await Task.Yield(); yield return 1; } //~ CS8425
    public static async IAsyncEnumerable<int> Stream3(CancellationToken token) { await Task.Yield(); yield return 1; } //~ CS8425
}

public enum Color { ColorRed, ColorGreen } //~ CA1712
public enum Flag : long { None } //~ CA1028 CA1711
[Flags] public enum Permissions { None, Read, Write } //~ CA1724

public class Money
{
    public static Money operator +(Money a, Money b) => a; //~ CA2225
    public static implicit operator int(Money m) => 0; //~ CA2225
    public static Money operator -(Money a, Money b) => a; //~ CA2225
}

public class Gets
{
    private readonly int[] _a = new int[1];
    public int[] GetItems() => (int[])_a.Clone();
    public List<int> GetList() { return new List<int>(); } //~ CA1002 CA1024 CA1822
    public string GetName() { return "x"; } //~ CA1024 CA1822
    public int Name => throw new InvalidOperationException(); //~ CA1721 CA1822
    public override string ToString() => throw new Exception(); //~ CA1065 CA2201
    public override bool Equals(object? o) => throw new Exception(); //~ CA1065 CA1725 CA2201
    public override int GetHashCode() { throw new Exception(); } //~ CA1065 CA2201
    static Gets() { throw new Exception(); } //~ CA1065 CA2201
    public object this[int i] => throw new Exception(); //~ CA1065 CA2201
    public void Stop() { } //~ CA1822
    public void Delegate(int @object) { } //~ CA1720 CA1822
    public event EventHandler? Changed;
    protected virtual void OnChanged(EventArgs e) => Changed?.Invoke(this, e);
    public void Raise() { Changed?.Invoke(null, EventArgs.Empty); Changed?.Invoke(this, null!); } //~ CA1030
}

public interface IExplicit { void Do(); } //~ CA1716
public class Explicit : IExplicit { void IExplicit.Do() { } }

public class Holder : IDisposable //~ CA1063
{
    private readonly MemoryStream _s = new(); //~ CA1823
    public void Dispose() { GC.SuppressFinalize(this); } //~ CA1063
}
public class NoDispose { private readonly MemoryStream _s = new(); public int L => (int)_s.Length; } //~ CA1001

public sealed class Both : IComparable //~ CA1036
{
    public int CompareTo(object? o) => 0; //~ CA1725
}

public struct Pair : IEquatable<Pair> //~ CA1815 CA2231
{
    public static Pair operator +(Pair a, Pair b) => a; //~ CA2225
    public override bool Equals(object? obj) => true;
    public bool Equals(Pair other) => true;
    public override int GetHashCode() => 1;
}

public class Vecs
{
    public void M(Span<int> s, int[] a, object o, Type t, Vector<int> v)
    {
        var x = 1; x = x;
        a[x++] = a[x++]; //~ CA1062
        var y = x = 2;
        _ = nameof(M) == null;
        _ = new ArraySegment<int>(a, 0, 1).Count;
        Array.Resize(ref a, 1);
        _ = a.GetType().IsInstanceOfType(typeof(int));
        _ = typeof(int).IsAssignableFrom(o.GetType()); //~ CA1062
        ThreadPool.QueueUserWorkItem(_ => { });
    }
    public void N(Expression<Func<int, bool>> e) { } //~ CA1822
}
