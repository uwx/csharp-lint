// rules: ExtractCommonPropertyPattern
using System;

namespace More59;

public class CityInfo
{
    public string Name { get; set; } = "";
    public int ZipCode { get; set; }
}

public class Addr
{
    public CityInfo City { get; set; } = new();
}

public static class Patterns
{
    public static void F(Addr value)
    {
        if (value is { City.Name: "Paris", City.ZipCode: 75000 }) Console.WriteLine(1); //~ ExtractCommonPropertyPattern
    }
}
