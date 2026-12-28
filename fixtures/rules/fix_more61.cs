// rules: PossiblyMistakenUseOfInterpolatedStringInsert
using System;

namespace More61;

public static class Strings
{
    public static void F()
    {
        var s = $"{1}"; //~ PossiblyMistakenUseOfInterpolatedStringInsert
        Console.WriteLine(s);
    }
}
