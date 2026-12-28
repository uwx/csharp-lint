// rules: CA1421
using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

[assembly: DisableRuntimeMarshalling]

namespace More25;

public static class Sizes
{
    public static void Run(object obj)
    {
        _ = Marshal.SizeOf(typeof(int)); //~ CA1421
        _ = Marshal.SizeOf<Guid>(); //~ CA1421
        _ = Marshal.SizeOf(obj); //~ CA1421
    }
}
