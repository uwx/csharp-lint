// rules: IDE0370
#nullable enable
using System.Collections.Generic;

class Forgiving
{
    void F(string? s)
    {
        var a = new List<string>()!; //~ IDE0370
        List<string> names = new()!; //~ IDE0370
        var b = "x"!; //~ IDE0370
        var c = s!;
        var d = new int?();
        var e = new int?()!;
        System.Console.WriteLine(a + names + b + c + d + e);
    }
}
