// rules: CS0659 CS0660 CS0661
#nullable enable
using System;

namespace More7;

public struct Pair
{
    public int A;
    public int B;
    public static bool operator ==(Pair x, Pair y) => x.A == y.A && x.B == y.B;
    public static bool operator !=(Pair x, Pair y) => !(x == y);

    public override bool Equals(object? obj) => obj is Pair other && this == other;

    public override int GetHashCode() { unchecked { var h = 17; h = h * 31 + A.GetHashCode(); h = h * 31 + B.GetHashCode(); return h; } }
}

public class ExistingEquals
{
    public int A;
    public override bool Equals(object? obj) => obj is ExistingEquals o && o.A == A;

    public override int GetHashCode() { unchecked { var h = 17; h = h * 31 + A.GetHashCode(); return h; } }
}

public class WithProps
{
    public int P { get; set; }
    public static bool operator ==(WithProps? x, WithProps? y) => ReferenceEquals(x, y);
    public static bool operator !=(WithProps? x, WithProps? y) => !(x == y);

    public override bool Equals(object? obj) => obj is WithProps other && this == other;

    public override int GetHashCode() => 0;
}

public class Generic<T>
{
    public T? Value;
    public static bool operator ==(Generic<T>? x, Generic<T>? y) => ReferenceEquals(x, y);
    public static bool operator !=(Generic<T>? x, Generic<T>? y) => !(x == y);

    public override bool Equals(object? obj) => obj is Generic<T> other && this == other;

    public override int GetHashCode() { unchecked { var h = 17; h = h * 31 + (Value is null ? 0 : Value.GetHashCode()); return h; } }
}
