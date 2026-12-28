// rules: ByRefArgumentIsVolatileField
using System;

namespace More115;

public class V
{
    private volatile int _value;
    public static void Update(out int x) { x = 0; }
    public void Test()
    {
        Update(out _value); //~ ByRefArgumentIsVolatileField
    }
}
