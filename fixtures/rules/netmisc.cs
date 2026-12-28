// rules: CA1046 CA1420 CA1421 CA1516 CA2119 CA2153 CA5381 CA5387 CA5388 CA5399 CA5400
using System;
using System.Net.Http;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Runtime.Intrinsics;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using AdvSimd = System.Runtime.Intrinsics.Arm.AdvSimd;
using Avx2 = System.Runtime.Intrinsics.X86.Avx2;
using Sse = System.Runtime.Intrinsics.X86.Sse;
using Sse2 = System.Runtime.Intrinsics.X86.Sse2;

[assembly: DisableRuntimeMarshalling]

namespace NetMisc
{
public class Eq { public int V; public static bool operator ==(Eq a, Eq b) => true; public static bool operator !=(Eq a, Eq b) => false; public override bool Equals(object? o) => false; public override int GetHashCode() => 0; }
public interface ISec { bool Check(); } internal interface ISeci { bool Check(); }
public class Sec : ISeci { public virtual bool Check() => true; } //~ CA2119
public class Ne { public static Ne operator -(Ne a, Ne b) => a; public static Ne operator *(Ne a, Ne b) => a; public static Ne operator |(Ne a, Ne b) => a; public static Ne operator ==(Ne a, Ne b) => a; public static Ne operator !=(Ne a, Ne b) => a; } //~ CA1046
public static class Vx
{
    public static Vector128<int> A(Vector128<int> a, Vector128<int> b) { if (Sse2.IsSupported) { return Sse2.Add(a, b); } return Sse2.IsSupported ? Sse2.Subtract(a, b) : Vector128.Add(a, b); } //~ CA1516
    public static Vector128<float> B(Vector128<float> a, Vector128<float> b) { return Sse.Add(a, Sse.Multiply(b, b)); } //~ CA1516
    public static Vector128<int> C(Vector128<int> a, Vector128<int> b) { return AdvSimd.Add(a, b); } //~ CA1516
    public static Vector256<int> D(Vector256<int> a, Vector256<int> b) => Avx2.And(a, Avx2.Or(a, Avx2.Xor(b, a))); //~ CA1516
}
public static class Sc
{
    public static void A() { using var h = new HttpClientHandler(); h.CheckCertificateRevocationList = false; using var c = new HttpClient(h); } //~ CA5399
    public static void B() { using var c = new HttpClient(); }
    public static void C() { using var h = new HttpClientHandler(); using var c = new HttpClient(h); } //~ CA5399
    public static void D(bool b) { using var h = new HttpClientHandler(); if (b) { h.CheckCertificateRevocationList = true; } using var c = new HttpClient(h); } //~ CA5400
    public static void E() { using var h = new HttpClientHandler { CheckCertificateRevocationList = true }; using var c = new HttpClient(h); }
    public static byte[] F(string p, byte[] s, int n) { using var r = new Rfc2898DeriveBytes(p, s, n, HashAlgorithmName.SHA256); return r.GetBytes(10); }
    public static byte[] G(string p, byte[] s, bool b) { var n = 100; if (b) { n = 200000; } using var r = new Rfc2898DeriveBytes(p, s, n, HashAlgorithmName.SHA256); return r.GetBytes(10); } //~ CA5388
    public static byte[] G2(string p, byte[] s) { var n = 100; using var r = new Rfc2898DeriveBytes(p, s, n, HashAlgorithmName.SHA256); return r.GetBytes(10); } //~ CA5387
    public static void I(X509Certificate2 c, bool b) { using var s = new X509Store(StoreName.Root); s.Add(c); var n = StoreName.My; if (b) { n = StoreName.Root; } using var t = new X509Store(n); t.Add(c); using var u = new X509Store("Root"); u.Add(c); using var v = new X509Store(StoreName.My); v.Add(c); } //~ CA5381
}
public static unsafe class Pi
{
    [DllImport("x", SetLastError = true)] internal static extern int A(int a); //~ CA1420
    [DllImport("x")] internal static extern int B(string a); //~ CA1420
    [DllImport("x")] internal static extern int C(ref int a); //~ CA1420
    [DllImport("x", PreserveSig = false)] internal static extern int D(int a); //~ CA1420
    [DllImport("x")] internal static extern bool E(int a);
    [DllImport("x")] internal static extern int F(delegate* unmanaged<int> a);
    public static void G() { A(1); B("a"); var i = 1; C(ref i); D(1); E(1); Marshal.GetLastWin32Error(); Marshal.SizeOf<Ia>(); Marshal.GetDelegateForFunctionPointer<Action>(0); Marshal.PtrToStructure<Ia>(0); } //~ CA1421
}
[InlineArray(4)] public struct Ia { private int _a; }
public class Corrupt { [System.Runtime.ExceptionServices.HandleProcessCorruptedStateExceptions] public void M() { try { Console.WriteLine(1); } catch (Exception) { } } [System.Runtime.ExceptionServices.HandleProcessCorruptedStateExceptions] public void N() { try { Console.WriteLine(1); } catch (Exception) { throw; } } [System.Runtime.ExceptionServices.HandleProcessCorruptedStateExceptions] public void O() { try { Console.WriteLine(1); } catch (AccessViolationException) { } } } //~ CA2153
}
