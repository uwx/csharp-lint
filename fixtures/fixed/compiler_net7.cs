// rules: CS9208
using System;
public class Coll
{
    public void M()
    {
        Span<int> a = [1, 2];
        Console.WriteLine(a.Length);
    }
}
