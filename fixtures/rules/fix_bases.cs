// rules: CA1019 SuggestBaseTypeForParameter SuggestBaseTypeForParameterInConstructor MoreSpecificForeachVariableTypeAvailable
using System;
using System.Collections.Generic;

namespace Bases;

public class UrlAttribute : Attribute
{
    public UrlAttribute(string url) { } //~ CA1019
}

public class PortAttribute : Attribute
{
    public PortAttribute(int port) { }
    public int Port { get; } = 80;
}

public class NamedAttribute : Attribute
{
    public NamedAttribute(string name) //~ CA1019
    {
        Console.WriteLine(name);
    }
}

public class MixedAttribute : Attribute
{
    public MixedAttribute(string url, int port) //~ CA1019
    {
        Console.WriteLine(url + port);
    }
}

public class ExistingAttribute : Attribute
{
    public ExistingAttribute(string url) { }
    public string URL { get; set; } = ""; //~ CA1019
}

public static class Uses
{
    private static void Count(List<int> list) //~ SuggestBaseTypeForParameter
    {
        Console.WriteLine(list.Count);
    }

    private static void ReadOnly(IReadOnlyList<string> list)
    {
        foreach (var s in list) Console.WriteLine(s);
    }

    private static void Fully(System.Collections.Generic.List<int> list) //~ SuggestBaseTypeForParameter
    {
        Console.WriteLine(list.Count);
    }

    private static void Maybe(List<int>? list) //~ SuggestBaseTypeForParameter
    {
        if (list != null) Console.WriteLine(list.Count);
    }

    private static void Array(int[] values) //~ SuggestBaseTypeForParameter
    {
        Console.WriteLine(values.Length);
    }

    private static void ArrayRead(int[] values) //~ SuggestBaseTypeForParameter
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

        foreach (Animal? maybe in new List<Dog?>()) //~ MoreSpecificForeachVariableTypeAvailable
        {
            Console.WriteLine(maybe);
        }

        foreach (var item in new List<Dog>())
        {
            Console.WriteLine(item);
        }
    }
}
