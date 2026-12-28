#nullable enable
using System;

class Arr12
{
    public void F()
    {
        int[] a = new int[2] { 1, 2 };
        int[] b = new int[] { 1, 2 };
        Console.WriteLine(a.Length + b.Length);
    }
}

class Spread12
{
    public int[] F(int[] a) => [.. a];
}

class Str12
{
    public string A() => "a\"b";
    public string B() => "line1\nline2";
    public string C() => "line1\nline2\nline3";
    public string D() => @"line1
line2";
}

class Ov12
{
    public void M(int a) { Console.WriteLine(a); }
    public void M(int a, int b = 0) { Console.WriteLine(a + b); }
}

struct Ro12
{
    public readonly int X;
    public Ro12(int x) { X = x; }
    public readonly int F() => X;
}

readonly struct Ro12b
{
    public readonly int X;
    public Ro12b(int x) { X = x; }
    public readonly int F() => X;
}

struct Ro12c
{
    public int X;
    public int F() => X;
}

interface IVar12<T> { T Get(); }
delegate T DVar12<T>();

class P12
{
    private int _x;
    public int X { get { return _x; } set { _x = value; } }
    public int Y { get => _x; }
}

record R12(int A, int B);
class Copy12
{
    public struct S12
    {
        public int A;
        public int B;
    }
    public R12 F(R12 r) => new R12(r.A, r.B + 1);
    public R12 G(R12 r) => new R12(r.A + 1, r.B);
    public S12 H(S12 s) => new S12 { A = s.A + 1, B = s.B };
    public void Anon()
    {
        var a = new { X = 1, Y = 2 };
        var b = new { X = a.X + 1, Y = a.Y };
        Console.WriteLine(b);
    }
}

class Dcl12
{
    private object? _inst;
    private readonly object _lock = new();
    public object Get()
    {
        if (_inst == null)
        {
            lock (_lock)
            {
                if (_inst == null) _inst = new object();
            }
        }
        return _inst;
    }
}
