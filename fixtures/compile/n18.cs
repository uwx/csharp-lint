#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;

class AsyncIt18
{
    public void Print() { ProduceAsync(); }
    public async IAsyncEnumerable<int> ProduceAsync()
    {
        await System.Threading.Tasks.Task.Yield();
        yield return 42;
    }
}

class Set18
{
    public bool F(HashSet<string> set) => set.Contains("value", StringComparer.OrdinalIgnoreCase);
    public bool G(HashSet<string> set) => set.Contains("value");
}

class Ct18
{
    public void Bar(CancellationToken methodToken)
    {
        LocalFunction(methodToken);
        void LocalFunction(CancellationToken localFuncToken)
        {
            Foo(methodToken);
        }
    }
    public void Foo(CancellationToken unused) { }
}

class Cast18
{
    public void Handle(object value)
    {
        if (value is Action<string>)
        {
            var action = (Action<int>)value;
            Console.WriteLine(action);
        }
    }
}

class B18<U> { }
class A18<T> : B18<A18<A18<T>>> { }

class Ro18 { private readonly int value; }
class Ro18b
{
    private readonly int value;
    public Ro18b() { }
}
