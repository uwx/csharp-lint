// rules: CA2028
using System;
using System.Text.RegularExpressions;

namespace More38;

public static class Regexes
{
    public static void Run(Regex r, string s)
    {
        if (r.Match(s) is { Success: true } match183)
        {
            var m = match183;
            Console.WriteLine(m);
        }
        if (Regex.Match(s, "a") is { Success: true } match295)
        {
            Console.WriteLine(match295.Value);
        }
    }
}
