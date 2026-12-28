// rules: NotAccessedVariable
#nullable enable
using System;

namespace More10;

public static class Unread
{
    private static int Get() => 1;
    private static void Use(object o) { }

    public static void Run()
    {
        _ = Get();
        _ = 2;
        _ = Get();
        _ = Get();
        int d = Get();
        d += 1;
        int e = Get();
        Use(e);
    }
}
