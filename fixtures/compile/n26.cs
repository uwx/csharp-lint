#nullable enable
using System;
using System.Collections.Generic;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NonNegativeValueAttribute : Attribute { }
}

class DoubleWrite26
{
    private static DoubleWrite26 instance;
    private static readonly object padlock = new object();
    public static DoubleWrite26 Get()
    {
        if (instance == null)
        {
            lock (padlock)
            {
                if (instance == null)
                {
                    instance = new DoubleWrite26();
                }
            }
        }
        return instance;
    }
}

class Negative26
{
    void TestSwitch([JetBrains.Annotations.NonNegativeValue] int input)
    {
        int newValue;
        switch (input)
        {
            case 0: newValue = 1; break;
            case -1: newValue = 0; break;
            default: newValue = input; break;
        }
        Console.WriteLine(newValue);
    }
}

interface IPage26 { }
class Post26 { }
class Conv26
{
    void Test(object page)
    {
        if (page is IPage26 and Post26) Console.WriteLine("Valid page");
    }
}

class ConvEq26
{
    void Test(Span<int> sp)
    {
        Console.WriteLine(sp.Length);
    }
}
