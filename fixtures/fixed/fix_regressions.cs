// rules: RedundantUsingDirective RedundantCapacityArgument RedundantEmptyObjectCreationArgumentList ArrangeObjectCreationWhenTypeEvident IDE0301 SimplifyConditionalTernaryExpression IDE0017 IDE0046 ForCanBeConvertedToForeach ConvertToLocalFunction IDE0066 IDE0270 IDE0059 UsePatternMatching CanSimplifyDictionaryLookupWithTryGetValue UnusedMember.Local InvertIf
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;

namespace FixRegressions;

public sealed class Bounded(int capacity)
{
    public int Capacity { get; } = capacity;
    public int Mode { get; set; }
    public int Size { get; set; }
}

public static class Fixes
{
    private static readonly Dictionary<Type, int> Sizes = new()
    {
        { typeof(int), 4 },
    };

    // The attribute of a type parameter needs its import.
    public static T? Make<[DynamicallyAccessedMembers(DynamicallyAccessedMemberTypes.All)] T>() => Sizes.Count > 0 ? default : throw new InvalidOperationException();

    public static Bounded Members() => new(1) { Mode = 1, Size = 2 };

    public static ImmutableDictionary<string, int> Dictionary() => [];

    public static ImmutableList<int> Builder() => [];

    public static bool Throws(bool a, bool b) => a ? true : throw new ArgumentException(b.ToString());

    public static bool Logic(bool a, bool b) => a && b;

    public static Bounded Fill()
    {
        var bounded = new Bounded(1)
        {
            Mode = 1,
            Size = 2,
        };
        return bounded;
    }

    public static string Pick(int value)
    {
        return value > 1 ? "many" : "few";
    }

    public static int Nested(int[] rows, int[] cells)
    {
        var sum = 0;
        foreach (var item in rows)
        {
            foreach (var inner1 in cells)
            {
                sum += item * inner1;
            }
        }

        return sum;
    }

    public static int Local(int start)
    {
        int twice(int x) => x * 2;
        return twice(start);
    }

    public static int Choose(DayOfWeek day)
    {
        return day switch
        {
            DayOfWeek.Monday or DayOfWeek.Tuesday => 1,
            DayOfWeek.Friday when Sizes.Count > 0 => 2,
            _ => throw new ArgumentOutOfRangeException(nameof(day)),
        };
    }

    public static string Needed(object value)
    {
        var text = value as string;
        return text == null ? throw new ArgumentException("no text") : text;
    }

    public static int Pattern(object value)
    {
        return value is string text && text.Length > 2 ? text.Length : 0;
    }

    public static int Lookup(Dictionary<string, int> map, string key)
    {
        return map.ContainsKey(key) ? map[key] + map[key] : -1;
    }

    private static readonly int Registered = Build();

    private static int Build()
    {
        return 1;
    }

    static Fixes()
    {
        _ = Registered;
    }

    public static bool Flip(bool wide)
    {
#if DEBUG
        if (wide)
        {
            Console.WriteLine("wide");
            return true;
        }
#endif
        return false;
    }

    public static int Unread(int start)
    {
        int value;
        value = start + 1;
        return value;
    }
}
