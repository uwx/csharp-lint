#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using System.Diagnostics.CodeAnalysis;

public record class R1(int X);
public record struct R2(int X);

namespace System.Diagnostics.Contracts
{
    public class PureAttribute : Attribute { }
}
namespace System.ServiceModel
{
    public class ServiceContractAttribute : Attribute { }
    public class OperationContractAttribute : Attribute { public bool IsOneWay { get; set; } }
}

public class AttrTests
{
    [System.Diagnostics.Contracts.Pure] void P1() { }
    [System.Diagnostics.Contracts.Pure] int P2() => 1;
}

public static class MathTests
{
    public static long L(uint u) => Math.Abs((long)u);
    public static int N(int x) => Math.Abs(Math.Abs(x));
    public static int M(int x) => Math.Abs(x);
}

public class FinalTests
{
    private sealed class Fin { ~Fin() { } public void Dispose() { GC.SuppressFinalize(this); } }
    private sealed class Plain { public void Dispose() { GC.SuppressFinalize(this); } }
}

public class Base { public static int S; public const int C = 1; public static int Prop { get; set; } public static void M() { } }
public class Derived : Base
{
    public void F()
    {
        var a = Derived.S;
        Derived.M();
        var c = Derived.C;
        var p = Derived.Prop;
        Console.WriteLine($"{a}{c}{p}");
    }
}

public class Underscores
{
    public void M(int _, string __)
    {
        var ___ = 1;
        Console.WriteLine(__ + ___);
    }
}

interface ISvc
{
    [System.ServiceModel.OperationContract] int Get();
    [System.ServiceModel.OperationContract(IsOneWay = true)] int Send();
    [System.ServiceModel.OperationContract(IsOneWay = true)] void SendVoid();
}
[System.ServiceModel.ServiceContract]
interface ISvc2
{
    [System.ServiceModel.OperationContract] int Get();
    [System.ServiceModel.OperationContract(IsOneWay = true)] void V();
}
interface INoService
{
    [System.ServiceModel.OperationContract] void Do();
}

partial class PT
{
    partial void Missing();
    partial void Declared(int a);
    partial void Declared(int b) { Console.WriteLine(b); }
}
partial class SingleClass { }

class ST
{
    void F(string s)
    {
        foreach (char c in s.ToCharArray()) Console.WriteLine(c);
        var arr = s.ToCharArray();
        Console.WriteLine(arr.Length);
    }
}

class WC
{
    public async Task F(IAsyncEnumerable<int> e, CancellationToken ct, CancellationToken other)
    {
        await foreach (var x in e.WithCancellation(ct)) Console.WriteLine(x);
        await foreach (var y in e.WithCancellation(other)) Console.WriteLine(y);
        await foreach (var z in e.WithCancellation(default)) Console.WriteLine(z);
        await foreach (var w in e.WithCancellation(CancellationToken.None)) Console.WriteLine(w);
    }
}

class SL
{
    private readonly SpinLock _lock = new();
    public void F() { bool taken = false; _lock.Enter(ref taken); _lock.Exit(); }
}

class UC
{
    public bool F1(byte b) => b >= 0;
    public bool F2(int x) => x <= int.MaxValue;
    public bool F3(uint u) => u < 0;
    public bool F4(byte b) => b <= 255;
    public bool F5(int x) => x > int.MinValue;
}

class GP
{
    public int P { get; }
    public string S { get; } = "";
    public int Q { get; init; }
}

class RF
{
    private readonly int a;
    private readonly string s;
    public RF() { a = 1; }
}

class RN
{
    [return: NotNull] public string? F(int? x) => x?.ToString();
    public void M([NotNull] string? x) { Console.WriteLine(x.Length); }
    [return: NotNull] public string? G() => "";
}

public record RP(int X)
{
    public int X { get; init; } = X;
}

class DK
{
    public void F()
    {
        var d = new Dictionary<string, int> { ["a"] = 1, ["a"] = 2 };
        var d2 = new Dictionary<string, int> { { "a", 1 }, { "a", 2 } };
        Console.WriteLine(d.Count + d2.Count);
    }
}

class OA
{
    private static bool Try(string s, out int value) { value = s.Length; return true; }
    public void F(string s)
    {
        if (Try(s, out var v)) { }
        Try(s, out int w);
        Try(s, out _);
    }
    public bool G(string s) => Try(s, out var ignored);
}

class RC
{
    public void F()
    {
        var l = new List<int>(0);
        var l2 = new List<int>(4);
        var sb = new System.Text.StringBuilder(0);
        var d = new Dictionary<int, int>(0);
        Console.WriteLine(l.Count + l2.Count + sb.Length + d.Count);
    }
}

class RO
{
    int F(int a, int b) => unchecked(a + b);
    int G(int a, int b) { checked { return a + b; } }
    int H(int a) { unchecked { return a; } }
}

public struct PlainS { public int X; }
class UseS
{
    public bool F(PlainS a, PlainS b)
    {
        var eq = a.Equals(b);
        var h = a.GetHashCode();
        return eq && h != 0;
    }
}

class RE
{
    public bool F(int a, int b, int? n, object o) => ReferenceEquals(a, b) || ReferenceEquals(n, o);
}

class RU
{
    public IDisposable F() { using var d = new MemoryStream(); return d; }
    public IDisposable G() { using (var d = new MemoryStream()) { return d; } }
}

class PF
{
    private int _x;
    public void M() { _x = 1; Console.WriteLine(_x); }
    public void N() { }
}

class EV
{
    public event EventHandler? Changed;
    public void OnChanged() { }
}
class EU
{
    private event EventHandler? E;
    public void M()
    {
        E += (s, a) => { };
        E -= (s, a) => { };
        E?.Invoke(this, EventArgs.Empty);
    }
}
