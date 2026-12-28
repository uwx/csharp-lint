// rules: CA1845 CA1872
using System;

namespace More34;

public static class Strings
{
    public static void Run(string s, string t, byte[] bytes)
    {
        _ = s.Substring(1) + t; //~ CA1845
        _ = s.Substring(1, 2) + t.Substring(2); //~ CA1845
        _ = string.Concat(s.Substring(1), t);
        _ = BitConverter.ToString(bytes).Replace("-", ""); //~ CA1872
        _ = BitConverter.ToString(bytes, 1).Replace("-", ""); //~ CA1872
    }
}
