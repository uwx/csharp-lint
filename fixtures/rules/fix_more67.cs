// rules: IteratorMethodResultIsIgnored
using System;
using System.Collections.Generic;

namespace More67;

public static class Iterators
{
    public static void F()
    {
        Produce(); //~ IteratorMethodResultIsIgnored
    }

    public static IEnumerable<int> Produce()
    {
        yield return 1;
    }
}
