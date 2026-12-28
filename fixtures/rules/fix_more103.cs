// rules: CS1062 CS1064
using System;
using System.Collections;

namespace More103;

public class Old : IEnumerable
{
    [Obsolete] public void Add(int a) { }
    [Obsolete("Use the other one")] public void Add(string a) { }
    public void Add(char a) { }
    public IEnumerator GetEnumerator() => null!;
}

public static class Use
{
    public static void F()
    {
        _ = new Old { 1, "a", 'c' }; //~ CS1062 CS1064
    }
}
