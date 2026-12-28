// rules: CS0612 CS0618
using System;

namespace More28;

public class Legacy
{
    [Obsolete]
    public static void Old() { }

    [Obsolete("old")]
    public static int OldValue => 1;

    [Obsolete]
    public void Use()
    {
        Old();
        _ = OldValue;
    }

    [Obsolete]
    public int Field = OldValue;
}

public class Derived : Legacy
{
    public override string ToString()
    {
        Old();
        return "";
    }
}
