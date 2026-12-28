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
public class Base2(int a) {  public int A { get; } = a; }

public class Service(string name, int other) : Base2(other)
{
    private readonly string _name = name ?? throw new ArgumentNullException(nameof(name));
    private int _count = 3, _other = other;

    public string Title { get; } = name + "!";

    public string Show() => _name + _count + _other;
}

public class Hidden
{
    private readonly int size;

    public Hidden(int size)
    {
        this.size = size;
    }

    public int Get() => size;
}

public class Lazy2 : IDisposable
{
    private bool _disposed;

    public int Level
    {
        get => field;
        set => field = value < 0 ? 0 : value;
    } = 4;

    public void Work()
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
    }

    public void Dispose() => _disposed = true;
}

public static partial class Shapes
{
    public static int As(object o)
    {
        if (o is Dog dog && dog.Age > 1)
        {
            return dog.Age;
        }

        return 0;
    }

    public static int Is(object o)
    {
        if (o is Dog dog)
        {
            return dog.Age;
        }

        return 0;
    }

    public static bool Nested(Animal a) => a is { Friend.Age: 1 };
    public static bool Two(Animal a) => a is { Friend: { Age: 1, Friend: null } };
    public static byte[] Utf() => "abc"u8.ToArray();
    public static bool Span(ReadOnlySpan<char> s) => s is "abc";
    public static string Hex() => "\u0041g";

    public static void Try()
    {
        try
            {
                Console.WriteLine();
            }
            catch (InvalidOperationException)
            {
                Console.Write(1);
            }
        finally
        {
            Console.Write(2);
        }
    }

    public static void Maps(Dictionary<string, int> m, HashSet<string> s, string k)
    {
        m.Remove(k);
        s.Add(k);
        m[k] = 1;
    }

    private static string? _kept;

    public static void Join(string value)
    {
        _kept = value ?? throw new ArgumentNullException(nameof(value));
        _ = value.Trim();
        Console.WriteLine(string.Format("{0}-{1:x}", value, value.Length));
    }

    public static string Text(string a, int n) => $"{a}b{{c{n}{a,5}{a,-6}";

    public static bool Patterns(object? o) => o is string || o is Dog and { Age: 2 };

    public static void Same(int a, int b)
    {
        if (a == 1 || b == 2)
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
        if (a == 1 || b == 2)
        {
            Console.WriteLine();
            return;
        }

        Console.WriteLine(2);
    }

    public static List<int> Copy(IEnumerable<int> xs) => [.. xs];

    public static void Loop(IEnumerable<Animal> xs)
    {
        foreach (Dog d in xs.Cast<Dog>())
        {
            Console.WriteLine(d.Age);
        }
    }

    public static bool Chars(string s) => s.StartsWith('a') || s.EndsWith('\'') || s.Contains('x') || !s.Contains("ab", StringComparison.Ordinal);
    public static void Sub(StringBuilder b, string s) => b.Append(s.AsSpan(1));
    public static int First(IReadOnlyList<int> xs) => xs[0] + xs[xs.Count - 1];
    public static bool Cmp(string a, string b) => string.Equals(a, b, StringComparison.CurrentCulture) || !string.Equals(a, b, StringComparison.Ordinal);
    public static int Thread2() => System.Environment.CurrentManagedThreadId;
    public static string? Path2() => System.Environment.ProcessPath;

    private static readonly Regex Word = GeneratedPattern();
    public static bool Match(string s) => GeneratedPattern1().IsMatch(s) && Word.IsMatch(s);

    [GeneratedRegex(@"\w+", RegexOptions.IgnoreCase)]
    private static partial Regex GeneratedPattern();

    [GeneratedRegex("a+b")]
    private static partial Regex GeneratedPattern1();
}

public record Pos(int A)
{
}
