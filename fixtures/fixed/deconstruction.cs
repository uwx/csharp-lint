// rules: UseDeconstruction
using System;
using System.Collections.Generic;
namespace F;
public class A
{
    public void M(KeyValuePair<int, string> p)
    {
        var (key, item) = p;
        Console.WriteLine($"{key}{item}");
    }
    public void N(List<KeyValuePair<int, string>> pairs)
    {
        foreach (var (key, item) in pairs)
        {
            Console.WriteLine($"{key}{item}");
        }
    }
}
