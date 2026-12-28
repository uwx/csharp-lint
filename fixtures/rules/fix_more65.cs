// rules: MoveToExtensionBlock
using System;

namespace More65;

public static class E2
{
    extension(string s)
    {
        public int Len => s.Length;
    }

    public static int Twice(this int x) => x * 2;
    public static int Three(this string s, int a = 3) { return s.Length + a; } //~ MoveToExtensionBlock
}
