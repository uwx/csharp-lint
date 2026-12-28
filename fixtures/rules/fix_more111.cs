// rules: RedundantOverflowCheckingContext
using System;

namespace More111;

public static class Overflow
{
    public static void F()
    {
        checked //~ RedundantOverflowCheckingContext
        {
            Console.WriteLine(1);
        }
        Console.WriteLine(checked(Convert.ToInt32("123"))); //~ RedundantOverflowCheckingContext
    }
}
