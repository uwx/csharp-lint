using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;

namespace n3;

[ObsoleteAttribute]
public class Attr1 { }

public class Attr2Attribute : Attribute { }
public class Attr2 { }
[Attr2Attribute]
public class Attr3 { }

public class Bs { public virtual void M(int a) { } public virtual int P { get; set; } }
public sealed class Sealed1 : Bs
{
    public sealed override void M(int a) { }
    public sealed override int P { get; set; }
}
public abstract class Abs1 { public abstract void M(); public virtual void N() { } }
public interface If3 { virtual void M() { } }
public interface If1 { void M(); abstract void N(); }
public interface If2 { static abstract void S(); }
public class Ov1 : Abs1 { public override void M() { } public sealed override void N() { } }

public class Constraint
{
    public void N1<T>() where T : notnull { }
    public void N2<T>() where T : class { }
    public void N3<T>() where T : class? { }
    public void N4<T>() where T : struct { }
    public void N6<T>() where T : Bs { }
    public void N7<T>() where T : Bs? { }
    public void N8<T>() where T : unmanaged { }
    public void N9<T>() where T : new() { }
    public void U1<T>() { }
    public void U2<T, U>() { }
    public class G1<T> { }
    public class G2<T> { public T? F; public void M(T t) { } }
    public class G3<T> where T : class { public static int Count; public static void M() { } }
}

public class Params1
{
    public void M(params int[] a) { }
    public void M2(params int[] a) => Console.WriteLine(a.Length);
}
public class Params2 : Params1
{
    public new void M(params int[] a) { }
}
public class ParamsBase { public virtual void V(params int[] a) { } }
public class ParamsDerived : ParamsBase { public override void V(params int[] a) { } }

public class Scoped1
{
    public void A(scoped Span<int> s) { }
    public void B(scoped ref Span<int> s) { }
    public void D(scoped ref Span<int> s) { }
    public void E(scoped Span<int> s) => Console.WriteLine(s.Length);
}

public class Req1
{
    public int X { get; set; }
    [SetsRequiredMembers]
    public Req1() { X = 1; }
}
public class Req2
{
    public required int X { get; set; }
    [SetsRequiredMembers]
    public Req2() { X = 1; }
}
public class Req3
{
    public required int X { get; set; }
    public Req3() { X = 1; }
}

public class Strings
{
    public void M(string s, IEnumerable<char> e)
    {
        foreach (var c in s.ToCharArray()) Console.WriteLine(c);
        var a = s.ToCharArray();
        Console.WriteLine(a[0] + s.ToCharArray()[0] + s.ToCharArray().Length + s.ToCharArray().Count());
        var n = s!;
        string? p = null;
        var q = p!;
        var z = n!;
        Console.WriteLine($"{e}{q}{z}" + n.Length + p?.Length);
        object o = s;
        if (o is string txt && txt != null) Console.WriteLine(txt);
        if (o is string t2) Console.WriteLine(t2 is not null);
        if (o is not null && o is string t3) Console.WriteLine(t3);
        if (o is string t4 && t4 is { }) Console.WriteLine(t4);
        if (s is string && s is not null) Console.WriteLine(s);
    }
}

public class Threads
{
    [ThreadStatic] private static int s1;
    [ThreadStatic] private static int s2 = 1;
    [ThreadStatic] private int i1;
    [ThreadStatic] private int i2 = 2;
    private static int a = b;
    private static int b = 5;
    public static int C = a + b;
    public void M() { Console.WriteLine(s1 + s2 + i1 + i2); }
}

public class Exceptions
{
    public void M(string a, int b)
    {
        if (a == null) throw new ArgumentNullException("b");
        if (a == null) throw new ArgumentNullException(nameof(b));
        if (a == null) throw new ArgumentNullException(nameof(a));
        if (a == null) throw new ArgumentException("x", nameof(a));
        if (a == null) throw new ArgumentNullException();
        Console.WriteLine(b);
    }
}

public class Locals
{
    public int M(int x)
    {
        void Unused() { }
        int Used(int y) => y + 1;
        void UsedVoid() { }
        UsedVoid();
        int L2() { return 1; }
        L2();
        return Used(x) + x;
    }
    public void Returns(int x)
    {
        int F(int y) => y + 1;
        F(x);
        int G(int y) => y + 2;
        Console.WriteLine(G(x) + x);
    }
}

public class Casts
{
    public void M(object o, Bs bs)
    {
        var a = (Sealed1)o;
        var b = o as Sealed1;
        var c = bs as Sealed1;
        var d = (Sealed1)bs;
        Console.WriteLine($"{a}{b}{c}{d}");
    }
}

public interface IA { void M(); }
public interface IB { void M(); }
public class Amb1 : IA, IB { public void M() { } }

public class Eq
{
    public void M(int[] a, List<int> l, int? q)
    {
        Console.WriteLine(object.ReferenceEquals(a, a));
        Console.WriteLine(object.ReferenceEquals(q, null));
        Console.WriteLine(ReferenceEquals(l, null));
    }
}

public struct St1 { public int A; }
public struct St2 { public int A; public override bool Equals(object? o) => false; public override int GetHashCode() => 0; }
public struct St3 : IEquatable<St3> { public int A; public bool Equals(St3 o) => A == o.A; public override bool Equals(object? o) => false; public override int GetHashCode() => 0; public static bool operator ==(St3 x, St3 y) => x.Equals(y); public static bool operator !=(St3 x, St3 y) => !x.Equals(y); }
public class UseSt
{
    public bool A(St1 x, St1 y) => x.Equals(y);
    public bool B(St2 x, St2 y) => x.Equals(y) || object.Equals(x, y);
    public bool C(St3 x, St3 y) => x.Equals(y) || x == y;
    public int D(St1 x) => x.GetHashCode();
    public IEnumerable<St1> E(List<St1> l) => l.Where(x => x.Equals(default));
}

public class With1
{
    public record R(int A, int B);
    public void M(R r)
    {
        var a = r with { };
        var b = r with { A = 1 };
        var c = new St2 { A = 1 } with { };
        Console.WriteLine($"{a}{b}{c}");
    }
}

public class Warn
{
#pragma warning disable CS0168
#pragma warning disable CS0219
    public void M()
    {
        int unused = 1;
    }
#pragma warning restore CS0219
}

#nullable enable
#nullable enable
#nullable disable
#nullable disable
#nullable restore
public class NullableFiles
{
    public string? S;
    public string T = "";
#nullable enable
    public string? U;
#nullable disable
}

public class Engine
{
    public static void StaticUse() { Params2 p = new(); p.M(new int[1]); new Sealed1().M(1); Console.WriteLine(new Attr1()); new Attr2(); Console.WriteLine(new Attr3()); var s = new St1(); Console.WriteLine(new UseSt().D(s).ToString() + new UseSt().A(s, s) + new UseSt().C(default, default)); }
}
