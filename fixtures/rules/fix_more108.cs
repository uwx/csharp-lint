// rules: LongLiteralEndingLowerL
using System;

namespace More108;

public static class Longs
{
    public static void F()
    {
        long x = 10l; //~ LongLiteralEndingLowerL
        Console.WriteLine(x);
    }
}
