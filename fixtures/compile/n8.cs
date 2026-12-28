#nullable enable
using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;

class AsyncIter8
{
    private async IAsyncEnumerable<int> Gen()
    {
        await Task.Yield();
        yield return 1;
    }
    public async Task F()
    {
        var e = Gen();
        await Task.Delay(1);
        await foreach (var x in Gen()) Console.WriteLine(x);
        Console.WriteLine(e);
    }
}

class IterNever8
{
    private IEnumerable<int> F()
    {
        while (true) yield return 1;
    }
    private async IAsyncEnumerable<int> G()
    {
        while (true)
        {
            await Task.Yield();
            yield return 1;
        }
    }
    public void Use() { foreach (var x in F()) Console.WriteLine(x); }
}

class FnNever8
{
    public void F() { while (true) { } }
    public void G() { for (;;) { } }
    public int H() { while (true) { } }
    public void I() { throw new Exception(); }
}

class PolyEvent8
{
    public virtual event EventHandler? Changed;
    public void OnChanged() { Changed?.Invoke(this, EventArgs.Empty); }
}
class DerEvent8 : PolyEvent8
{
    public override event EventHandler? Changed;
}

interface IAmbigA8 { void M(); }
interface IAmbigB8 { void M(); }
interface IAmbigC8 : IAmbigA8, IAmbigB8 { }

class Pf8
{
    private int _onlyM;
    private int _initOnly = 5;
    public Pf8() { _onlyM = 1; }
    public void F() { Console.WriteLine(_onlyM + _initOnly); }
    public void G() { }
}

class Dup8
{
    public int F(int x)
    {
        Console.WriteLine(x);
        Console.WriteLine(x);
        Console.WriteLine(x);
        if (x > 0)
        {
            x++;
        }
        if (x > 0)
        {
            x++;
        }
        return x;
    }
}

class Dis8
{
    public void F()
    {
        // ReSharper disable once UnusedVariable
        Console.WriteLine(1);
        // ReSharper disable UnusedVariable
        Console.WriteLine(2);
        // ReSharper restore UnusedVariable
        int used = 3;
        Console.WriteLine(used);
    }
}

class Dict8
{
    public int F(Dictionary<string, int> d, string k)
    {
        if (!d.ContainsKey(k))
        {
            d.Add(k, 1);
        }
        if (d.ContainsKey(k)) return 0;
        d.Add(k, 2);
        if (!d.ContainsKey(k)) d[k] = 3;
        return d[k];
    }
}

interface IDef8
{
    int P => 1;
    void M() { }
}
class CDef8 : IDef8
{
    public int P => 2;
    public void M() { }
}

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NotNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
}

class Jb8
{
    [JetBrains.Annotations.NotNull]
    private string _f = "";
    [return: JetBrains.Annotations.NotNull]
    public string M() => _f;
    public void F([JetBrains.Annotations.NotNull] string s, [JetBrains.Annotations.CanBeNull] string? n)
    {
        Console.WriteLine(_f + s + n);
    }
    [JetBrains.Annotations.NotNull]
    public string P { get; set; } = "";
}

class MultiNull8
{
    [return: System.Diagnostics.CodeAnalysis.NotNull, System.Diagnostics.CodeAnalysis.MaybeNull]
    public string? F() => null;
    public void G([System.Diagnostics.CodeAnalysis.AllowNull, System.Diagnostics.CodeAnalysis.DisallowNull] string s) { Console.WriteLine(s); }
}

class NullConflict8
{
    [JetBrains.Annotations.NotNull]
    public string? S { get; set; }
    public void F([JetBrains.Annotations.NotNull] string? s) { Console.WriteLine(s); }
}

class Caller8
{
    public void M(int x, [CallerArgumentExpression("x")] string expr = "") { Console.WriteLine(expr + x); }
    public void N(int y, [CallerArgumentExpression("y")] string e = "zzz") { Console.WriteLine(e + y); }
    public void O(int z, [CallerArgumentExpression("z")] string? e = null) { Console.WriteLine(e + z); }
}

class Meaning8
{
    public void F(int x = default) { Console.WriteLine(x); }
    public void G(CancellationToken ct = default) { Console.WriteLine(ct); }
    public void H(string s = null) { Console.WriteLine(s); }
    public void I(int x = 0) { Console.WriteLine(x); }
}

class Hex8
{
    public string A() => "\x123";
    public string B() => "\x1G";
    public string C() => "\xAB";
    public string D() => "\u1234";
}
