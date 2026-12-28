// rules: IDE0009 IDE0251 IDE2001 IDE2003
#nullable enable
using System;
namespace i6;

public struct Box
{
    private int _n;
    public readonly int this[int i] => this._n + i;
    public readonly int Get() => this._n;
    public void Set(int n) { this._n = n; }
}

public class C
{
    public static void M(bool b, object o)
    {
        if (b)
            {
            Console.WriteLine(1);
        }

        if (b)
            { }

        if (b)
            {
                Console.WriteLine(2); } else
            {
                Console.WriteLine(3); }

        if (b)
        {
            Console.WriteLine(4); }

        if (b)
            {
                Console.WriteLine(5);
        }

        if (b)
        {
            Console.WriteLine(6);
        }
        else
            {
                Console.WriteLine(7); }

        try
            {
                Console.WriteLine(8); } catch (Exception) {
            Console.WriteLine(9); } finally {
            Console.WriteLine(10); }

        lock (o)
            {
                Console.WriteLine(11); }

        do
            {
                Console.WriteLine(12); } while (b);
        while (b)
            {
                if (o == null)
                    {
                        return; } }

        checked
            {
                Console.WriteLine(13); }

        {
            Console.WriteLine(14); }

        using (new System.IO.MemoryStream())
            {
                Console.WriteLine(15); }

        for (int i = 0; i < 2; i++)
            {
                Console.WriteLine(16);
                Console.WriteLine(17); }

        Action a = () => {
            if (b)
                {
                    Console.WriteLine(18); } };
        a();
        switch (o) { case 1: {
            Console.WriteLine(19);
            break; } }

        if (b)
            Console.WriteLine(20);
        else if (o == null)
            {
                Console.WriteLine(21); }
    }
}
