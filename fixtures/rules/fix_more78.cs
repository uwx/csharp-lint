// rules: IDE0304
using System;
using System.Collections.Immutable;

namespace More78;

public static class Builders
{
    public static void F()
    {
        var b = ImmutableArray.CreateBuilder<int>(); //~ IDE0304
        b.Add(1); //~ IDE0304
        b.AddRange(new[] { 2, 3 }); //~ IDE0304
        ImmutableArray<int> c = b.ToImmutable();
        Console.WriteLine(c.Length);
    }
}
