#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;

class Base7 { public virtual void M(int a = 1) { Console.WriteLine(a); } }
class Der7 : Base7 { public override void M(int a = 1) { base.M(); Console.WriteLine(a); } }
class Params7Base { public virtual void MP(params int[] a) { Console.WriteLine(a.Length); } }
class Params7Der : Params7Base { public override void MP(params int[] a) { Console.WriteLine(a.Length); } }
interface IParams7 { void MP(params int[] a); }
class Params7Impl : IParams7 { public void MP(params int[] a) { Console.WriteLine(a.Length); } }

static class Und7
{
    public static void F()
    {
        Action<int> a = __ => { };
        Func<int, int> b = _ => 1;
        void L(int __) { }
        try { a(1); } catch (Exception __) { }
        Console.WriteLine(b(1));
        L(2);
    }
}

class GenEnum7
{
    public void F(List<int> l)
    {
        IEnumerator<int> e = l.GetEnumerator();
        e.MoveNext();
    }
}

sealed class NotFmt7 { }
struct NotFmtStruct7 { }
class IntFmt7
{
    public void F()
    {
        var a = $"{new NotFmt7():000}";
        var b = $"{new NotFmtStruct7():X}";
        Console.WriteLine(a + b);
    }
}

class Req7
{
    public required string S { get; set; }
    [System.Diagnostics.CodeAnalysis.SetsRequiredMembers]
    public Req7(string s) { S = s; }
}
class Req8
{
    public required string S { get; set; }
    [System.Diagnostics.CodeAnalysis.SetsRequiredMembers]
    public Req8() { }
}

class Op7
{
    public bool F(object o) => o.GetType() == typeof(string) || typeof(int) == o.GetType();
}

struct Chk7 { public static Chk7 operator +(Chk7 a, Chk7 b) => a; }

class Pat7
{
    public int F(object o, string s, int? n)
    {
        var a = s is string ? 1 : 0;
        var b = o is not null ? 1 : 0;
        var c = n is int i ? i : 0;
        return a + b + c;
    }
}

class Sc7
{
    public void F(scoped Span<int> s, scoped ref int r) { r++; Console.WriteLine(s.Length); }
}

class Ovr7
{
    int F() { unchecked { Console.WriteLine(1); } return 1; }
    int G() { return unchecked(1 + 2); }
    int H(int x) => unchecked(x + 1);
}

class Caller7
{
    public void M([CallerArgumentExpression("x")] string expr = "") { Console.WriteLine(expr); }
}

class Dict7
{
    public void F(Dictionary<string, int> d, string k)
    {
        if (!d.ContainsKey(k)) d.Add(k, 1);
    }
}

class Dis7
{
    public void F()
    {
        // ReSharper disable once UnusedVariable
        var x = 1;
        Console.WriteLine(x);
        // ReSharper disable once UnusedVariable
        // ReSharper restore UnusedVariable
        Console.WriteLine(2);
    }
}

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NotNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
}

class Jb7
{
    [JetBrains.Annotations.NotNull]
    public string S { get; set; } = "";
    public void F([JetBrains.Annotations.NotNull] string s) { Console.WriteLine(s); }
}

#nullable enable
class C7a<T> where T : class { }
class C7b<T> where T : struct { }
class C7e<T> where T : Base7? { }
#nullable disable
class C7g<T> where T : notnull { }
class C7d<T> where T : class? { }
class C7f<T> where T : Base7? { }
#nullable enable

class RT7
{
    public int F(object o, string s)
    {
        if (s is string str) return str.Length;
        if (o is object ob) return ob.GetHashCode();
        if (o is not null) return 2;
        return 0;
    }
}

class Pure7
{
    public int M()
    {
        "abc".Trim();
        Math.Abs(1);
        return 1;
    }
}

class Inv7
{
    public int F(int? x) => x.Value;
}

class PF7
{
    private int _a;
    private static int _b;
    public void F()
    {
        _a = 1;
        Console.WriteLine(_a);
        _b = 2;
        Console.WriteLine(_b);
    }
}

class UF7
{
    private int _assignedOnly;
    private int _never;
    public void F() { _assignedOnly = 1; }
}
