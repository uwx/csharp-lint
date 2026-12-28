// rules: SimilarAnonymousTypeNearby
using System;

namespace More94;

public static class Anon
{
    public static void F()
    {
        var a = new { A = 2, B = 1 };
        var b = new { A = 2, B = 1 };
        Console.WriteLine(a);
        Console.WriteLine(b);
    }
}
