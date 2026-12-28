// rules: CA1870
using System;

namespace More72;

public static class Searches
{
    public static void F(string s)
    {
        _ = s.AsSpan().IndexOfAny(values);
    }
    private static readonly System.Buffers.SearchValues<char> values = System.Buffers.SearchValues.Create(new[] { 'a', 'b', 'c', 'd', 'e', 'f' });

}
