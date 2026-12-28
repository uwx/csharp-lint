// rules: SuggestVarOrType_BuiltInTypes SuggestVarOrType_Elsewhere SuggestVarOrType_SimpleTypes MergeIntoLogicalPattern InlineOutVariableDeclaration PropertyCanBeMadeInitOnly.Global NotAccessedPositionalProperty.Global UnusedVariable RedundantNameQualifier RedundantUsingDirective CA1012 RedundantCast MemberCanBePrivate.Global
using System;
using System.Collections.Generic;
using System.Linq;
using System.Linq.Expressions;

public record Person(string Name, int Age);

public class Settings
{
    public int Size { get; set; }
    public int Count { get; set; }
}

public abstract class PrimaryConstructor(int size)
{
    public int Size { get; } = size;
}

class Regressions
{
    static void CollectionsNeedTheirType()
    {
        List<string> a = [];
        string[] b = ["x"];
        var c = new List<int>();
        Console.WriteLine(a.Count + b.Length + c.Count);
    }

    static void ExpressionTrees(IQueryable<int> source)
    {
        Expression<Func<int, bool>> tree = x => x == 1 || x == 2;
        var query = source.Where(x => x == 1 || x == 2);
        var list = new List<int>().Where(x => x is 1 or 2);
        Console.WriteLine($"{tree}{query}{list}");
    }

    static bool DefaultSurvives(string text)
    {
        var enabled = true;
        if (text != null && !bool.TryParse(text, out enabled)) return false;
        return enabled;
    }

    static int DefaultIsLost(string text)
    {
        if (!int.TryParse(text, out var n)) return -1;
        return n;
    }

    static string Uses(Person p, object o)
    {
        var s = new Settings { Size = 1 };
        s.Count = 2;
        if (o is string _) return p.Name;
        return p.Name + s.Size + s.Count;
    }

    // The import above is only unused because of this qualifier.
    static int QualifierAndImport() => new System.Text.StringBuilder().Length;

    static void TypeComesFromTheDeclaration<T>(bool c) where T : struct
    {
        T a = default!;
        KeyValuePair<int, int> b = c ? new(1, 2) : new(3, 4);
        KeyValuePair<int, int> d = c ? default : new(3, 4);
        var e = c ? 1 : 2;
        var g = c ? 1 : 2.5;
        long h = c ? 1 : 2;
        Console.WriteLine(g + h);
        var f = (ulong)long.MaxValue;
        Console.WriteLine($"{a}{b}{d}{e}{f}{Convert.ToInt32(1, 2, 3)}{int.Zero()}");
    }
}

public static class StaticExtensions
{
    extension(Convert)
    {
        // Called through `Convert`, whose own `ToInt32` overloads are found first.
        public static int ToInt32(int a, int b, int c) => Math.Max(a, Math.Max(b, c));
    }

    extension(int)
    {
        public static int Zero() => 0;
    }
}
