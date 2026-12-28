// rules: UnusedAnonymousMethodSignature
using System;
public static class Uses
{
    public static void M()
    {
        var f = delegate(int a) { Console.WriteLine(); }; //~ UnusedAnonymousMethodSignature
        Action<int> g = delegate(int a) { Console.WriteLine(); }; //~ UnusedAnonymousMethodSignature
        Delegate h = delegate(int a) { Console.WriteLine(); }; //~ UnusedAnonymousMethodSignature
        f(1); g(1); h.DynamicInvoke(1);
    }
}
