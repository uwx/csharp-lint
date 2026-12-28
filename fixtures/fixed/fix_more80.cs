// rules: ConstantExpected
using System;
using System.Diagnostics.CodeAnalysis;

namespace More80;

public static class Consts
{
    public static void M(int x) { Console.WriteLine(x); }

    public static void F(int x)
    {
        M(x);
    }
}
