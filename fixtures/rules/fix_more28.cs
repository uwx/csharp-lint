// rules: CS0612 CS0618
using System;

namespace More28;

public class Legacy
{
    [Obsolete]
    public static void Old() { }

    [Obsolete("old")]
    public static int OldValue => 1;

    public void Use()
    {
        Old(); //~ CS0612
        _ = OldValue; //~ CS0618
    }

    public int Field = OldValue; //~ CS0618
}

public class Derived : Legacy
{
    public override string ToString()
    {
        Old(); //~ CS0612
        return "";
    }
}
