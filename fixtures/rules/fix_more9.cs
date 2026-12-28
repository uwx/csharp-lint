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

    public static string Ret(string? s) => s; //~ CS8603
    public static string RetDefault() => default; //~ CS8603
    public static void Args(string? s)
    {
        Take(s); //~ CS8604
        Take(null); //~ CS8625
        Take(Get());
        string x = default; //~ CS8600
        string y = s;
        Console.WriteLine(x + y);
    }

    public static int Deref(string? s) => s.Length; //~ CS8602
    public static void Foreach(IEnumerable<string?> items)
    {
        foreach (string item in items) //~ CS8600
        {
            Console.WriteLine(item);
        }
    }
}
