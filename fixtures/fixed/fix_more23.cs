// rules: CA1036
#nullable enable
using System;

namespace More23;

public class Cmp : IComparable<Cmp>
{
    public int CompareTo(Cmp? other) => 0;
    public static bool operator <(Cmp a, Cmp b) => true;
    public static bool operator >(Cmp a, Cmp b) => true;

    public override bool Equals(object? obj) => obj is Cmp other && CompareTo(other) == 0;

    public override int GetHashCode() => 0;

    public static bool operator ==(Cmp left, Cmp right) => left.CompareTo(right) == 0;

    public static bool operator !=(Cmp left, Cmp right) => left.CompareTo(right) != 0;

    public static bool operator <=(Cmp left, Cmp right) => left.CompareTo(right) <= 0;

    public static bool operator >=(Cmp left, Cmp right) => left.CompareTo(right) >= 0;
}

public struct SCmp : IComparable<SCmp>
{
    public int CompareTo(SCmp other) => 0;

    public override bool Equals(object? obj) => obj is SCmp other && CompareTo(other) == 0;

    public override int GetHashCode() => 0;

    public static bool operator ==(SCmp left, SCmp right) => left.CompareTo(right) == 0;

    public static bool operator !=(SCmp left, SCmp right) => left.CompareTo(right) != 0;

    public static bool operator <(SCmp left, SCmp right) => left.CompareTo(right) < 0;

    public static bool operator >(SCmp left, SCmp right) => left.CompareTo(right) > 0;

    public static bool operator <=(SCmp left, SCmp right) => left.CompareTo(right) <= 0;

    public static bool operator >=(SCmp left, SCmp right) => left.CompareTo(right) >= 0;
}

public class Explicit : IComparable<Explicit>
{
    int IComparable<Explicit>.CompareTo(Explicit? other) => 0;
}
