// rules: CS8600 CS8601 CS8602 CS8603 CS8604 CS8625
#nullable enable
using System;
using System.Collections.Generic;

namespace More9;

public static class Nulls
{
    private static void Take(string value) { }
    private static string Get() => "";
    private static string? Maybe() => null;

    public static string Ret(string? s) => s!;
    public static string RetDefault() => (default)!;
    public static void Args(string? s)
    {
        Take(s!);
        Take(null!);
        Take(Get());
        string x = (default)!;
        string y = s;
        Console.WriteLine(x + y);
    }

    public static int Deref(string? s) => s!.Length;
    public static void Foreach(IEnumerable<string?> items)
    {
        foreach (string item in items)
        {
            Console.WriteLine(item);
        }
    }
}
