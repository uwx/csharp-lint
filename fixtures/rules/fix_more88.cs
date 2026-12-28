// rules: PossibleMultipleEnumeration
using System;
using System.Collections.Generic;

namespace More88;

public static class Enums
{
    private static IEnumerable<int> Get() { yield return 1; }

    public static void F()
    {
        IEnumerable<int> xs = Get();
        foreach (var x in xs) Console.WriteLine(x); //~ PossibleMultipleEnumeration
        foreach (var x in xs) Console.WriteLine(x); //~ PossibleMultipleEnumeration
    }
}
