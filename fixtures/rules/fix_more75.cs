// rules: CA1054
using System;

namespace More75;

public class Uris
{
    public Uris(string url) { Console.WriteLine(url); } //~ CA1054
    public void F(string url) { Console.WriteLine(url); } //~ CA1054
    public void G(string uriText, int a) { Console.WriteLine(uriText + a); } //~ CA1054
    public static string H(string url) => url; //~ CA1054
}
