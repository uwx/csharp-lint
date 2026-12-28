// rules: IDE0304
using System;
using System.Collections.Immutable;

namespace More78;

public static class Builders
{
    public static void F()
    {
        
        
        
        ImmutableArray<int> c = [1, .. new[] { 2, 3 }];
        Console.WriteLine(c.Length);
    }
}
