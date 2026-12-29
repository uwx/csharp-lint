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
        var cast = objects.Where(x => x is List<string>).Cast<List<string>>(); //~ IDE0121
        var select = objects.Where(x => x is List<string>).Select(x => (List<string>)x); //~ IDE0121
        var value = objects.Where(x => x is int).Cast<int>(); //~ IDE0121
        Console.WriteLine(mismatch.Count() + cast.Count() + select.Count() + value.Count());
    }
}
