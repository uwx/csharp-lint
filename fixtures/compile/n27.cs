#nullable enable
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using JetBrains.Annotations;

[MustDisposeResource]
public class HasNative27 : IDisposable
{
    private IDisposable? _resource;
    public void Dispose() { _resource?.Dispose(); }
    public void Configure() { }
}

public class TestDispose27
{
    public void Test()
    {
        var resource = new HasNative27();
        Console.WriteLine(resource);
    }
    public HasNative27 CreateAndConfigure()
    {
        var resource = new HasNative27();
        resource.Configure();
        return resource;
    }
    public HasNative27 Resource => new HasNative27();
}

class MistakenGetType27
{
    public bool IsOfType(Type type, object value) { return type.IsInstanceOfType(value.GetType()); }
}

class Duplicated27
{
    public string CheckResult(bool result)
    {
        if (result) { Console.WriteLine("Checking result"); return "OK"; }
        Console.WriteLine("Checking result");
        return "OK";
    }
}

class Container27 { public Dictionary<int, string>? Map { get; set; } }
class MissingComma27
{
    public void F()
    {
        var container = new Container27 { Map = new Dictionary<int, string> { [0] = "zero", [1] = "one" } };
        Console.WriteLine(container);
    }
}

public interface IHasCount27 { int Count { get; set; } }
public class Example27<T> where T : IHasCount27
{
    private readonly T value = default!;
    public void Set() { value.Count = 1; }
}

public class C27
{
    public MyStruct27? Value { get; set; }
    public void M() { Console.WriteLine(Value!.Value.Count); }
}
public struct MyStruct27 { public int Count; }

class DataHolder27 : MarshalByRefObject { public int Value; }
class Addr27
{
    void Update(ref int x) { x++; }
    public void Test(DataHolder27 holder) { Update(ref holder.Value); }
}

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class MustDisposeResourceAttribute : Attribute { }
}
