// rules: CompareOfFloatsByEqualityOperator
using System;

namespace More95;

public static class Floats
{
    public static void F(double x, double y)
    {
        if (System.Math.Abs(x - 1.5) < 1e-9) Console.WriteLine(1);
        if (System.Math.Abs(x - y) >= 1e-9) Console.WriteLine(2);
    }
}
