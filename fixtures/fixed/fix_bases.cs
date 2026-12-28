// rules: CA1019 SuggestBaseTypeForParameter SuggestBaseTypeForParameterInConstructor MoreSpecificForeachVariableTypeAvailable
using System;
using System.Collections.Generic;

namespace Bases;

public class UrlAttribute : Attribute
{
    public UrlAttribute(string url) { Url = url;  }

    public string Url { get; }
}

public class PortAttribute : Attribute
{
    public PortAttribute(int port) { }
    public int Port { get; } = 80;
}

public class NamedAttribute : Attribute
{
    public NamedAttribute(string name)
    {
        Name = name;
        Console.WriteLine(name);
    }

    public string Name { get; }
}

public class MixedAttribute : Attribute
{
    public MixedAttribute(string url, int port)
    {
        Port = port;
        Url = url;
        Console.WriteLine(url + port);
    }

    public string Url { get; }

    public int Port { get; }
}

public class ExistingAttribute : Attribute
{
    public ExistingAttribute(string url) { }
    public string URL { get; set; } = "";
}

public static class Uses
{
    private static void Count(System.Collections.ICollection list)
    {
        Console.WriteLine(list.Count);
    }

    private static void ReadOnly(IReadOnlyList<string> list)
    {
        foreach (var s in list) Console.WriteLine(s);
    }

    private static void Fully(System.Collections.ICollection list)
    {
        Console.WriteLine(list.Count);
    }

    private static void Maybe(System.Collections.ICollection? list)
    {
        if (list != null) Console.WriteLine(list.Count);
    }

    private static void Array(Array values)
    {
        Console.WriteLine(values.Length);
    }

    private static void ArrayRead(IReadOnlyList<int> values)
    {
        Console.WriteLine(values[0]);
    }

    public static void Public(List<int> list)
    {
        Console.WriteLine(list.Count);
    }

    public class Worker
    {
        private readonly List<string> items;
        public Worker(List<string> items)
        {
            this.items = items;
            Console.WriteLine(items.Count);
        }
    }
}

public class Animal { }
public class Dog : Animal { }
public class Cat : Animal { }

public static class Walks
{
    public static void Walk(IEnumerable<Animal> animals)
    {
        foreach (Animal animal in animals)
        {
            Console.WriteLine(animal);
        }

        foreach (Dog dog in new List<Dog>())
        {
            Console.WriteLine(dog);
        }

        foreach (Dog? maybe in new List<Dog?>())
        {
            Console.WriteLine(maybe);
        }

        foreach (var item in new List<Dog>())
        {
            Console.WriteLine(item);
        }
    }
}
