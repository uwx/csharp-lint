// rules: RedundantOverflowCheckingContext
using System;

namespace More111;

public static class Overflow
{
    public static void F()
    {
        checked
        {
            checked { Console.WriteLine(1); } //~ RedundantOverflowCheckingContext
            Console.WriteLine(checked(checked(1 + 1))); //~ RedundantOverflowCheckingContext
        }
    }
}
