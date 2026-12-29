// rules: IDE0370
#nullable enable
using System.Collections.Generic;

class Forgiving
{
    void F(string? s)
    {
        var a = new List<string>();
        List<string> names = new();
        var b = "x";
        var c = s!;
        var d = new int?();
        var e = new int?()!;
        System.Console.WriteLine(a + names + b + c + d + e);
    }
}
