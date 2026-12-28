// rules: HeuristicUnreachableCode
using System;

namespace More69;

public static class Dead
{
    public static void F()
    {
        { Console.WriteLine(2); }
    }
}
