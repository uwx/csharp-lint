// rules: FormatStringProblem
using System;

namespace More85;

public static class Formats
{
    public static void F()
    {
        Console.WriteLine("{0} {1}", 1); //~ FormatStringProblem
        Console.WriteLine("{0}", 1, 2); //~ FormatStringProblem
    }
}
