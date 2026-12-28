// rules: UseSwitchCasePatternVariable UseWithExpressionToCopyTuple
using System;

namespace More47;

public static class Cases
{
    public static void Run(object obj)
    {
        switch (obj)
        {
            case int x when ((int)obj) > 0: //~ UseSwitchCasePatternVariable
                Console.WriteLine((int)obj);
                break;
        }

        var source = (A: 1, B: true, C: "abc");
        var updated = (A: source.A, B: false, C: source.C); //~ UseWithExpressionToCopyTuple
        Console.WriteLine(updated);
    }
}
