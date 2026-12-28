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
        log.LogInformation($"user {user}");
        log.LogInformation("user " + user);
        log.LogInformation("user {0}", user);
        log.LogInformation("user {user} {n}", user);
        log.LogInformation("user {User}", user);
        log.LogInformation("user {User} {n}", user, n);
        log.LogWarning("failed {Count}", ExpensiveCount());
        log.LogError(e, "x");
        log.Log(LogLevel.Debug, "y");
    }
    private static int ExpensiveCount() => 1;
}

public class Spans
{
    public void M(string s, int[] a, byte[] bytes, Stream stream, CancellationToken ct, StringBuilder sb, List<int> l, ImmutableArray<int> im, IReadOnlyList<int> ro, int[] a2)
    {
        foreach (var x in s.Substring(1)) { }
        _ = s.AsSpan().ToString() == "x";
        ReadOnlySpan<char> span = s.Substring(2);
        _ = a[1..];
        ReadOnlySpan<int> r = a.AsSpan()[1..];
        Memory<int> m = a.AsMemory()[..2];
        _ = a.AsSpan()[1..];
        ReadOnlySpan<char> r2 = s.AsSpan()[1..];
        ReadOnlySpan<byte> rb = bytes.AsSpan(1, 2).ToArray();
        sb.Append(1);
        sb.Append(string.Join(",", a));
        sb.Append("a" + s);
        sb.Append($"{s}");
        sb.Append('x').Append(string.Format("{0}", s));
        sb.Append(s, 0, s.Length);
        _ = l.First();
        _ = im.FirstOrDefault();
        _ = ro[ro.Count - 1];
        _ = a.Length != 0;
        _ = l.Any(x => x > 0);
        _ = string.Join(",", l.ToArray()).Length;
        _ = s.CompareTo("a") == 0;
        _ = string.Equals(s, "a", StringComparison.CurrentCulture);
        _ = !string.Equals(s, "a", StringComparison.Ordinal);
        _ = string.Equals(s, "b", StringComparison.Ordinal);
        _ = a.SequenceEqual(a2);
        _ = a == a2.AsSpan().ToArray();
        _ = string.Join(",", new string[] { s });
        _ = string.Concat(new[] { s });
        _ = Math.Min(Math.Max(1, 2), 3);
        var cf = CompositeFormat.Parse("{0}");
        _ = string.Format(CultureInfo.InvariantCulture, "{0}-{1}", s, s);
        _ = Enumerable.Range(0, 3).Cast<object>().OfType<string>();
        _ = values.OfType<string>();
        _ = l.Cast<string>();
        _ = new[] { "a" }.OfType<int>();
        _ = 0 <= l.Count;
        _ = l.ToArray().Length == 0;
        _ = bytes.Length >= 0;
        stream.ReadExactlyAsync(bytes).AsTask().Wait();
        var dict = new Dictionary<string, int>();
        if (dict.TryGetValue(s, out var v)) { } else { dict[s] = 1; }
        _ = dict.Keys.Count(k => k == s);
        _ = dict.Where(p => p.Key == s).Count();
        _ = l.Select(x => x).Count(x => x > 0);
        _ = new Dictionary<string, int>(StringComparer.Ordinal);
        _ = new HashSet<string>(l.Select(x => x.ToString()));
        Thread.VolatileWrite(ref a[0], 1);
        _ = Unsafe.Add(ref a[0], 1);
        _ = Marshal.SizeOf<int>();
        var semaphore = new SemaphoreSlim(1);
        _ = semaphore.WaitAsync(ct);
    }
    private static readonly int[] values = new int[] { 1 };

}

public class Tasks
{
    public async Task M(CancellationToken token, Stream s, byte[] b, ValueTask<int> v, Task<int> t, List<Task> tasks)
    {
        await Task.Delay(100).ConfigureAwait(false);
        await s.WriteAsync(b).ConfigureAwait(false);
        await s.FlushAsync().ConfigureAwait(false);
        await s.CopyToAsync(Stream.Null).ConfigureAwait(false);
        await File.ReadAllTextAsync("x").ConfigureAwait(false);
        await Other(token: default).ConfigureAwait(false);
        await Other().ConfigureAwait(false);
        await Task.WhenAll(tasks).ConfigureAwait(false);
        Task.WaitAll(t);
        _ = v.GetAwaiter().GetResult();
        _ = await v.ConfigureAwait(false);
        await Task.WhenAny(t).ConfigureAwait(false);
        _ = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        _ = new TaskCompletionSource<int>(TaskCreationOptions.RunContinuationsAsynchronously);
        lock (this) { }
        await foreach (var x in Stream2().ConfigureAwait(false)) { }
    }
    private static Task Other(CancellationToken token = default) => Task.CompletedTask;
    private static async IAsyncEnumerable<int> Stream2(CancellationToken token = default) { await Task.Yield(); yield return 1; }
    public static async IAsyncEnumerable<int> Stream3(CancellationToken token) { await Task.Yield(); yield return 1; }
}

public enum Color { ColorRed, ColorGreen }
public enum Flag { None }
[Flags] public enum Permissions { None, Read, Write }

public class Money
{
    public static Money operator +(Money a, Money b) => a;

    public static Money Add(Money a, Money b) => a + b;
    public static implicit operator int(Money m) => 0;

    public int ToInt32() => (int)this;
    public static Money operator -(Money a, Money b) => a;

    public static Money Subtract(Money a, Money b) => a - b;
}

public class Gets
{
    private readonly int[] _a = new int[1];
    public int[] GetItems() => (int[])_a.Clone();
    public List<int> GetList() { return new List<int>(); }
    public string GetName() { return "x"; }
    public int Name => throw new InvalidOperationException();
    public override string ToString() => throw new Exception();
    public override bool Equals(object? o) => throw new Exception();
    public override int GetHashCode() { throw new Exception(); }
    static Gets() { throw new Exception(); }
    public object this[int i] => throw new Exception();
    public void Stop() { }
    public void Delegate(int @object) { }
    public event EventHandler? Changed;
    protected virtual void OnChanged(EventArgs e) => Changed?.Invoke(this, e);
    public void Raise() { Changed?.Invoke(null, EventArgs.Empty); Changed?.Invoke(this, null!); }
}

public interface IExplicit { void Do(); }
public class Explicit : IExplicit { void IExplicit.Do() { } }

public class Holder : IDisposable
{
    private readonly MemoryStream _s = new();
    public void Dispose() { GC.SuppressFinalize(this); }
}
public class NoDispose { private readonly MemoryStream _s = new(); public int L => (int)_s.Length; }

public sealed class Both : IComparable
{
    public int CompareTo(object? o) => 0;

    public override bool Equals(object obj) => obj is Both other && CompareTo(other) == 0;

    public override int GetHashCode() => 0;

    public static bool operator ==(Both left, Both right) => left.CompareTo(right) == 0;

    public static bool operator !=(Both left, Both right) => left.CompareTo(right) != 0;

    public static bool operator <(Both left, Both right) => left.CompareTo(right) < 0;

    public static bool operator >(Both left, Both right) => left.CompareTo(right) > 0;

    public static bool operator <=(Both left, Both right) => left.CompareTo(right) <= 0;

    public static bool operator >=(Both left, Both right) => left.CompareTo(right) >= 0;
}

public struct Pair : IEquatable<Pair>
{
    public static Pair operator +(Pair a, Pair b) => a;

    public static Pair Add(Pair a, Pair b) => a + b;
    public override bool Equals(object? obj) => true;
    public bool Equals(Pair other) => true;
    public override int GetHashCode() => 1;

    public static bool operator ==(Pair left, Pair right) => left.Equals(right);
    public static bool operator !=(Pair left, Pair right) => !left.Equals(right);
}

public class Vecs
{
    public void M(Span<int> s, int[] a, object o, Type t, Vector<int> v)
    {
        var x = 1; x = x;
        a[x++] = a[x++];
        var y = x = 2;
        _ = nameof(M) == null;
        _ = new ArraySegment<int>(a, 0, 1).Count;
        Array.Resize(ref a, 1);
        _ = a.GetType().IsInstanceOfType(typeof(int));
        _ = typeof(int).IsAssignableFrom(o.GetType());
        ThreadPool.QueueUserWorkItem(_ => { });
    }
    public void N(Expression<Func<int, bool>> e) { }
}
