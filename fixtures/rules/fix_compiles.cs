// rules: CA1047 CA1835 CA2263 UnusedVariable NotAccessedVariable IDE0290 IDE0380 ConvertToPrimaryConstructor InvokeAsExtensionMember RedundantUnsafeContext
using System;
using System.Buffers;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Numerics;
using System.Threading;
using System.Threading.Tasks;

namespace FixCompiles
{

// Initializers would leave the constructor's unsafe context.
public readonly struct Vectors
{
    private readonly byte[] _data;
    public unsafe int Length => _data.Length / sizeof(Vector2);

    public unsafe Vectors(int length) //~ ConvertToPrimaryConstructor IDE0290
    {
        _data = new byte[length * sizeof(Vector2)];
    }
}

public unsafe struct UnsafeVectors
{
    private readonly byte[] _data;
    public int Length => _data.Length / sizeof(Vector2);

    public UnsafeVectors(int length) //~ ConvertToPrimaryConstructor IDE0290
    {
        _data = new byte[length * sizeof(Vector2)];
    }
}

public class Documented
{
    private readonly int _size;

    /// <summary>Describes the constructor.</summary>
    public Documented(int size) //~ ConvertToPrimaryConstructor IDE0290
    {
        _size = size;
    }

    public int Size => _size;
}

public class Undocumented
{
    private readonly int _size;

    public Undocumented(int size) //~ ConvertToPrimaryConstructor IDE0290
    {
        _size = size;
    }

    public int Size => _size;
}

public static class Sums
{
    // `Sum` below is nearer than the one in `System.Linq`.
    public static T Sum<T>(this IEnumerable<T> source) where T : IAdditionOperators<T, T, T>, IAdditiveIdentity<T, T>
    {
        if (typeof(T) == typeof(int)) return (T)(object)Enumerable.Sum((IEnumerable<int>)source); //~ InvokeAsExtensionMember
        return source.Aggregate(T.AdditiveIdentity, static (a, b) => a + b);
    }

    public static int Largest(IEnumerable<int> source) => Enumerable.Max(source); //~ InvokeAsExtensionMember
}

public static class Streams
{
    public static Task<int> Returned(Stream s, byte[] b, CancellationToken token) => s.ReadAsync(b, 0, b.Length, token);
    public static Task Stored(Stream s, byte[] b)
    {
        var task = s.WriteAsync(b, 0, b.Length);
        return task;
    }

    public static async Task<int> Awaited(Stream s, byte[] b, CancellationToken token)
    {
        await s.WriteAsync(b, 0, b.Length, token).ConfigureAwait(false); //~ CA1835
        return await s.ReadAsync(b, 0, b.Length, token); //~ CA1835
    }
}

public class Factory;
public class Factory<T> : IFactory;
public interface IFactory;

public static class Generics
{
    static Factory Make(Type type) => new();
    static Factory<T> Make<T>() => new();
    static IFactory Build(Type type) => new Factory<int>();
    static Factory<T> Build<T>() => new();

    public static Factory Unrelated<T>() => Make(typeof(T)); //~ CA2263
    public static IFactory Related<T>() => Build(typeof(T)); //~ CA2263

    public static int Count<T>() where T : unmanaged, Enum
    {
        var n = 0;
        foreach (int value in Enum.GetValues(typeof(T))) n += value; //~ CA2263
        foreach (T value in Enum.GetValues(typeof(T))) n += value.GetHashCode(); //~ CA2263
        foreach (int value in Enum.GetValues(typeof(DayOfWeek))) n += value; //~ CA2263
        return n;
    }

    public static Array Unconstrained<T>() where T : Enum => Enum.GetValues(typeof(T)); //~ CA2263
}

public static class Discards
{
    static void Handler() { }
    static int Next() => 1;

    public static void Run()
    {
        Action? a = default!; //~ NotAccessedVariable
        a = Handler;
        int[] b = [Next()]; //~ UnusedVariable
        var c = Next(); //~ UnusedVariable
    }
}

public sealed class Sealed
{
    private protected readonly int A = 1; //~ CA1047
    protected int B => A; //~ CA1047

    public class Open
    {
        protected int C => 1;
    }
}

public static class Pointers
{
    public static MemoryHandle Moved(MemoryHandle handle, int offset)
    {
        unsafe
        {
            return new MemoryHandle(((IntPtr)handle.Pointer + offset).ToPointer());
        }
    }

    public static int Plain(int a)
    {
        unsafe //~ RedundantUnsafeContext
        {
            return a + 1;
        }
    }
}
}

namespace FixCompiles.Hidden.System.Inner
{
    public class Marker;
}

namespace FixCompiles.Hidden
{
    // `System` alone is `FixCompiles.Hidden.System` here.
    public static class Reader
    {
        public static async Task<int> Read(Stream s, byte[] b) => await s.ReadAsync(b, 0, b.Length); //~ CA1835
    }
}
