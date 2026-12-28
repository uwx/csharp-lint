// rules: PossibleMultipleEnumeration
using System;
using System.Collections.Generic;

namespace More88;

public static class Enums
{
    private static IEnumerable<int> Get() { yield return 1; }

    public static void F()
    {
        System.Collections.Generic.List<int> xs = new System.Collections.Generic.List<int>(Get());
        foreach (var x in xs) Console.WriteLine(x);
        foreach (var x in xs) Console.WriteLine(x);
    }
}
