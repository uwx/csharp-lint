// rules: CS1591 CA1517 CA1815 PrivateFieldCanBeConvertedToLocalVariable VariableHidesOuterVariable LocalVariableHidesMember MemberHidesStaticFromOuterClass
using System;
using System.Collections.Generic;

namespace More;

/// <summary>An API.</summary>
public class Api
{
    public int Field;
    public int Prop { get; set; }
    public void Method(int x) { }
    protected int Prot;
    public const int Constant = 1;
    public event EventHandler? Changed;
}

public class Inline { public int A, B; }

public struct Point : IEquatable<Point>
{
    public int X;
    public bool Equals(Point other) => X == other.X;
    public override int GetHashCode() => X;
    public override bool Equals(object? obj) => obj is Point other && Equals(other);

    public static bool operator ==(Point left, Point right) => left.Equals(right);
    public static bool operator !=(Point left, Point right) => !left.Equals(right);
}

public struct Lazy
{
    public int Y;
}

public class Worker
{
    public Worker(int start)
    {
        int count = default;
        count = start;
        Console.WriteLine(count);
    }

    public int Next() => 0;
}

public class TwiceVal
{
    private int value;
    public TwiceVal() { value = 1; }
    public int Get() => value;
    public int Twice() => value * 2;
}

public class ThisOne
{
    public ThisOne() { int value = default; value = 1; Console.WriteLine(value); }
    public int Get() => 0;
}

public class Uses
{
    private int count;
    private static int Sum(ReadOnlySpan<int> data, ReadOnlyMemory<byte> bytes)
    {
        int total = 0;
        foreach (var x in data) total += x;
        data.CopyTo(new int[4]);
        total += bytes.Length;
        return total + data[1];
    }

    public static void Hiding()
    {
        int a = 1;
        Action f = () => { int a2 = 2; Console.WriteLine(a2); };
        f();
        Console.WriteLine(a);
    }

    public int Dup(int value)
    {
        int value2 = value + 1;
        return value2;
    }

    private void Write(string s)
    {
        int count2 = s.Length;
        Console.WriteLine(count2);
    }
}

public class Outer
{
    public static int Count() => 1;
    private class Inner
    {
        private int Count2() => 2;
        public int Run() => Count2();
    }
}
