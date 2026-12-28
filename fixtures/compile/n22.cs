#nullable enable
using System;
using System.Collections.Generic;

class LockOrder22
{
    private List<string> _resource1 = new();
    private List<string> _resource2 = new();
    public void PublicApi01()
    {
        lock (_resource1)
        lock (_resource2)
        {
            _resource1.Add("");
        }
    }
    public void PublicApi02()
    {
        lock (_resource2)
        {
            HelperMethod02();
        }
    }
    private void HelperMethod02()
    {
        lock (_resource1)
        {
            _resource1.Add("");
        }
    }
}

class SyncField22
{
    private readonly List<object> _resources = new();
    private readonly object _lockObject = new object();
    public void AddResource(object resource)
    {
        lock (_lockObject) _resources.Add(resource);
    }
    public void RemoveResource(object resource)
    {
        if (_resources.Contains(resource)) _resources.Remove(resource);
    }
}

class DclRead22
{
    private static volatile DclRead22 _instance = null!;
    private static readonly object Padlock = new object();
    public static DclRead22 GetValue()
    {
        if (_instance != null) return _instance;
        lock (Padlock)
        {
            if (_instance != null) return _instance;
            _instance = new DclRead22();
            _instance.Init();
        }
        return _instance;
    }
    private void Init() { }
}

class DclWrite22
{
    private static DclWrite22 instance = null!;
    private static readonly object padlock = new object();
    public static DclWrite22 Get()
    {
        if (instance == null)
        {
            lock (padlock)
            {
                if (instance == null)
                {
                    instance = new DclWrite22();
                }
            }
        }
        return instance;
    }
}

class Format22
{
    public void Test(int i)
    {
        var str = string.Format("Result: {0}", i.ToString("N"));
        Console.WriteLine(str);
    }
}

class Overload22
{
    private void Foo(int value) { Foo(value, 0); }
    private void Foo(int value, int count = 0) { Console.WriteLine(value + count); }
}

class ObjPat22
{
    public void F(string flag)
    {
        if (flag is { } name1) Console.WriteLine(name1);
    }
}
