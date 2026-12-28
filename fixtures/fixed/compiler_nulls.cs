// rules: CS1956 CS8607 CS8824 CS9086
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;

public class Both<T>
{
    public virtual void Run(T a) { }
    public virtual void Run(int a) { }
}

public interface IRun { void Run(int a); }

public class Ambiguous : Both<int>, IRun { }

public class Clear : Both<string>, IRun { }

public static class Nulls<T>
{
    public static int Hash(T value, IEqualityComparer<T> comparer) => comparer.GetHashCode(value);

    public static int Guarded(T value, IEqualityComparer<T> comparer) => value is null ? 0 : comparer.GetHashCode(value);

    public static void Copy(string? a, [NotNullIfNotNull(nameof(a))] out string? b)
    {
        if (a == null)
        {
            b = null;
            return;
        }
        b = null;
    }

    public static void Good(string? a, [NotNullIfNotNull(nameof(a))] out string? b)
    {
        b = null;
        if (a != null)
            b = a;
    }
}

public static unsafe class Branches
{
    public static void M(bool z, ref Span<int> outer)
    {
        Span<int> inner = stackalloc int[1];
        ref Span<int> either = ref z ? ref inner : ref outer;
        ref Span<int> same = ref z ? ref outer : ref outer;
    }
}
