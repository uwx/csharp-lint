// rules: ReplaceObjectPatternWithVarPattern
using System;

namespace More113;

public static class Patterns
{
    public static void F(bool flag, string? maybe)
    {
        if (flag is { } name) Console.WriteLine(name); //~ ReplaceObjectPatternWithVarPattern
        if (maybe is { } text) Console.WriteLine(text);
    }
}
