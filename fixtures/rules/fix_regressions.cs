// rules: RedundantUsingDirective RedundantCapacityArgument RedundantEmptyObjectCreationArgumentList ArrangeObjectCreationWhenTypeEvident IDE0301 SimplifyConditionalTernaryExpression IDE0017 IDE0046 ForCanBeConvertedToForeach ConvertToLocalFunction IDE0066 IDE0270 IDE0059 UsePatternMatching CanSimplifyDictionaryLookupWithTryGetValue UnusedMember.Local InvertIf
using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Diagnostics.CodeAnalysis;
using System.Text; //~ RedundantUsingDirective

namespace FixRegressions;

public sealed class Bounded(int capacity)
{
    public int Capacity { get; } = capacity;
    public int Mode { get; set; }
    public int Size { get; set; }
}

public static class Fixes
{
    private static readonly Dictionary<Type, int> Sizes = new Dictionary<Type, int>() //~ ArrangeObjectCreationWhenTypeEvident RedundantEmptyObjectCreationArgumentList
    {
        { typeof(int), 4 },
    };

    // The attribute of a type parameter needs its import.
    public static T? Make<[DynamicallyAccessedMembers(DynamicallyAccessedMemberTypes.All)] T>() => Sizes.Count > 0 ? default : throw new InvalidOperationException();

    public static Bounded Members() => new Bounded(1) { Mode = 1, Size = 2 }; //~ ArrangeObjectCreationWhenTypeEvident

    public static ImmutableDictionary<string, int> Dictionary() => ImmutableDictionary<string, int>.Empty; //~ IDE0301

    public static ImmutableList<int> Builder() => ImmutableList<int>.Empty; //~ IDE0301

    public static bool Throws(bool a, bool b) => a ? true : throw new ArgumentException(b.ToString()); //~ SimplifyConditionalTernaryExpression

    public static bool Logic(bool a, bool b) => a ? b : false; //~ SimplifyConditionalTernaryExpression

    public static Bounded Fill()
    {
        var bounded = new Bounded(1); //~ IDE0017
        bounded.Mode = 1; //~ IDE0017
        bounded.Size = 2; //~ IDE0017
        return bounded;
    }

    public static string Pick(int value)
    {
        if (value > 1) //~ IDE0046
            return "many";
        return "few";
    }

    public static int Nested(int[] rows, int[] cells)
    {
        var sum = 0;
        for (var i = 0; i < rows.Length; i++) //~ ForCanBeConvertedToForeach
        {
            for (var j = 0; j < cells.Length; j++) //~ ForCanBeConvertedToForeach
            {
                sum += rows[i] * cells[j];
            }
        }

        return sum;
    }

    public static int Local(int start)
    {
        Func<int, int> twice = x => x * 2; //~ ConvertToLocalFunction
        return twice(start);
    }

    public static int Choose(DayOfWeek day)
    {
        switch (day) //~ IDE0066
        {
            case DayOfWeek.Monday:
            case DayOfWeek.Tuesday:
                return 1;
            case DayOfWeek.Friday when Sizes.Count > 0:
                return 2;
            default:
                throw new ArgumentOutOfRangeException(nameof(day));
        }
    }

    public static string Needed(object value)
    {
        var text = value as string;
        if (text == null) //~ IDE0270 IDE0046
        {
            throw new ArgumentException("no text");
        }

        return text;
    }

    public static int Pattern(object value)
    {
        var text = value as string; //~ UsePatternMatching
        if (text != null && text.Length > 2) //~ IDE0046
        {
            return text.Length;
        }

        return 0;
    }

    public static int Lookup(Dictionary<string, int> map, string key)
    {
        if (map.ContainsKey(key)) //~ CanSimplifyDictionaryLookupWithTryGetValue IDE0046
        {
            return map[key] + map[key];
        }

        return -1;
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
        if (wide) //~ InvertIf
        {
            Console.WriteLine("wide");
            return true;
        }
#endif
        return false;
    }

    public static int Unread(int start)
    {
        int value = 1; //~ IDE0059
        value = start + 1;
        return value;
    }
}
