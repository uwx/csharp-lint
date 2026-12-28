// rules: RegExpInspections
using System;
using System.Text.RegularExpressions;

namespace More84;

public static class Regexes
{
    public static void F()
    {
        _ = new Regex("[z-a]"); //~ RegExpInspections
    }
}
