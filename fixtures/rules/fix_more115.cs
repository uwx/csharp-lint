// rules: ByRefArgumentIsVolatileField
using System;

namespace More115;

public class V
{
    private volatile int _value;
    public static void Update(ref int x) { }
    public void Test()
    {
        Update(ref _value); //~ ByRefArgumentIsVolatileField
    }
}
