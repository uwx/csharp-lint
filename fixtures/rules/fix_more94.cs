// rules: SimilarAnonymousTypeNearby
using System;

namespace More94;

public static class Anon
{
    public static void F()
    {
        var a = new { B = 1, A = 2 }; //~ SimilarAnonymousTypeNearby
        var b = new { A = 2, B = 1 }; //~ SimilarAnonymousTypeNearby
        Console.WriteLine(a);
        Console.WriteLine(b);
    }
}
