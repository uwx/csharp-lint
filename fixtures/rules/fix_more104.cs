// rules: ShortLivedHttpClient
using System;
using System.Net.Http;

namespace More104;

public static class Http
{
    public static void Call()
    {
        _ = new HttpClient(); //~ ShortLivedHttpClient
        Console.WriteLine(1);
    }
}
