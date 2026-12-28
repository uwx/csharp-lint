// rules: ShortLivedHttpClient
using System;
using System.Net.Http;

namespace More104;

public static class Http
{
    public static void Call()
    {
        _ = _httpClient;
        Console.WriteLine(1);
    }

    private static readonly HttpClient _httpClient = new HttpClient();
}
