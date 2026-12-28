// rules: AsyncVoidMethod
using System;
using System.Threading.Tasks;

namespace More24;

public static class AsyncVoid
{
    public static async void Good() //~ AsyncVoidMethod
    {
        await Task.Yield();
    }

    public static async void Event(object sender, EventArgs e)
    {
        await Task.Yield();
    }

    public static async void Group() //~ AsyncVoidMethod
    {
        await Task.Yield();
    }

    public static void Use()
    {
        Action a = Group;
        a();
    }

    public static void Call()
    {
        Good();
    }
}

public interface IWorker
{
    void Work();
}

public class Worker : IWorker
{
    public async void Work() //~ AsyncVoidMethod
    {
        await Task.Yield();
    }
}

public class Base
{
    public virtual async void V() //~ AsyncVoidMethod
    {
        await Task.Yield();
    }
}

public class Derived : Base
{
    public override async void V() //~ AsyncVoidMethod
    {
        await Task.Yield();
    }
}
