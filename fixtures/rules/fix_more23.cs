// rules: CA1036
#nullable enable
using System;

namespace More23;

public class Cmp : IComparable<Cmp> //~ CA1036
{
    public int CompareTo(Cmp? other) => 0;
    public static bool operator <(Cmp a, Cmp b) => true;
    public static bool operator >(Cmp a, Cmp b) => true;
}

public struct SCmp : IComparable<SCmp> //~ CA1036
{
    public int CompareTo(SCmp other) => 0;
}

public class Explicit : IComparable<Explicit> //~ CA1036
{
    int IComparable<Explicit>.CompareTo(Explicit? other) => 0;
}
