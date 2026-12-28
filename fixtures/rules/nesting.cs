// rules: InvertIf
using System;

class Nesting
{
    static void LastInMethod(object o, int n)
    {
        if (o != null) //~ InvertIf
        {
            Console.WriteLine(o);
            Console.WriteLine(n);
        }
    }

    static void InLoop(int[] items, double limit)
    {
        foreach (var i in items)
        {
            if (i < limit) //~ InvertIf
            {
                Console.WriteLine(i);
                Console.WriteLine(limit);
            }
        }
    }

    static int BeforeReturn(string s, int n)
    {
        if (n > 3 && s != null) //~ InvertIf
        {
            n += s.Length;
            Console.WriteLine(n);
        }
        return n;
    }

    static int LeavesItself(string s)
    {
        if (s.Length > 2) //~ InvertIf
        {
            Console.WriteLine(s);
            return 1;
        }
        return 0;
    }

    static void SameNames(bool b)
    {
        for (int i = 0; i < 3; i++) { int x = i; Console.WriteLine(x); }
        if (b) //~ InvertIf
        {
            int x = 1;
            Console.WriteLine(x);
        }
    }

    static void Simple(bool b)
    {
        if (b)
        {
            Console.WriteLine();
        }
    }

    static void NotLast(bool b)
    {
        if (b)
        {
            Console.WriteLine(1);
            Console.WriteLine(2);
        }
        Console.WriteLine(3);
    }

    static void HasElse(bool b)
    {
        if (b)
        {
            Console.WriteLine(1);
            Console.WriteLine(2);
        }
        else Console.WriteLine(3);
    }
}
