// rules: IDE0019 IDE0020 IDE0170 MergeNestedPropertyPatterns UseUtf8StringLiteral ReplaceSequenceEqualWithConstantPattern VariableLengthStringHexEscapeSequence TryStatementsCanBeMerged RedundantDictionaryContainsKeyBeforeAdding RedundantExplicitPositionalPropertyDeclaration UseDiscardAssignment JoinNullCheckWithUsage UseFormatSpecifierInFormatString MergeAndPattern StringLiteralAsInterpolationArgument NestedStringInterpolation SimplifyStringInterpolation DuplicatedChainedIfBodies DuplicatedSequentialIfBodies IDE0306 IDE0220 ConvertToPrimaryConstructor IDE0290 ReplaceWithFieldKeyword CA1513 CA1853 CA1868 CA2249 CA1839 CA1840 CA1846 CA1865 CA1866 CA1867 CA1826 CA2251 SYSLIB1045
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace FixShapes;

public class Animal { public int Age { get; set; } public Animal? Friend { get; set; } }
public class Dog : Animal { }
public class Base2 { public Base2(int a) { A = a; } public int A { get; } } //~ ConvertToPrimaryConstructor

public class Service : Base2
{
    private readonly string _name;
    private int _count = 3, _other;

    public Service(string name, int other) : base(other) //~ ConvertToPrimaryConstructor
    {
        _name = name ?? throw new ArgumentNullException(nameof(name));
        _other = other;
        Title = name + "!";
    }

    public string Title { get; }

    public string Show() => _name + _count + _other;
}

public class Hidden
{
    private readonly int size;

    public Hidden(int size) //~ ConvertToPrimaryConstructor IDE0290
    {
        this.size = size;
    }

    public int Get() => size;
}

public class Lazy2 : IDisposable
{
    private int _level = 4; //~ ReplaceWithFieldKeyword
    private bool _disposed;

    public int Level
    {
        get => _level;
        set => _level = value < 0 ? 0 : value;
    }

    public void Work()
    {
        if (_disposed) //~ CA1513
            throw new ObjectDisposedException(nameof(Lazy2));
    }

    public void Dispose() => _disposed = true;
}

public static class Shapes
{
    public static int As(object o)
    {
        var dog = o as Dog; //~ IDE0019
        if (dog != null && dog.Age > 1)
        {
            return dog.Age;
        }

        return 0;
    }

    public static int Is(object o)
    {
        if (o is Dog)
        {
            var dog = (Dog)o; //~ IDE0020
            return dog.Age;
        }

        return 0;
    }

    public static bool Nested(Animal a) => a is { Friend: { Age: 1 } }; //~ IDE0170 MergeNestedPropertyPatterns
    public static bool Two(Animal a) => a is { Friend: { Age: 1, Friend: null } }; //~ MergeNestedPropertyPatterns
    public static byte[] Utf() => Encoding.UTF8.GetBytes("abc"); //~ UseUtf8StringLiteral
    public static bool Span(ReadOnlySpan<char> s) => s.SequenceEqual("abc"); //~ ReplaceSequenceEqualWithConstantPattern
    public static string Hex() => "\x41g"; //~ VariableLengthStringHexEscapeSequence

    public static void Try()
    {
        try //~ TryStatementsCanBeMerged
        {
            try
            {
                Console.WriteLine();
            }
            catch (InvalidOperationException)
            {
                Console.Write(1);
            }
        }
        finally
        {
            Console.Write(2);
        }
    }

    public static void Maps(Dictionary<string, int> m, HashSet<string> s, string k)
    {
        if (m.ContainsKey(k)) m.Remove(k); //~ CA1853
        if (!s.Contains(k)) s.Add(k); //~ CA1868
        if (m.ContainsKey(k)) m[k] = 1; else m.Add(k, 1); //~ RedundantDictionaryContainsKeyBeforeAdding
    }

    private static string? _kept;

    public static void Join(string value)
    {
        if (value == null) throw new ArgumentNullException(nameof(value)); //~ JoinNullCheckWithUsage
        _kept = value;
        var unused = value.Trim(); //~ UseDiscardAssignment
        Console.WriteLine(string.Format("{0}-{1}", value, value.Length.ToString("x"))); //~ UseFormatSpecifierInFormatString
    }

    public static string Text(string a, int n) => $"{a}{"b{"}{$"c{n}"}{a.PadLeft(5)}{a.PadRight(6)}"; //~ NestedStringInterpolation SimplifyStringInterpolation StringLiteralAsInterpolationArgument

    public static bool Patterns(object? o) => o is not null and string || o is Dog and { Age: 2 }; //~ MergeAndPattern

    public static void Same(int a, int b)
    {
        if (a == 1) //~ DuplicatedChainedIfBodies
        {
            Console.WriteLine(a);
            Console.WriteLine(b);
        }
        else if (b == 2)
        {
            Console.WriteLine(a);
            Console.WriteLine(b);
        }
        else
        {
            Console.WriteLine();
        }
    }

    public static void Same2(int a, int b)
    {
        if (a == 1) //~ DuplicatedSequentialIfBodies
        {
            Console.WriteLine();
            return;
        }

        if (b == 2)
        {
            Console.WriteLine();
            return;
        }

        Console.WriteLine(2);
    }

    public static List<int> Copy(IEnumerable<int> xs) => new List<int>(xs); //~ IDE0306

    public static void Loop(IEnumerable<Animal> xs)
    {
        foreach (Dog d in xs) //~ IDE0220
        {
            Console.WriteLine(d.Age);
        }
    }

    public static bool Chars(string s) => s.StartsWith("a", StringComparison.Ordinal) || s.EndsWith("'") || s.IndexOf('x') >= 0 || s.IndexOf("ab", StringComparison.Ordinal) == -1; //~ CA1865 CA1866 CA2249
    public static void Sub(StringBuilder b, string s) => b.Append(s.Substring(1)); //~ CA1846
    public static int First(IReadOnlyList<int> xs) => xs.First() + xs.Last(); //~ CA1826
    public static bool Cmp(string a, string b) => string.Compare(a, b) == 0 || string.CompareOrdinal(a, b) != 0; //~ CA2251
    public static int Thread2() => System.Threading.Thread.CurrentThread.ManagedThreadId; //~ CA1840
    public static string? Path2() => Process.GetCurrentProcess().MainModule!.FileName; //~ CA1839

    private static readonly Regex Word = new Regex(@"\w+", RegexOptions.IgnoreCase); //~ SYSLIB1045
    public static bool Match(string s) => Regex.IsMatch(s, "a+b") && Word.IsMatch(s); //~ SYSLIB1045
}

public record Pos(int A)
{
    public int A { get; init; } = A; //~ RedundantExplicitPositionalPropertyDeclaration
}
