// rules: CA2028
using System;
using System.Text.RegularExpressions;

namespace More38;

public static class Regexes
{
    public static void Run(Regex r, string s)
    {
        if (r.IsMatch(s)) //~ CA2028
        {
            var m = r.Match(s);
            Console.WriteLine(m);
        }
        if (Regex.IsMatch(s, "a")) //~ CA2028
        {
            Console.WriteLine(Regex.Match(s, "a").Value);
        }
    }
}
