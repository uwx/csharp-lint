// rules: UseDeconstruction
using System;
using System.Collections.Generic;
namespace F;
public class A
{
    public void M(KeyValuePair<int, string> p)
    {
        var pair = p; //~ UseDeconstruction
        int key = pair.Key;
        string? item = pair.Value;
        Console.WriteLine($"{key}{item}");
    }
    public void N(List<KeyValuePair<int, string>> pairs)
    {
        foreach (var pair in pairs) //~ UseDeconstruction
        {
            int key = pair.Key;
            string? item = pair.Value;
            Console.WriteLine($"{key}{item}");
        }
    }
}
