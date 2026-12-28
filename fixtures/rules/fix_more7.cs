// rules: CS0659 CS0660 CS0661
#nullable enable
using System;

namespace More7;

public struct Pair //~ CS0660 CS0661
{
    public int A;
    public int B;
    public static bool operator ==(Pair x, Pair y) => x.A == y.A && x.B == y.B;
    public static bool operator !=(Pair x, Pair y) => !(x == y);
}

public class ExistingEquals //~ CS0659
{
    public int A;
    public override bool Equals(object? obj) => obj is ExistingEquals o && o.A == A;
}

public class WithProps //~ CS0660 CS0661
{
    public int P { get; set; }
    public static bool operator ==(WithProps? x, WithProps? y) => ReferenceEquals(x, y);
    public static bool operator !=(WithProps? x, WithProps? y) => !(x == y);
}

public class Generic<T> //~ CS0660 CS0661
{
    public T? Value;
    public static bool operator ==(Generic<T>? x, Generic<T>? y) => ReferenceEquals(x, y);
    public static bool operator !=(Generic<T>? x, Generic<T>? y) => !(x == y);
}
