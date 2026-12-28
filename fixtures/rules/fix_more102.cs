// rules: ValueParameterNotUsed
using System;

namespace More102;

public static class Ev
{
    public static event Action E { add { } remove { } } //~ ValueParameterNotUsed
}
