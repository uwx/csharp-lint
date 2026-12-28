// rules: SYSLIB1045 SYSLIB1054 SYSLIB1055 SYSLIB1057 SYSLIB1058 SYSLIB1090 SYSLIB1092 SYSLIB1096 SYSLIB1097 SYSLIB1099
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;
using System.Text.RegularExpressions;
namespace K2;
public static partial class P
{
    [DllImport("a")] public static extern int A1(int a); //~ SYSLIB1054
    [DllImport("a")] private static extern void A2(string a); //~ SYSLIB1054
    [DllImport("a", CharSet = CharSet.Unicode)] internal static extern void A3(string a); //~ SYSLIB1054
    [DllImport("a", SetLastError = true)] public static extern bool A4(); //~ SYSLIB1054
    [DllImport("a")] public static extern void A5(System.Text.StringBuilder a);
    [DllImport("a")] public static extern void A6(int[] a); //~ SYSLIB1054
    [DllImport("a", PreserveSig = false)] public static extern void A7(); //~ SYSLIB1054
    [DllImport("a", BestFitMapping = true)] public static extern void A8();
    [DllImport("a", ExactSpelling = false)] public static extern void A9(); //~ SYSLIB1054
    [DllImport("a", CallingConvention = CallingConvention.Cdecl)] public static extern void A10(ref int a, out int b, in int c); //~ SYSLIB1054
    [DllImport("a", CharSet = CharSet.Ansi)] public static extern void A11(string a); //~ SYSLIB1054
    [DllImport("a", CharSet = CharSet.Auto)] public static extern void A12(string a); //~ SYSLIB1054
    [DllImport("a")] public static extern S1 A13(S1 a); [DllImport("a")] public static extern void A14(S2 a); [DllImport("a")] public static extern unsafe void A15(int* a, void* b); [DllImport("a")] public static extern void A16(Action a); [DllImport("a")] public static extern void A17(object a); [DllImport("a")] public static extern void A18([MarshalAs(UnmanagedType.LPWStr)] string a, [MarshalAs(UnmanagedType.Bool)] bool b); [DllImport("a")] public static extern void A19(params int[] a); [DllImport("a")] public static extern unsafe void A20(delegate* unmanaged<void> a); [DllImport("a")] public static extern void A21(SafeHandle a); [DllImport("a")] public static extern string A22(); [DllImport("a")] public static extern void A23(DateTime a, Guid g, IntPtr p, DayOfWeek d, char c); [DllImport("a", ThrowOnUnmappableChar = true)] public static extern void A24(); [DllImport("a", EntryPoint = "z")] public static extern void A25(); [DllImport("a")] public static extern ref int A26(); [DllImport("a")] public static extern void A27(HandleRef h); [DllImport("a")] public static extern void A28(List<int> h); [DllImport("a")] public static extern void A29(Span<int> h); [DllImport("a")] public static extern void A30(dynamic h); //~ SYSLIB1054
    [LibraryImport("a")] public static partial int B1([In, Out] int[] a); [LibraryImport("a")] public static partial int B2(int[] a); [LibraryImport("a", StringMarshalling = StringMarshalling.Utf8)] public static partial int B3([Out] byte[] a); //~ SYSLIB1092
    static void Use() { [DllImport("a")] static extern void L1(); L1(); }
    static void Rx(string s, Regex q, string p)
    {
        _ = new Regex("a"); _ = new Regex("a", RegexOptions.Compiled); _ = new Regex(p); _ = Regex.IsMatch(s, "a"); _ = Regex.IsMatch(s, "a", RegexOptions.IgnoreCase); _ = Regex.Replace(s, "a", "b"); _ = Regex.Split(s, "a"); _ = Regex.Matches(s, "a"); _ = Regex.Match(s, "a", RegexOptions.None, TimeSpan.FromSeconds(1)); _ = new Regex("a", RegexOptions.None, TimeSpan.FromSeconds(1)); _ = new Regex("a", RegexOptions.None, TimeSpan.Zero); const string c = "a"; _ = new Regex(c); _ = new Regex("a" + c); Regex n = new("a"); _ = new Regex("a", RegexOptions.NonBacktracking); var o = RegexOptions.Compiled; _ = new Regex("a", o); _ = Regex.Count(s, "a"); _ = Regex.EnumerateMatches(s, "a"); _ = Regex.Escape("a"); _ = new Regex(pattern: "a", options: RegexOptions.Multiline | RegexOptions.Compiled); _ = Regex.Replace(s, "a", m => ""); _ = new Regex($"a"); _ = new Regex("[z-a]"); _ = new Regex(""); _ = q.IsMatch("a"); _ = Regex.Replace(s, p, "b"); _ = Regex.IsMatch("a", s); _ = new Regex("a", RegexOptions.Compiled).IsMatch(s); _ = new Regex(options: RegexOptions.None, pattern: "a"); Console.WriteLine(n); //~ SYSLIB1045
    }
    private static readonly Regex F = new("x"); public static Regex G => new("x"); [GeneratedRegex("a")] private static partial Regex H(); //~ SYSLIB1045
}
public struct S1 { public int A; } [StructLayout(LayoutKind.Auto)] public struct S2 { public string A; }
[ComImport, Guid("00000000-0000-0000-0000-000000000001"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] public interface I1 { void M(); } //~ SYSLIB1096
[ComImport, Guid("00000000-0000-0000-0000-000000000002"), InterfaceType(ComInterfaceType.InterfaceIsDual)] public interface I2 { void M(); }
[ComImport, Guid("00000000-0000-0000-0000-000000000003")] public interface I3 { void M(); }
[GeneratedComInterface, Guid("00000000-0000-0000-0000-000000000004")] public partial interface I4 { void M(); }
[GeneratedComInterface, Guid("00000000-0000-0000-0000-000000000005"), InterfaceType(ComInterfaceType.InterfaceIsIDispatch)] internal partial interface I5 { void M(); } //~ SYSLIB1090
[ComVisible(true), Guid("00000000-0000-0000-0000-000000000006"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] public interface I6 { int M(string a); }
[ComImport, Guid("00000000-0000-0000-0000-000000000007"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] internal interface I7 { object M(object a); }
public class K1 : I4 { public void M() { } } public partial class K2a : I4 { public void M() { } } [GeneratedComClass] public partial class K3 : I4 { public void M() { } } public class K4 : I1 { public void M() { } } public abstract class K5 : I4 { public void M() { } } //~ SYSLIB1097
[ComImport, Guid("00000000-0000-0000-0000-000000000008")] public class Co { }
public static class Cast { public static void X(object o, I1 i1, I4 i4, K3 k3, Co co) { _ = (I4)i1; _ = (I1)i4; _ = i1 as I4; _ = i4 is I1; _ = (I4)co; _ = (I1)co; _ = (Co)(object)i4; _ = (I1)(object)i4; _ = i1 is I4 q; } } //~ SYSLIB1099
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(Ma1))] public static class Ma1 { } [CustomMarshaller(typeof(string), MarshalMode.ManagedToUnmanagedIn, typeof(Ma2))] public static class Ma2 { public static int ConvertToUnmanaged(string a) => 1; } [CustomMarshaller(null, MarshalMode.Default, typeof(Ma3))] public static class Ma3 { } [CustomMarshaller(typeof(int), MarshalMode.Default, null)] public static class Ma4 { } [CustomMarshaller(typeof(int), MarshalMode.Default, typeof(Ma5))] public static class Ma5 { public static int ConvertToUnmanaged(string a) => 1; public static string ConvertToManaged(int a) => ""; } //~ SYSLIB1055 SYSLIB1057
[NativeMarshalling(typeof(Ma6))] public struct N1 { } public static class Ma6 { } [NativeMarshalling(typeof(Ma7))] public struct N2 { } [CustomMarshaller(typeof(N2), MarshalMode.Default, typeof(Ma7))] public static class Ma7 { public static int ConvertToUnmanaged(N2 a) => 1; public static N2 ConvertToManaged(int a) => default; } [NativeMarshalling(null)] public struct N3 { } //~ SYSLIB1058
public static partial class Um { [LibraryImport("a")] public static partial void X([MarshalUsing(typeof(Ma6))] N1 a); }
