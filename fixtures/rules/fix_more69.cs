// rules: HeuristicUnreachableCode
using System;

namespace More69;

public static class Dead
{
    public static void F()
    {
        if (false) { Console.WriteLine(1); } else { Console.WriteLine(2); } //~ HeuristicUnreachableCode
        if (false) { Console.WriteLine(3); } //~ HeuristicUnreachableCode
        while (false) { Console.WriteLine(4); } //~ HeuristicUnreachableCode
    }
}
