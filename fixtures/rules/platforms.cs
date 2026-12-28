// rules: CA1416 CA1422
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Runtime.Versioning;
namespace P1;

[SupportedOSPlatform("windows")] public class Win { public static int F; public static int P { get; set; } public int I; public static event Action? E; public static void Go() { } public Win() { } public void M() { } public const int K = 1; public static void Fire() { E?.Invoke(); } }
[SupportedOSPlatform("windows10.0.1000")] public static class Win10 { public static void Go() { } }
[SupportedOSPlatform("windows")] public enum WinEnum { A, B }
[SupportedOSPlatform("windows")] public interface IWin { void M(); }
public delegate void WinDel();
[UnsupportedOSPlatform("browser")] public static class NoBrowser { public static void Go() { } }
[UnsupportedOSPlatform("windows")] public static class NoWin { public static void Go() { } }
[SupportedOSPlatform("windows"), SupportedOSPlatform("linux")] public static class Two { public static void Go() { } }
public static class Mixed { [SupportedOSPlatform("windows")] public static void Go() { } public static void Free() { } [SupportedOSPlatform("windows")] public static int P { get => 1; set { } } public static int Q { get => 1; [SupportedOSPlatform("windows")] set { } } }
public static class Kinds
{
    public static void A() { Console.WriteLine(Win.F); } //~ CA1416
    public static void B() { Console.WriteLine(Win.P); Win.P = 1; } //~ CA1416
    public static void C() { Win.E += () => { }; } //~ CA1416
    public static void D() { var w = new Win(); w.M(); w.I = 1; } //~ CA1416
    public static void E() { Win? w = null; Console.WriteLine(w); }
    public static void F(Win w) { w.M(); } //~ CA1416
    public static void G() { Action a = Win.Go; a(); } //~ CA1416
    public static void H() { Console.WriteLine(Win.K); Console.WriteLine(typeof(Win)); Console.WriteLine(nameof(Win.Go)); } //~ CA1416
    public static void I() { Console.WriteLine(WinEnum.A); } //~ CA1416
    public static void J(IWin w) { w.M(); } //~ CA1416
    public static void K(WinDel w) { w(); }
    public static void L() { NoBrowser.Go(); NoWin.Go(); Two.Go(); Win10.Go(); } //~ CA1416
    public static void M() { Mixed.Go(); Mixed.Free(); Mixed.P = 1; Mixed.Q = 1; Console.WriteLine(Mixed.Q); } //~ CA1416
    public static void N() { var l = new List<Win>(); Console.WriteLine(l); object o = l; Console.WriteLine(o is Win); } //~ CA1416
    public static int Fld = Win.F; //~ CA1416
    public static int Prp => Win.P; //~ CA1416
}
public static class Guards
{
    public static void A() { if (OperatingSystem.IsWindows()) Win.Go(); else Win.Go(); } //~ CA1416
    public static void B() { if (!OperatingSystem.IsWindows()) Win.Go(); else Win.Go(); } //~ CA1416
    public static void C() { if (!OperatingSystem.IsWindows()) throw new PlatformNotSupportedException(); Win.Go(); }
    public static void D(bool b) { if (OperatingSystem.IsWindows() && b) Win.Go(); if (OperatingSystem.IsWindows() || b) Win.Go(); if (b && OperatingSystem.IsWindows()) Win.Go(); } //~ CA1416
    public static void E() { if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows)) Win.Go(); if (RuntimeInformation.IsOSPlatform(OSPlatform.Linux)) Win.Go(); } //~ CA1416
    public static void F() { if (OperatingSystem.IsWindowsVersionAtLeast(10, 0, 2000)) Win10.Go(); if (OperatingSystem.IsWindowsVersionAtLeast(6)) Win10.Go(); if (OperatingSystem.IsWindows()) Win10.Go(); if (OperatingSystem.IsWindowsVersionAtLeast(10)) Win.Go(); } //~ CA1416
    public static void G() { var w = OperatingSystem.IsWindows(); if (w) Win.Go(); }
    public static void H() { Debug.Assert(OperatingSystem.IsWindows()); Win.Go(); }
    public static int I() => OperatingSystem.IsWindows() ? Win.F : Win.F; //~ CA1416
    public static bool J() => OperatingSystem.IsWindows() && Win.F > 1;
    public static bool K() => !OperatingSystem.IsWindows() || Win.F > 1;
    public static void L() { if (OperatingSystem.IsWindows()) { Action a = () => Win.Go(); a(); Loc(); } void Loc() { Win.Go(); } }
    public static void M() { while (OperatingSystem.IsWindows()) { Win.Go(); } }
    public static void N() { if (OperatingSystem.IsOSPlatform("windows")) Win.Go(); if (OperatingSystem.IsLinux()) Win.Go(); if (OperatingSystem.IsLinux() || OperatingSystem.IsWindows()) { Win.Go(); Two.Go(); } } //~ CA1416
    [SupportedOSPlatformGuard("windows")] private static bool Is => true; [SupportedOSPlatformGuard("windows")] private static readonly bool Isf = true;
    public static void O() { if (Is) Win.Go(); if (Isf) Win.Go(); }
    public static void P() { if (OperatingSystem.IsBrowser()) { NoBrowser.Go(); } if (!OperatingSystem.IsWindows()) NoWin.Go(); if (OperatingSystem.IsWindows()) NoWin.Go(); if (OperatingSystem.IsLinux()) NoWin.Go(); } //~ CA1416
    public static void Q() { try { if (!OperatingSystem.IsWindows()) return; Win.Go(); } finally { Win.Go(); } } //~ CA1416
    public static void R() { foreach (var i in new[] { 1 }) { if (!OperatingSystem.IsWindows()) continue; Win.Go(); } Win.Go(); } //~ CA1416
    public static void S() { switch (OperatingSystem.IsWindows()) { case true: Win.Go(); break; default: Win.Go(); break; } } //~ CA1416
    public static void T() { if (OperatingSystem.IsWindows() == true) Win.Go(); if (OperatingSystem.IsWindows() == false) return; Win.Go(); } //~ CA1416
}
[SupportedOSPlatform("windows")] public static class Inside { public static void A() { Win.Go(); Win10.Go(); Two.Go(); NoWin.Go(); NoBrowser.Go(); } [SupportedOSPlatform("windows11.0")] public static void B() { Win10.Go(); } class Nest { void F() { Win.Go(); } } } //~ CA1416
[UnsupportedOSPlatform("windows")] public static class InsideNo { public static void A() { NoWin.Go(); Win.Go(); Two.Go(); } } //~ CA1416
public class Derived : IDisposable { [SupportedOSPlatform("windows")] public virtual void V() { Win.Go(); } public void Dispose() { V(); GC.SuppressFinalize(this); } } //~ CA1416
public static class Obsn { [ObsoletedOSPlatform("windows")] public static void A() { } [ObsoletedOSPlatform("windows10.0", "Use B")] public static void B() { } [ObsoletedOSPlatform("linux")] public static void C() { } public static void Use() { A(); B(); C(); if (OperatingSystem.IsWindows()) { A(); C(); } if (!OperatingSystem.IsWindows()) A(); } [SupportedOSPlatform("windows")] public static void Use2() { A(); B(); C(); } } //~ CA1422
public static class Bcl { public static void A() { Console.SetWindowSize(1, 1); Console.WindowLeft = 1; Console.Title = "a"; Console.WriteLine(Console.Title); Console.CursorVisible = true; Console.WriteLine(Console.CursorVisible); Process.Start("a"); _ = new System.IO.FileInfo("a") { UnixFileMode = System.IO.UnixFileMode.None }; System.IO.File.Encrypt("a"); Console.WriteLine(Process.GetCurrentProcess().ProcessorAffinity); System.Threading.Thread.CurrentThread.SetApartmentState(System.Threading.ApartmentState.STA); } } //~ CA1416
