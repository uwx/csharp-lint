// rules: IDE0070 CanUseHashCodeCombine
using System;

namespace More32;

public class Hashes
{
    private readonly int _a;
    private readonly int _b;

    public int Tuple() => HashCode.Combine(_a, _b);
    public int TupleNamed() => (x: _a, y: _b).GetHashCode();

    public override int GetHashCode()
    {
        return HashCode.Combine(_a, _b);
    }
}
