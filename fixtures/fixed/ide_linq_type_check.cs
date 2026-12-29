// rules: IDE0121
#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;

class LinqTypeCheck
{
    public void F(object[] objects)
    {
        var mismatch = objects.Where(x => x is List<string?>).Cast<List<string>>();
        var cast = objects.OfType<List<string>>();
        var select = objects.OfType<List<string>>();
        var value = objects.Where(x => x is int).Cast<int>();
        Console.WriteLine(mismatch.Count() + cast.Count() + select.Count() + value.Count());
    }
}
