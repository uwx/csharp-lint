// rules: UseWithExpressionToCopyAnonymousObject
using System;

namespace More48;

public static class Anons
{
    public static void Run()
    {
        var a = new { X = 1, Y = 2 };
        var b = a with { X = a.X + 1 };
        Console.WriteLine(b);
    }
}
