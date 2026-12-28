// rules: SuggestVarOrType_BuiltInTypes SuggestVarOrType_Elsewhere SuggestVarOrType_SimpleTypes MergeIntoLogicalPattern InlineOutVariableDeclaration PropertyCanBeMadeInitOnly.Global NotAccessedPositionalProperty.Global UnusedVariable RedundantNameQualifier RedundantUsingDirective CA1012 RedundantCast MemberCanBePrivate.Global
using System;
using System.Collections.Generic;
using System.Linq;
using System.Linq.Expressions;
using System.Text; //~ RedundantUsingDirective

public record Person(string Name, int Age); //~ NotAccessedPositionalProperty.Global

public class Settings
{
    public int Size { get; set; } //~ PropertyCanBeMadeInitOnly.Global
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
        List<int> c = new List<int>(); //~ SuggestVarOrType_Elsewhere
        Console.WriteLine(a.Count + b.Length + c.Count);
    }

    static void ExpressionTrees(IQueryable<int> source)
    {
        Expression<Func<int, bool>> tree = x => x == 1 || x == 2;
        var query = source.Where(x => x == 1 || x == 2);
        var list = new List<int>().Where(x => x == 1 || x == 2); //~ MergeIntoLogicalPattern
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
        int n = 0; //~ InlineOutVariableDeclaration SuggestVarOrType_BuiltInTypes
        if (!int.TryParse(text, out n)) return -1;
        return n;
    }

    static string Uses(Person p, object o)
    {
        var s = new Settings { Size = 1 };
        s.Count = 2;
        if (o is string idle) return p.Name; //~ UnusedVariable
        return p.Name + s.Size + s.Count;
    }

    // The import above is only unused because of this qualifier.
    static int QualifierAndImport() => new System.Text.StringBuilder().Length; //~ RedundantNameQualifier

    static void TypeComesFromTheDeclaration<T>(bool c) where T : struct
    {
        T a = default!;
        KeyValuePair<int, int> b = c ? new(1, 2) : new(3, 4);
        KeyValuePair<int, int> d = c ? default : new(3, 4);
        int e = c ? 1 : 2; //~ SuggestVarOrType_BuiltInTypes
        double g = c ? 1 : 2.5; //~ SuggestVarOrType_BuiltInTypes
        long h = c ? 1 : 2;
        Console.WriteLine(g + h);
        ulong f = (ulong)long.MaxValue; //~ RedundantCast SuggestVarOrType_BuiltInTypes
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
