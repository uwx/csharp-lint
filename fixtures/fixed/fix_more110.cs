// rules: CA2226
using System;

namespace More110;

public struct S
{
    public int A;
    public static bool operator ==(S a, S b) => a.A == b.A;
    public static bool operator !=(S a, S b) => !(a == b);
    public override bool Equals(object? o) => o is S s && this == s;
    public override int GetHashCode() => A;
}
