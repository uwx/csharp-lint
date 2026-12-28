// rules: CA1831 CA1832 CA1833 CA2225 CA2009 CA2237 CA1027 CA1008 CA1028 CA1032 CA1067 IDE0016 InvertCondition.1 SYSLIB1054 ForStatementConditionIsTrue ZeroIndexFromEnd CanSimplifyDictionaryTryGetValueWithGetValueOrDefault DuplicatedSwitchSectionBodies UnusedLocalFunction.Compiler TypeParameterCanBeVariant ConvertConstructorToMemberInitializers ReplaceWithPrimaryConstructorParameter DuplicatedSwitchExpressionArms PartialMethodParameterNameMismatch ThreadStaticAtInstanceField ConvertIfDoToWhile UseRawString UnusedAnonymousMethodSignature UnusedVariable CS0168 UnusedVariable.Compiler IDE0076
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Runtime.InteropServices;
using System.Runtime.Serialization;

[assembly: SuppressMessage("Style", "X", Scope = "type", Target = "~T:Nothing.Here")] //~ IDE0076
[assembly: SuppressMessage("Style", "X", Scope = "type", Target = "~T:Types.Money")]

namespace Types;

public class Money
{
    public int Cents { get; }
    public Money(int cents) => Cents = cents;

    public static Money operator +(Money a, Money b) => new Money(a.Cents + b.Cents); //~ CA2225
    public static Money operator -(Money a) => new Money(-a.Cents); //~ CA2225
    public static Money operator ++(Money a) => new Money(a.Cents + 1); //~ CA2225
    public static implicit operator int(Money a) => a.Cents; //~ CA2225
    public static explicit operator Money(long a) => new Money((int)a); //~ CA2225
}

public enum Color //~ CA1008 CA1027
{
    Red = 1,
    Green = 2,
    Blue = 4,
    White = 7
}

public enum Small : byte { A, B } //~ CA1028
public enum Big : long { A, B = 1L << 40 } //~ CA1027 CA1028

public class BadThing : Exception //~ CA1032
{
}

public class WorseThing : Exception //~ CA1032
{
    public WorseThing(string message) : base(message) { }
}

public class FileThing : System.IO.IOException //~ CA1032
{
    public FileThing(int a) { }
}

public class Point : IEquatable<Point> //~ CA1067
{
    public int X;

    public bool Equals(Point? other) => other != null && other.X == X;
}

public class Hidden : IEquatable<Hidden> //~ CA1067
{
    bool IEquatable<Hidden>.Equals(Hidden? other) => other != null;
}

public class Box : ISerializable //~ CA2237
{
    public void GetObjectData(SerializationInfo info, StreamingContext context) { }
}

public class Settings
{
    private int size;
    private readonly string name;
    public bool Open { get; set; }

    public Settings() //~ ConvertConstructorToMemberInitializers
    {
        size = 4;
        name = "a";
        Open = true;
    }

    public string Text() => name + size++;
}

public class TwoWays
{
    private int size;
    public TwoWays() { size = 4; } //~ ConvertConstructorToMemberInitializers
    public TwoWays(int a) { size += a; }
    public int Size() => size;
}

public class Service(string path, int depth)
{
    private readonly string _path = path; //~ ReplaceWithPrimaryConstructorParameter
    private readonly int _depth = depth; //~ ReplaceWithPrimaryConstructorParameter

    public string Path() => this._path + _path.Length;
    public int Depth(int path) => _depth + _path.Length + path;
    public int Two() => _depth * 2;
}

public class Named(string path)
{
    private readonly string _path = path; //~ ReplaceWithPrimaryConstructorParameter
    public string Path() => _path + _path;
}

public interface ISource<T> { T Get(); } //~ TypeParameterCanBeVariant
public interface ISink<T> { void Put(T value); } //~ TypeParameterCanBeVariant

public partial class Parts
{
    partial void Run(int count);
    partial void Run(int total) { Console.WriteLine(total + total); } //~ PartialMethodParameterNameMismatch

    [ThreadStatic] private int once; //~ ThreadStaticAtInstanceField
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
        Take(s[1..3]); //~ CA1831
        TakeInts(a[1..]); //~ CA1832
        Write(a[..2]); //~ CA1833
    }

    public static ImmutableList<int> Same(ImmutableList<int> l) => l.ToImmutableList(); //~ CA2009

    public static int Lookup(Dictionary<string, int> d, string k) => d.TryGetValue(k, out var v) ? v : 5; //~ CanSimplifyDictionaryTryGetValueWithGetValueOrDefault
    public static string? LookupText(Dictionary<string, string> d, string k) => d.TryGetValue(k, out var v) ? v : null; //~ CanSimplifyDictionaryTryGetValueWithGetValueOrDefault
    public static int? LookupNone(Dictionary<string, int> d, string k) => d.TryGetValue(k, out var v) ? v : null; //~ CanSimplifyDictionaryTryGetValueWithGetValueOrDefault
    public static int LookupCall(Dictionary<string, int> d, string k) => d.TryGetValue(k, out var v) ? v : Math.Abs(3); //~ CanSimplifyDictionaryTryGetValueWithGetValueOrDefault
    public static string? Find(List<string> l) => !l.Any(x => x == "a") ? null : l.First(x => x == "a"); //~ InvertCondition.1

    public static int Kinds(int a)
    {
        int Unused() => 3; //~ UnusedLocalFunction.Compiler
        switch (a)
        {
            case 1: //~ DuplicatedSwitchSectionBodies
                Console.WriteLine();
                return 2;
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
            case string { Length: var x }: //~ DuplicatedSwitchSectionBodies
                return Math.Abs(x);
            case List<int> { Count: var x }:
                return Math.Abs(x);
            default:
                return 4;
        }
    }

    public static Money Arms(int a) => a switch
    {
        1 => new Money(1), //~ DuplicatedSwitchExpressionArms
        2 => new Money(1),
        > 5 and < 9 => new Money(3),
        _ => new Money(3)
    };

    public static void Loops(int a)
    {
        if (a < 5) //~ ConvertIfDoToWhile
        {
            do
            {
                a++;
            } while (a < 5);
        }

        for (; true;) //~ ForStatementConditionIsTrue
        {
            if (a++ > 30) break;
        }

        if (a < 50) do a++; while (a < 50); //~ ConvertIfDoToWhile
    }

    public static string Text() => @"one {0} //~ UseRawString
  two \n
";

    public static int LastOf(int[] a) => a[^0]; //~ ZeroIndexFromEnd

    public static void Handlers()
    {
        Action<int> f = delegate(int a) { Console.WriteLine(); }; //~ UnusedAnonymousMethodSignature
        f(1);
    }

    public static void Unread(object o, string s)
    {
        if (o is string text) Console.WriteLine(); //~ UnusedVariable
        if (int.TryParse(s, out var n)) Console.WriteLine(); //~ UnusedVariable
        if (int.TryParse(s, out int m)) Console.WriteLine(); //~ UnusedVariable
        var (p, q) = (1, 2); //~ UnusedVariable
        Console.WriteLine(p);
        try { Console.WriteLine(); }
        catch (Exception e) { Console.WriteLine(); } //~ CS0168 UnusedVariable.Compiler
    }

    private class Inner
    {
        private string value = "";
        public void Set(string given)
        {
            if (given == null)
            {
                throw new ArgumentNullException(nameof(given)); //~ IDE0016
            }

            value = given;
        }

        public string Get() => value;
    }

    public static object Make() => new Inner();
}

internal static class Native
{
    [DllImport("user32", SetLastError = true)]
    public static extern int GetSystemMetrics(int index); //~ SYSLIB1054

    [DllImport("user32")]
    public static extern bool SetIt(string s); //~ SYSLIB1054
}
