// rules: CA1831 CA1832 CA1833 CA2225 CA2009 CA2237 CA1027 CA1008 CA1028 CA1032 CA1067 IDE0016 InvertCondition.1 SYSLIB1054 ForStatementConditionIsTrue ZeroIndexFromEnd CanSimplifyDictionaryTryGetValueWithGetValueOrDefault DuplicatedSwitchSectionBodies UnusedLocalFunction.Compiler TypeParameterCanBeVariant ConvertConstructorToMemberInitializers ReplaceWithPrimaryConstructorParameter DuplicatedSwitchExpressionArms PartialMethodParameterNameMismatch ThreadStaticAtInstanceField ConvertIfDoToWhile UseRawString UnusedAnonymousMethodSignature UnusedVariable CS0168 UnusedVariable.Compiler IDE0076
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Runtime.InteropServices;
using System.Runtime.Serialization;

[assembly: SuppressMessage("Style", "X", Scope = "type", Target = "~T:Types.Money")]

namespace Types;

public class Money
{
    public int Cents { get; }
    public Money(int cents) => Cents = cents;

    public static Money operator +(Money a, Money b) => new Money(a.Cents + b.Cents);

    public static Money Add(Money a, Money b) => a + b;
    public static Money operator -(Money a) => new Money(-a.Cents);

    public static Money Negate(Money a) => -a;
    public static Money operator ++(Money a) => new Money(a.Cents + 1);
    public static implicit operator int(Money a) => a.Cents;

    public int ToInt32() => (int)this;
    public static explicit operator Money(long a) => new Money((int)a);

    public static Money FromInt64(long a) => (Money)a;
}

[Flags]
public enum Color
{
    None = 0,
    Red = 1,
    Green = 2,
    Blue = 4,
    White = 7
}

public enum Small { A, B }
[Flags]
public enum Big : long { A, B = 1L << 40 }

public class BadThing : Exception
{
    public BadThing() { }

    public BadThing(string message) : base(message) { }

    public BadThing(string message, Exception innerException) : base(message, innerException) { }
}

public class WorseThing : Exception
{
    public WorseThing(string message) : base(message) { }

    public WorseThing() { }

    public WorseThing(string message, Exception innerException) : base(message, innerException) { }
}

public class FileThing : System.IO.IOException
{
    public FileThing(int a) { }
}

public class Point : IEquatable<Point>
{
    public int X;

    public bool Equals(Point? other) => other != null && other.X == X;

    public override bool Equals(object obj) => obj is Point other && Equals(other);
}

public class Hidden : IEquatable<Hidden>
{
    bool IEquatable<Hidden>.Equals(Hidden? other) => other != null;
}

[Serializable]
public class Box : ISerializable
{
    public void GetObjectData(SerializationInfo info, StreamingContext context) { }
}

public class Settings
{
    private int size = 4;
    private readonly string name = "a";
    public bool Open { get; set; } = true;


    public string Text() => name + size++;
}

public class TwoWays
{
    private int size;
    public TwoWays() { size = 4; }
    public TwoWays(int a) { size += a; }
    public int Size() => size;
}

public class Service(string path, int depth)
{
    private readonly string _path = path;

    public string Path() => this._path + _path.Length;
    public int Depth(int path) => depth + _path.Length + path;
    public int Two() => depth * 2;
}

public class Named(string path)
{
    public string Path() => path + path;
}

public interface ISource<out T> { T Get(); }
public interface ISink<in T> { void Put(T value); }

public partial class Parts
{
    partial void Run(int count);
    partial void Run(int count) { Console.WriteLine(count + count); }

    private int once;
    public int Once() => once++;
}

public static class Uses
{
    public static void Take(ReadOnlySpan<char> s) { }
    public static void TakeInts(ReadOnlySpan<int> s) { }
    public static void Write(Span<int> s) { }
    public static void Mem(ReadOnlyMemory<char> s) { }

    public static void Slices(string s, int[] a)
    {
        Take(s.AsSpan()[1..3]);
        TakeInts(a.AsSpan()[1..]);
        Write(a.AsSpan()[..2]);
    }

    public static ImmutableList<int> Same(ImmutableList<int> l) => l;

    public static int Lookup(Dictionary<string, int> d, string k) => d.GetValueOrDefault(k, 5);
    public static string? LookupText(Dictionary<string, string> d, string k) => d.GetValueOrDefault(k);
    public static int? LookupNone(Dictionary<string, int> d, string k) => d.TryGetValue(k, out var v) ? v : null;
    public static int LookupCall(Dictionary<string, int> d, string k) => d.TryGetValue(k, out var v) ? v : Math.Abs(3);
    public static string? Find(List<string> l) => l.Any(x => x == "a") ? l.First(x => x == "a") : null;

    public static int Kinds(int a)
    {
        switch (a)
        {
            case 1:
            case 2:
                Console.WriteLine();
                return 2;
            default:
                return 4;
        }
    }

    public static int Shapes(object o)
    {
        switch (o)
        {
            case string { Length: var x }:
                return Math.Abs(x);
            case List<int> { Count: var x }:
                return Math.Abs(x);
            default:
                return 4;
        }
    }

    public static Money Arms(int a) => a switch
    {
        1 or 2 => new Money(1),
        > 5 and < 9 => new Money(3),
        _ => new Money(3)
    };

    public static void Loops(int a)
    {
        while (a < 5)
        {
                a++;
            }

        for (; ;)
        {
            if (a++ > 30) break;
        }

        while (a < 50) a++;
    }

    public static string Text() => """
one {0}
  two \n

""";

    public static int LastOf(int[] a) => a[^1];

    public static void Handlers()
    {
        Action<int> f = delegate { Console.WriteLine(); };
        f(1);
    }

    public static void Unread(object o, string s)
    {
        if (o is string _) Console.WriteLine();
        if (int.TryParse(s, out var _)) Console.WriteLine();
        if (int.TryParse(s, out int _)) Console.WriteLine();
        var (p, _) = (1, 2);
        Console.WriteLine(p);
        try { Console.WriteLine(); }
        catch (Exception) { Console.WriteLine(); }
    }

    private class Inner
    {
        private string value = "";
        public void Set(string given)
        {
            value = given ?? throw new ArgumentNullException(nameof(given));
        }

        public string Get() => value;
    }

    public static object Make() => new Inner();
}

internal static partial class Native
{
    [LibraryImport("user32", SetLastError = true)]
    public static partial int GetSystemMetrics(int index);

    [DllImport("user32")]
    public static extern bool SetIt(string s);
}
