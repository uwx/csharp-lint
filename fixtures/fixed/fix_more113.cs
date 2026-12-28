// rules: ReplaceObjectPatternWithVarPattern
using System;

namespace More113;

public static class Patterns
{
    public static void F(bool flag, string? maybe)
    {
        if (flag is var name) Console.WriteLine(name);
        if (maybe is { } text) Console.WriteLine(text);
    }
}
