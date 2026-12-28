// rules: CA1513
#nullable enable
using System;

namespace More22;

public class Guards
{
    private bool _disposed;
    private readonly object _gate = new();

    public void Instance()
    {
        if (_disposed) //~ CA1513
        {
            throw new ObjectDisposedException(nameof(Guards));
        }
        if (_gate == null) //~ CA1513
        {
            throw new ObjectDisposedException("gate");
        }
    }

    public static void Static(string? s)
    {
        if (s == null) //~ CA1513
        {
            throw new ObjectDisposedException("s");
        }
        if (s is null) //~ CA1513
        {
            throw new ObjectDisposedException("s");
        }
        if (true) //~ CA1513
        {
            throw new ObjectDisposedException("none");
        }
    }
}
