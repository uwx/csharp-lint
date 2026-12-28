// rules: IDE0070 CanUseHashCodeCombine
using System;

namespace More32;

public class Hashes
{
    private readonly int _a;
    private readonly int _b;

    public int Tuple() => (_a, _b).GetHashCode(); //~ CanUseHashCodeCombine
    public int TupleNamed() => (x: _a, y: _b).GetHashCode(); //~ CanUseHashCodeCombine

    public override int GetHashCode() //~ IDE0070
    {
        var hash = 17;
        hash = hash * 31 + _a.GetHashCode();
        hash = hash * 31 + _b.GetHashCode();
        return hash;
    }
}
