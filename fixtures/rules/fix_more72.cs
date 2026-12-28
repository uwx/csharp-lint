// rules: CA1870
using System;

namespace More72;

public static class Searches
{
    public static void F(string s)
    {
        _ = s.IndexOfAny(new[] { 'a', 'b', 'c', 'd', 'e', 'f' }); //~ CA1870
    }
}
