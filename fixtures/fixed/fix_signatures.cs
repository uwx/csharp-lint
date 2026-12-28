// rules: UnusedAnonymousMethodSignature
using System;
public static class Uses
{
    public static void M()
    {
        var f = delegate(int a) { Console.WriteLine(); };
        Action<int> g = delegate { Console.WriteLine(); };
        Delegate h = delegate(int a) { Console.WriteLine(); };
        f(1); g(1); h.DynamicInvoke(1);
    }
}
