// rules: CA1047
using System;

namespace More114;

public sealed class Sealed
{
    protected int A; //~ CA1047
    protected void M() { } //~ CA1047
}
