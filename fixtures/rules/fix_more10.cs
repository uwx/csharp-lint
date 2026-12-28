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
        int a = Get(); //~ NotAccessedVariable
        a = 2;
        int b; //~ NotAccessedVariable
        b = Get();
        int c = Get(); //~ NotAccessedVariable
        c++;
        int d = Get(); //~ NotAccessedVariable
        d += 1;
        int e = Get();
        Use(e);
    }
}
