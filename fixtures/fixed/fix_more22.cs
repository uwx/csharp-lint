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
        ObjectDisposedException.ThrowIf(_disposed, this);
        ObjectDisposedException.ThrowIf(_gate == null, this);
    }

    public static void Static(string? s)
    {
        ObjectDisposedException.ThrowIf(s == null, s);
        ObjectDisposedException.ThrowIf(s is null, s);
        if (true)
        {
            throw new ObjectDisposedException("none");
        }
    }
}
