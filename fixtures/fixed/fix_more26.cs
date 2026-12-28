// rules: SYSLIB1096
using System;
using System.Runtime.InteropServices;

namespace More26;

[System.Runtime.InteropServices.Marshalling.GeneratedComInterface]
[Guid("00000000-0000-0000-0000-000000000001"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public partial interface I1
{
    void M();
}

[ComImport, Guid("00000000-0000-0000-0000-000000000002"), InterfaceType(ComInterfaceType.InterfaceIsDual)]
public interface I2
{
    void M();
}
