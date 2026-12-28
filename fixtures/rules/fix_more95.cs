// rules: CompareOfFloatsByEqualityOperator
using System;

namespace More95;

public static class Floats
{
    public static void F(double x, double y)
    {
        if (x == 1.5) Console.WriteLine(1); //~ CompareOfFloatsByEqualityOperator
        if (x != y) Console.WriteLine(2); //~ CompareOfFloatsByEqualityOperator
    }
}
