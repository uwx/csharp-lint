// rules: CA1066
using System;
using System.Collections.Generic;

public struct Dt : IDisposable, System.IEquatable<Dt>
{
    public int A;
    public bool Equals(Dt other) => false;
    public override bool Equals(object? obj) => obj is Dt d && Equals(d);
    public override int GetHashCode() => A;
    public void Dispose() { }
}

public struct Generic<T> : System.IEquatable<Generic<T>>
{
    public T Value;
    public override bool Equals(object? obj) => obj is Generic<T> g && EqualityComparer<T>.Default.Equals(Value, g.Value);
    public override int GetHashCode() => Value?.GetHashCode() ?? 0;

    public bool Equals(Generic<T> other) => Equals((object)other);
}

public struct Primary(int a) : System.IEquatable<Primary>
{
    public int A => a;
    public override bool Equals(object? obj) => obj is Primary p && p.A == a;
    public override int GetHashCode() => a;

    public bool Equals(Primary other) => Equals((object)other);
}
