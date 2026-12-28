#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;

class Coalesce23
{
    public void Foo(string? input) { Console.WriteLine($"The input is {(input != null ? input : "empty")}"); }
    public string Bar(string? input) => input != null ? input : "empty";
    public string Baz(string? input) => input == null ? "empty" : input;
    public int Qux(int? n) => n is int i ? i : 0;
    public int Qux2(int? n) { var c = n is int i ? i : 0; return c; }
}

class Closure23
{
    private delegate void MethodDelegate(string message);
    public void Main()
    {
        MethodDelegate mymethod = message => { Console.WriteLine(message); };
        mymethod("test");
        MethodDelegate anon = delegate(string m) { Console.WriteLine(m); };
        anon("x");
    }
}

class SwitchPat23
{
    public void F(object obj)
    {
        switch (obj)
        {
            case int x when ((int)obj) > 0:
                Console.WriteLine((int)obj);
                break;
        }
    }
}

class UnsignedShift23
{
    public void F(int headerValue)
    {
        var shifted = (int)((uint)headerValue >> 1);
        Console.WriteLine(shifted);
    }
}

public record Record23 { public int Value { get; init; } public string Name { get; init; } = ""; }
class WithInit23
{
    public void F()
    {
        var item = new Record23() with { Value = 42, Name = "test" };
        Console.WriteLine(item);
    }
}

class JoinNull23
{
    private string myVariable = "";
    public void SetValue(string newValue)
    {
        if (newValue == null) { throw new ArgumentNullException(nameof(newValue)); }
        myVariable = newValue;
    }
}

class OfType23
{
    public void Sample(object[] objects)
    {
        var x = objects.Where(a => a is List<string?>).Cast<List<string>>();
        Console.WriteLine(x);
    }
}

class TupleCopy23
{
    public void F()
    {
        var source = (A: 1, B: true, C: "abc");
        var updated = (A: source.A, B: false, C: source.C);
        Console.WriteLine(updated);
    }
}
