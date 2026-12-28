// rules: IDE1006 InconsistentNaming ConvertIfStatementToSwitchStatement ConditionIsAlwaysTrueOrFalse ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract PreferExplicitlyProvidedTupleComponentName ConditionalAccessQualifierIsNonNullableAccordingToAPIContract ConstantNullCoalescingCondition NullCoalescingConditionIsAlwaysNotNullAccordingToAPIContract BadChildStatementIndent MisleadingBodyLikeStatement UsingStatementResourceInitialization CA2208
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Names;

public class Holder
{
    private const int max_size = 3; //~ InconsistentNaming
    private int Count_Of; //~ InconsistentNaming
    private int item; //~ InconsistentNaming
    private int Item; //~ InconsistentNaming
    private static readonly List<int> all = new(); //~ InconsistentNaming
    private string mentioned = "a"; //~ InconsistentNaming
    [Obsolete] private int With_Attribute; //~ InconsistentNaming
    private bool Ready { get; set; }

    public int Total(int Given) //~ InconsistentNaming
    {
        int First_Value = Given, second = 2; //~ InconsistentNaming
        var Pair = (First_Value, second); //~ InconsistentNaming
        var other = new { second };
        int Unnamed = 4; //~ InconsistentNaming
        Console.WriteLine($"{Unnamed} {nameof(Unnamed)}");
        return First_Value + max_size + this.Count_Of + item + Item + all.Count + Pair.First_Value + other.second + compute(1, 2);
    }

    private int compute(int A_1, int b) => A_1 + b; //~ IDE1006 InconsistentNaming
    private int compute(int A_1) => A_1; //~ IDE1006 InconsistentNaming
    private static int Twice(int The_Value) => The_Value * 2; //~ InconsistentNaming
    public int Named() => Twice(The_Value: 3) + compute(1) + max_size;

    /// <summary>Reads <see cref="documented"/>.</summary>
    public int Doc() => documented();
    private int documented() => 2; //~ IDE1006 InconsistentNaming

    public string Reflect() => mentioned + "mentioned" + With_Attribute;

    public void Lambdas()
    {
        Func<int, int> F = X => X + 1; //~ InconsistentNaming
        int local_function(int Y_1) => F(Y_1); //~ InconsistentNaming
        Console.WriteLine(local_function(2));
        int fooBar = 1, foo_Bar = 2; //~ InconsistentNaming
        Console.WriteLine(fooBar + foo_Bar);
        int Class = 3; //~ InconsistentNaming
        Console.WriteLine(Class);
    }

    public void Same_Twice()
    {
        { int A_B = 1; Console.WriteLine(A_B); } //~ InconsistentNaming
        { int a_B = 1; Console.WriteLine(a_B); } //~ InconsistentNaming
    }

    private event EventHandler? changed; //~ IDE1006 InconsistentNaming
    public void Raise() => changed?.Invoke(this, EventArgs.Empty);
    public void Hook() => changed += (Sender, E) => Console.WriteLine(Sender + E.ToString()); //~ InconsistentNaming
}

public static class Flow
{
    public static string Kind(int x)
    {
        if (x == 1) //~ ConvertIfStatementToSwitchStatement
        {
            return "a";
        }
        else if (x == 2 || x == 3)
        {
            Console.WriteLine("b");
        }
        else if (x > 10)
            Console.WriteLine("c");
        else
        {
            // Everything else.
            Console.WriteLine("d");
        }

        return "";
    }

    public static void Texts(string s)
    {
        if (s == "a") //~ ConvertIfStatementToSwitchStatement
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
        if (s == "a") //~ ConvertIfStatementToSwitchStatement
        {
            Console.WriteLine("b");
        }
        else if (s is "d" or "e")
        {
            Console.WriteLine(2);
        }
    }

    public static void Looped(int[] a)
    {
        foreach (var x in a)
        {
            if (x == 1) //~ ConvertIfStatementToSwitchStatement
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
        if (s != null) //~ ConditionIsAlwaysTrueOrFalse
        {
            Console.WriteLine(1);

            Console.WriteLine(2);
        }

        if (s == null) //~ ConditionIsAlwaysTrueOrFalse
        {
            Console.WriteLine(3);
        }
        else
        {
            Console.WriteLine(4);
        }

        if (b && s != null) Console.WriteLine(5); //~ ConditionIsAlwaysTrueOrFalse
        if (s == null || b) Console.WriteLine(6); //~ ConditionIsAlwaysTrueOrFalse
        if (Read() && s == null) Console.WriteLine(7); //~ ConditionIsAlwaysTrueOrFalse
        var n = s == null ? 1 : 2; //~ ConditionIsAlwaysTrueOrFalse
        var m = s != null; //~ ConditionIsAlwaysTrueOrFalse
        if (b) Console.WriteLine(8);
        else if (s == null) Console.WriteLine(9); //~ ConditionIsAlwaysTrueOrFalse
        return m ? n : 0; //~ ConditionIsAlwaysTrueOrFalse
    }

    public static bool Read() => Console.Read() > 0;

    public static int Tuples((int width, int height) t)
    {
        var u = (t.Item1, 2); //~ PreferExplicitlyProvidedTupleComponentName
        return t.Item1 + t.Item2 + u.Item1; //~ PreferExplicitlyProvidedTupleComponentName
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
        Console.WriteLine(1); //~ BadChildStatementIndent

        if (b)
            Console.WriteLine(1);
            Console.WriteLine(2); //~ BadChildStatementIndent
        for (var i = 0; i < 2; i++) ;
            Console.WriteLine(3); //~ MisleadingBodyLikeStatement
    }

    public static void Resource(string path)
    {
        using var w = new StreamWriter(path) { AutoFlush = true, NewLine = "\n" }; //~ UsingStatementResourceInitialization
        w.Write(1);
        using var m = new MemoryStream { Position = 0 }; //~ UsingStatementResourceInitialization
        m.WriteByte(1);
    }

    public static void Throwing(string name)
    {
        if (name == "") throw new ArgumentException("name", "must not be empty"); //~ CA2208 ConvertIfStatementToSwitchStatement
        if (name == "a") throw new ArgumentException("name"); //~ CA2208
    }
}
