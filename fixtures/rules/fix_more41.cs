// rules: ReturnOfUsingVariable
using System;
using System.IO;

namespace More41;

public class RU
{
    public IDisposable F()
    {
        using var d = new MemoryStream();
        return d; //~ ReturnOfUsingVariable
    }

    public IDisposable G()
    {
        using (var d = new MemoryStream())
        {
            return d; //~ ReturnOfUsingVariable
        }
    }
}
