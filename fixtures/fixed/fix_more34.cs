// rules: CA1845 CA1872
using System;

namespace More34;

public static class Strings
{
    public static void Run(string s, string t, byte[] bytes)
    {
        _ = string.Concat(s.AsSpan(1), (t).AsSpan());
        _ = string.Concat(s.AsSpan(1, 2), t.AsSpan(2));
        _ = string.Concat(s.Substring(1), t);
        _ = Convert.ToHexString(bytes);
        _ = BitConverter.ToString(bytes, 1).Replace("-", "");
    }
}
