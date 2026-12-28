// rules: RedundantOverflowCheckingContext
using System;

namespace More111;

public static class Overflow
{
    public static void F()
    {
        checked
        {
            { Console.WriteLine(1); }
            Console.WriteLine(1 + 1);
        }
    }
}
