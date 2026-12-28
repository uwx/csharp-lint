#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Linq.Expressions;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class MustDisposeResourceAttribute : Attribute { }
}

class OutParam25
{
    void Foo(out string str) { str = "Hello world"; }
    public void Test() { string test; Foo(out test); }
}

class MemberInit25
{
    private readonly List<object> _contents = new List<object>();
    public MemberInit25(List<object> list)
    {
        _contents = list;
        Console.WriteLine(_contents.ToString());
    }
}

class FormatBraces25
{
    public string F() => string.Format("{0:x}}}", 42);
}

class ShiftZero25
{
    public void Test() { var value = 1 << 40; Console.WriteLine(value); }
}

struct Counter25
{
    public static Counter25 operator -(Counter25 left, Counter25 right) { return left; }
    public static Counter25 operator +(Counter25 left, Counter25 right) { return left; }
    public static Counter25 operator checked -(Counter25 left, Counter25 right) { return left; }
}

static class Utils25
{
    public static void Foo(this object c) { Console.WriteLine(c); }
}

class ExtStatic25
{
    public ExtStatic25(object obj) { Utils25.Foo(obj); }
}

class HasNative25 : IDisposable
{
    private IDisposable? _resource;
    public void Dispose() { _resource?.Dispose(); }
    public void Configure() { }
}

class DisposeTest25
{
    [JetBrains.Annotations.MustDisposeResource]
    public HasNative25 CreateAndConfigure()
    {
        var resource = new HasNative25();
        resource.Configure();
        return resource;
    }
    public void Test()
    {
        var resource = new HasNative25();
        Console.WriteLine(resource);
    }
}

static class QueryableHelpers25
{
    public static IEnumerable<T> WhereNotNull<T>(this IEnumerable<T> items) where T : class => items.Where(x => x != null);
}

class Queryable25
{
    public static Func<object, bool> NotNullCondition => x => x != null;
    public void Test(IQueryable<object> resources)
    {
        var notNullResources2 = resources.WhereNotNull();
        var notNullResources = resources.Select(NotNullCondition);
        Console.WriteLine(notNullResources2.Count() + notNullResources.Count());
    }
}

class MistakenType25
{
    public bool IsTheSameType(Type type, Type type2) { return type.IsInstanceOfType(type2); }
}

class BaseEvent25
{
    public virtual event EventHandler? MyEvent;
    public void Fire() => MyEvent?.Invoke(this, EventArgs.Empty);
    protected void Raise() { MyEvent?.Invoke(this, EventArgs.Empty); }
}
class DerivedEvent25 : BaseEvent25
{
    public override event EventHandler? MyEvent;
    public void SomeMethod()
    {
        var args = EventArgs.Empty;
        MyEvent?.Invoke(this, args);
    }
}

class DoubleCheck25
{
    private static DoubleCheck25? instance;
    private static readonly object padlock = new object();
    public static DoubleCheck25 Get()
    {
        if (instance == null)
        {
            lock (padlock)
            {
                if (instance == null)
                {
                    instance = new DoubleCheck25();
                }
            }
        }
        return instance;
    }
}
