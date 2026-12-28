// rules: CA2217 IDE0077
using System;
using System.Diagnostics.CodeAnalysis;

[assembly: SuppressMessage("a", "b", Scope = "type", Target = "More20.GoodFlags")] //~ IDE0077

namespace More20;

[Flags]
public enum BadFlags //~ CA2217
{
    None = 0,
    A = 1,
    C = 4,
    Bad = 3
}

[Flags]
public enum GoodFlags
{
    None = 0,
    A = 1,
    B = 2
}

public static class Suppressions
{
    public static void Run()
    {
    }
}
