// rules: InlineTemporaryVariable ForCanBeConvertedToForeach
using System;
using System.IO;

namespace Copies;

public struct Range
{
    public int From;
    public int Until { get; set; }
    public readonly bool Empty => From >= Until;
    public void Clip(int by) => From += by;
}

public struct Pair
{
    public Range Left;
}

public static class Uses
{
    public static bool Clipped(Range a)
    {
        var copy = a;
        copy.Clip(3);
        return a.Empty || copy.Empty;
    }

    public static bool Original(Range a)
    {
        var copy = a;
        a.Clip(3);
        return copy.Empty;
    }

    public static bool Nested(Pair a)
    {
        var copy = a;
        copy.Left.Clip(3);
        return copy.Left.Empty;
    }

    public static int NestedWrite(Pair a)
    {
        var copy = a;
        copy.Left.From = 3;
        return copy.Left.From + a.Left.From;
    }

    public static bool Reads(Range a)
    {
        var copy = a; //~ InlineTemporaryVariable
        return copy.Empty && copy.From + copy.Until > 1;
    }

    public static int Aliased(ref int a, Action change)
    {
        var copy = a;
        change();
        return copy;
    }

    public static long Disposes(Stream stream)
    {
        using var own = stream;
        return own.Length;
    }

    public static void Advance(Range[] all)
    {
        for (var i = 0; i < all.Length; i++)
        {
            all[i].Clip(1);
        }
    }

    public static void Print(Range[] all)
    {
        for (var i = 0; i < all.Length; i++) //~ ForCanBeConvertedToForeach
        {
            Console.WriteLine(all[i].Empty);
        }
    }
}
