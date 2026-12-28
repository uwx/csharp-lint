// rules: IDE1006 InconsistentNaming ConvertIfStatementToSwitchStatement ConditionIsAlwaysTrueOrFalse ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract PreferExplicitlyProvidedTupleComponentName ConditionalAccessQualifierIsNonNullableAccordingToAPIContract ConstantNullCoalescingCondition NullCoalescingConditionIsAlwaysNotNullAccordingToAPIContract BadChildStatementIndent MisleadingBodyLikeStatement UsingStatementResourceInitialization CA2208
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Names;

public class Holder
{
    private const int MaxSize = 3;
    private int _countOf;
    private int _item;
    private int Item;
    private static readonly List<int> All = new();
    private string mentioned = "a";
    [Obsolete] private int With_Attribute;
    private bool Ready { get; set; }

    public int Total(int Given)
    {
        int First_Value = Given, second = 2;
        var pair = (First_Value, second);
        var other = new { second };
        int Unnamed = 4;
        Console.WriteLine($"{Unnamed} {nameof(Unnamed)}");
        return First_Value + MaxSize + this._countOf + _item + Item + All.Count + pair.First_Value + other.second + Compute(1, 2);
    }

    private int Compute(int a1, int b) => a1 + b;
    private int Compute(int a1) => a1;
    private static int Twice(int The_Value) => The_Value * 2;
    public int Named() => Twice(The_Value: 3) + Compute(1) + MaxSize;

    /// <summary>Reads <see cref="documented"/>.</summary>
    public int Doc() => documented();
    private int documented() => 2;

    public string Reflect() => mentioned + "mentioned" + With_Attribute;

    public void Lambdas()
    {
        Func<int, int> f = x => x + 1;
        int LocalFunction(int y1) => f(y1);
        Console.WriteLine(LocalFunction(2));
        int fooBar = 1, foo_Bar = 2;
        Console.WriteLine(fooBar + foo_Bar);
        int Class = 3;
        Console.WriteLine(Class);
    }

    public void Same_Twice()
    {
        { int aB = 1; Console.WriteLine(aB); }
        { int a_B = 1; Console.WriteLine(a_B); }
    }

    private event EventHandler? Changed;
    public void Raise() => Changed?.Invoke(this, EventArgs.Empty);
    public void Hook() => Changed += (sender, e) => Console.WriteLine(sender + e.ToString());
}

public static class Flow
{
    public static string Kind(int x)
    {
        switch (x)
        {
            case 1:
                return "a";
            case 2:
            case 3:
                Console.WriteLine("b");
                break;
            case > 10:
                Console.WriteLine("c");
                break;
            default:
                // Everything else.
                Console.WriteLine("d");
                break;
        }

        return "";
    }

    public static void Texts(string s)
    {
        if (s == "a")
        {
            Console.WriteLine("b");
        }
        else if (s == null)
        {
            Console.WriteLine("c");
        }
        else if (s is "d" or "e")
        {
            int n = 1;
            Console.WriteLine(n);
        }
    }

    public static void Words(string s)
    {
        switch (s)
        {
            case "a":
                Console.WriteLine("b");
                break;
            case "d" or "e":
                Console.WriteLine(2);
                break;
        }
    }

    public static void Looped(int[] a)
    {
        foreach (var x in a)
        {
            if (x == 1)
            {
                Console.WriteLine();
            }
            else if (x == 2)
            {
                Console.WriteLine(1);
            }
            else
            {
                break;
            }
        }
    }

    public static int Certain(string? s, bool b)
    {
        if (s == null) return 0;
        Console.WriteLine(1);

        Console.WriteLine(2);

        Console.WriteLine(4);

        if (b) Console.WriteLine(5);
        if (b) Console.WriteLine(6);
        if (Read() && s == null) Console.WriteLine(7);
        var n = 2;
        var m = true;
        if (b) Console.WriteLine(8);
        return n;
    }

    public static bool Read() => Console.Read() > 0;

    public static int Tuples((int width, int height) t)
    {
        var u = (t.Item1, 2);
        return t.width + t.height + u.Item1;
    }

    public static string Contract(string s, string? o)
    {
        var length = s?.Length;
        s?.ToString();
        var t = s ?? "x";
        return (s?.Trim() ?? o) + t + length;
    }

    public static void Indented(bool b)
    {
        if (b)
            Console.WriteLine(1);

        if (b)
            Console.WriteLine(1);
        Console.WriteLine(2);
        for (var i = 0; i < 2; i++) ;
        Console.WriteLine(3);
    }

    public static void Resource(string path)
    {
        using var w = new StreamWriter(path);
        w.AutoFlush = true;
        w.NewLine = "\n";
        w.Write(1);
        using var m = new MemoryStream();
        m.Position = 0;
        m.WriteByte(1);
    }

    public static void Throwing(string name)
    {
        if (name == "") throw new ArgumentException("must not be empty", "name");
        if (name == "a") throw new ArgumentException("name");
    }
}
