// rules: CA1416
#nullable enable
using System;
using System.Runtime.Versioning;
[assembly: SupportedOSPlatform("windows")]
namespace P3;
[SupportedOSPlatform("windows6.1")] public static class W61 { public static void Go() { } }
[SupportedOSPlatform("windows7.0")] public static class W7 { public static void Go() { } }
[SupportedOSPlatform("windows8.0")] public static class W8 { public static void Go() { } }
[SupportedOSPlatform("windows10.0")] public static class W10 { public static void Go() { } }
[SupportedOSPlatform("linux")] public static class Lx { public static void Go() { } }
[UnsupportedOSPlatform("windows")] public static class Nw { public static void Go() { } }
public static class Use
{
    public static void A() { W61.Go(); W7.Go(); W8.Go(); W10.Go(); Lx.Go(); Nw.Go(); } //~ CA1416
    [SupportedOSPlatform("windows")] public static void B() { W61.Go(); W7.Go(); W8.Go(); W10.Go(); Lx.Go(); Nw.Go(); } //~ CA1416
    [SupportedOSPlatform("windows6.0")] public static void C() { W61.Go(); W7.Go(); W8.Go(); W10.Go(); } //~ CA1416
    [SupportedOSPlatform("windows8.0")] public static void D() { W61.Go(); W7.Go(); W8.Go(); W10.Go(); } //~ CA1416
    public static void E() { if (OperatingSystem.IsWindows()) { W61.Go(); W7.Go(); W8.Go(); } if (OperatingSystem.IsWindowsVersionAtLeast(8)) { W8.Go(); W10.Go(); } } //~ CA1416
}
[SupportedOSPlatform("windows8.0")] public static class Typed { public static void A() { W61.Go(); W8.Go(); W10.Go(); } [SupportedOSPlatform("windows")] public static void B() { W61.Go(); W8.Go(); } [SupportedOSPlatform("windows10.0")] public static void C() { W10.Go(); } } //~ CA1416
