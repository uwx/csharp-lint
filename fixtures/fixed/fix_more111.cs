// rules: RedundantOverflowCheckingContext
using System;

namespace More111;

public static class Overflow
{
    public static void F()
    {
        {
            Console.WriteLine(1);
        }
        Console.WriteLine(Convert.ToInt32("123"));
    }
}
