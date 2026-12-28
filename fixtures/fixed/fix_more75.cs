// rules: CA1054
using System;

namespace More75;

public class Uris
{
    public Uris(string url) { Console.WriteLine(url); }
    public Uris(System.Uri url) : this(url.ToString()) { }
    public void F(string url) { Console.WriteLine(url); }
    public void F(System.Uri url) => F(url.ToString());
    public void G(string uriText, int a) { Console.WriteLine(uriText + a); }
    public void G(System.Uri uriText, int a) => G(uriText.ToString(), a);
    public static string H(string url) => url;
    public static string H(System.Uri url) => H(url.ToString());
}
