// rules: ConvertToExtensionBlock
using System;

namespace More91;

public static class Exts
{
    public static int A(this string s) => s.Length; //~ ConvertToExtensionBlock
    public static int B(this string s, int x) => s.Length + x;
    public static int C(this int x) => x;
}
