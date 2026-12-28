// rules: CA2217 IDE0077
using System;
using System.Diagnostics.CodeAnalysis;

[assembly: SuppressMessage("a", "b", Scope = "type", Target = "~T:More20.GoodFlags")]

namespace More20;

public enum BadFlags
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
