#nullable enable
using System;
using System.Collections;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Threading.Tasks;

class Semi19
{
    public class Inner19 { };
}

class Arr19
{
    private readonly string[,] _items = new string[,] { { "" }, { "" } };
    public int[] F() => new int[] { 1, 2 };
    public void G()
    {
        int[] a = { 1, 2 };
        Console.WriteLine(a.Length + _items.Length);
    }
}

class Coll19
{
    public object Create() => new ArrayList { 1, { 2 } };
}

class Spread19
{
    public int[] F() => [.. new int[0]];
}

class Del19
{
    private void Log() { }
    public void M() { new Action(Log)(); }
    public void N() { ((Action)Log)(); }
}

class Acc19
{
    public string Name { get => field; set => field = value ?? throw new ArgumentNullException(nameof(value)); }
}

class OptRef19
{
    public void Add([Optional] ref object template) { template = new object(); }
}

class Sup19
{
    public bool F(string? value)
    {
        if (value! is string) return true;
        return false;
    }
}
