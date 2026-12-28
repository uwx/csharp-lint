using System;
using System.Collections.Generic;
using System.IO;
using System.Threading.Tasks;

public static class Appending
{
    public static List<int> D(IEnumerable<int> more)
    {
        List<int> m = [1];
        m.Add(3);
        m.AddRange([4, 5]);
        List<int> n = [];
        n.AddRange(more);
        List<int> o = [1, 2, ];
        o.Add(3);
        Console.WriteLine(n.Count + o.Count);
        return m;
    }
}
