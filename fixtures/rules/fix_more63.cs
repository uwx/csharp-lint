// rules: AssignmentInConditionalExpression
using System;

namespace More63;

public static class Conditions
{
    public static void F(bool b)
    {
        if (b = true) { Console.WriteLine(1); } //~ AssignmentInConditionalExpression
    }
}
