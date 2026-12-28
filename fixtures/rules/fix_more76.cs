// rules: ExpressionIsAlwaysNull
using System;

namespace More76;

public static class Nulls
{
    public static void F(string s)
    {
        if (s == null)
        {
            Console.WriteLine(s); //~ ExpressionIsAlwaysNull
        }
    }
}
