// rules: IDE0009 IDE0251 IDE2001 IDE2003
#nullable enable
using System;
namespace i6;

public struct Box
{
    private int _n;
    public int this[int i] => _n + i; //~ IDE0009 IDE0251
    public int Get() => _n; //~ IDE0009 IDE0251
    public void Set(int n) { _n = n; } //~ IDE0009
}

public class C
{
    public static void M(bool b, object o)
    {
        if (b) { //~ IDE2001
            Console.WriteLine(1);
        } //~ IDE2003
        if (b) { } //~ IDE2001 IDE2003
        if (b) { Console.WriteLine(2); } else { Console.WriteLine(3); } //~ IDE2001 IDE2003
        if (b)
        { Console.WriteLine(4); } //~ IDE2001 IDE2003
        if (b) { Console.WriteLine(5); //~ IDE2001
        } //~ IDE2003
        if (b)
        {
            Console.WriteLine(6);
        }
        else { Console.WriteLine(7); } //~ IDE2001 IDE2003
        try { Console.WriteLine(8); } catch (Exception) { Console.WriteLine(9); } finally { Console.WriteLine(10); } //~ IDE2001 IDE2003
        lock (o) { Console.WriteLine(11); } //~ IDE2001 IDE2003
        do { Console.WriteLine(12); } while (b); //~ IDE2001
        while (b) { if (o == null) { return; } } //~ IDE2001 IDE2003
        checked { Console.WriteLine(13); } //~ IDE2001 IDE2003
        { Console.WriteLine(14); } //~ IDE2001 IDE2003
        using (new System.IO.MemoryStream()) { Console.WriteLine(15); } //~ IDE2001 IDE2003
        for (int i = 0; i < 2; i++) { Console.WriteLine(16); Console.WriteLine(17); } //~ IDE2001 IDE2003
        Action a = () => { if (b) { Console.WriteLine(18); } }; //~ IDE2001
        a();
        switch (o) { case 1: { Console.WriteLine(19); break; } } //~ IDE2001 IDE2003
        if (b)
            Console.WriteLine(20);
        else if (o == null) { Console.WriteLine(21); } //~ IDE2001
    }
}
