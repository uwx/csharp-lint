// rules: SuspiciousTypeConversion.Global
using System;

namespace More105;

public interface IPage { }
public interface IPost { }

public static class Checks
{
    public static void F(IPage page)
    {
        if (page is IPage and IPost) Console.WriteLine(1); //~ SuspiciousTypeConversion.Global
    }
}
