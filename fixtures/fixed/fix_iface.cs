// rules: IDE0048 MemberHidesInterfaceMemberWithDefaultImplementation
using System;
using System.Collections.Generic;

namespace Iface;

public interface IGreeter
{
    string Name => "default";
    void Hello() => Console.WriteLine("hello");
}

public class Greeter : IGreeter
{
    public string Name => "mine";
    public void Hello() => Console.WriteLine(Name);
    public string Run() => Name;
}

public class ProtectedGreeter : IGreeter
{
    public void Hello() => Console.WriteLine();
}

public class NoModifier : IGreeter
{
    public void Hello() => Console.WriteLine();
}

public class Fine : IGreeter
{
    public void Hello() => Console.WriteLine();
}

public static class Maths
{
    public static int Calc(int a, int b, int c) => a + b * c + (a + b) + c * (a + b);
    public static bool Cmp(int a, int b) => a + b == 2 && a * b != 3;
}
