// rules: UsageOfDefaultStructEquality
using System;

namespace More99;

public struct S
{
    public int A;
    public bool Eq(S other) => this.Equals(other); //~ UsageOfDefaultStructEquality
    public int H() => GetHashCode();
}
