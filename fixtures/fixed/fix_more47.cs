// rules: UseSwitchCasePatternVariable UseWithExpressionToCopyTuple
using System;

namespace More47;

public static class Cases
{
    public static void Run(object obj)
    {
        switch (obj)
        {
            case int x when (x) > 0:
                Console.WriteLine(x);
                break;
        }

        var source = (A: 1, B: true, C: "abc");
        var updated = source with { B = false };
        Console.WriteLine(updated);
    }
}
