// rules: CoVariantArrayConversion
using System;

namespace More64;

public static class Arrays
{
    public static void F()
    {
        object[] oa = new string[1]; //~ CoVariantArrayConversion
        oa[0] = 1;
        Console.WriteLine(oa[0]);
    }
}
