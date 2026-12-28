#nullable enable
using System;
using System.Collections.Generic;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.Parameter | AttributeTargets.Field | AttributeTargets.Property)]
    public sealed class RequireStaticDelegateAttribute : Attribute { }
}

class PatAlways16
{
    public void Test(string str)
    {
        switch (str)
        {
            case string myStr:
                Console.WriteLine(myStr);
                break;
        }
    }
}

class PatRedundant16
{
    public bool F(int value) => value is not 0 or -1;
}

class PatTypeCheck16
{
    public void F(object value)
    {
        switch (value)
        {
            case object _:
                Console.WriteLine(value);
                break;
        }
    }
}

class Suppress16
{
    public bool F(object? value) => value! is string;
}

class AllUnder16
{
    public void F()
    {
        Action<string> greet = _ => { Console.WriteLine("Hello " + _); };
        greet("x");
    }
}

class StaticDel16
{
    private readonly Dictionary<string, int> _cache = new();
    public int GetData(string key, [JetBrains.Annotations.RequireStaticDelegate] Func<string, int> calculator)
    {
        if (!_cache.TryGetValue(key, out var value)) value = _cache[key] = calculator(key);
        return value;
    }
    public void Test()
    {
        var cache = new StaticDel16();
        var key = "abc";
        var a = cache.GetData(key, calculator: x => key.Length);
        Console.WriteLine(a);
    }
}

class PF16
{
    private int _index;
    public PF16(string name)
    {
        _index = name.LastIndexOf('.');
        Console.WriteLine(_index);
    }
    public void Other() { }
}

class MDV16
{
    public void M([System.Runtime.InteropServices.DefaultParameterValue("text")] string value) { Console.WriteLine(value); }
    public void N([System.Runtime.InteropServices.Optional, System.Runtime.InteropServices.DefaultParameterValue("text")] string value) { Console.WriteLine(value); }
}

class CastInv16
{
    public double F(double? x) => (double)x;
    public double G(double? x)
    {
        if (x != null) return (double)x;
        return 0;
    }
}

class CheckedOvf16
{
    private int value = checked(Convert.ToInt32("123"));
    public int F() => checked(Convert.ToInt32("123"));
    public void G()
    {
        checked
        {
            Console.WriteLine("x");
        }
    }
}

ref struct R16 { }
class Scoped16
{
    public static void M(scoped R16 value) { }
}

class CB16<T> where T : IDisposable, ICloneable? { }
