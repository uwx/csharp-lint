// rules: CA1066
using System;
using System.Collections.Generic;

public struct Dt : IDisposable //~ CA1066
{
    public int A;
    public bool Equals(Dt other) => false;
    public override bool Equals(object? obj) => obj is Dt d && Equals(d);
    public override int GetHashCode() => A;
    public void Dispose() { }
}

public struct Generic<T> //~ CA1066
{
    public T Value;
    public override bool Equals(object? obj) => obj is Generic<T> g && EqualityComparer<T>.Default.Equals(Value, g.Value);
    public override int GetHashCode() => Value?.GetHashCode() ?? 0;
}

public struct Primary(int a) //~ CA1066
{
    public int A => a;
    public override bool Equals(object? obj) => obj is Primary p && p.A == a;
    public override int GetHashCode() => a;
}
