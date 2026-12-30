// rules: UsageOfDefaultStructEquality
using System;

namespace More99;

public struct S
{
    public int A;
    public bool Eq(S other) => global::System.Collections.Generic.EqualityComparer<S>.Default.Equals(this, other);
    public int H() => GetHashCode();
}
