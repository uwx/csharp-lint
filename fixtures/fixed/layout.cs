// rules: BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks BadExpressionBracesLineBreaks IncorrectBlankLinesNearBraces MissingBlankLines MissingLinebreak RedundantBlankLines RedundantLinebreak
// header

using System;
using System.Collections.Generic;
using System.Linq;

namespace G2;

public class A1 { }

public class A2 {}

public class A3 { public int F; }

public class A4
{
    public int F1;
    public int F2;
    public int P1 { get; set; }
    public int P2 { get; set; }
    public int P3 => 1;
    public int P4 { get { return 1; } }

    public int P5
    {
        get { return 1; }
        set { F1 = value; }
    }

    public int P6
    {
        get => 1;
        set => F1 = value;
    }

    public int M1() => 1;
    public int M2() => 2;
    public int M3() { return 1; }
    public void M4() { }

    public void M5()
    {
    }

    public A4() { }
    public A4(int a) { F1 = a; F2 = a; }
    [Obsolete] public int F3;

    [Obsolete] public int F4;

    [Obsolete]
    public int P7 { get; set; }

    public event Action E1;
    public event Action E2 { add { } remove { } }
    public const int C1 = 1;

    public static readonly int[] S1 =
    {
        1
    };

    public int F5;

    private class N1 { }

    private enum N2 { A, B }

    private delegate void D1();

    private delegate void D2();

    #region R

    public int F6;

    #endregion

    public int F7;
}

public enum E1
{
    A,

    /// <summary>x</summary>
    B,

    // y
    C,

    [Obsolete] D,
    E
}

public interface I1
{
    int A { get; }
    void B();
    void C();

    /// <summary>x</summary>
    void D();

    void E();
}

public class B1
{
    public void S(int a, List<int> l)
    {
        if (a > 1)
        {
            a++;
        }

        a++;
        while (a > 1)
        {
            a--;
        }

        // c
        a++;
        if (a > 1)
            a++;
        a++;
        l.ForEach(x =>
        {
            Console.WriteLine(x);
        });
        a++;
        var o = new List<int>
        {
            1
        };
        a++;

        void L()
        {
        }

        a++;
        try
        {
            a++;
        }
        catch (Exception)
        {
        }

        a++;
        {
            a++;
        }
        a++;
        switch (a)
        {
            case 1:
                a++;
                break;
            case 2:
                if (a > 1)
                {
                    a++;
                }

                break;
        }

        a++;
        do
        {
            a++;
        } while (a > 1);

        a++;
        using (null)
        {
        }

        if (a > 1)
        {
            return;
        } a++;
        foreach (var q in l) { Console.WriteLine(q); }

        a++;
        lock (l)
        {
        }
#if X
        a++;
#endif
        a++;
        const int K = 1;
        Console.WriteLine(K + o.Count);
        L();
        return;
    }

    public void T()
    {
        T();
    }

    public void U()
    {
        var a = new { A = 1 };
        var b = new
        {
            A = 1
        };
        var c = new int[] { 1,
            2 };
        var d = new int[] {
            1 };
        var e = a.A switch { 1 => 2, _ => 3 };
        var f = a.A switch
        {
            1 => 2,
            _ => 3
        };
        var g = new A4
        {
            F1 = 1
        };
        var h = g is
        {
            F1: 1
        };
        Action i = () => { T(); };
        Action j = () => { T(); T(); };
        Action k = () =>
        {
            T();
        };
        Action m = delegate
        {
            T();
        };
        int[][] n =
        {
            new[] { 1 },
            new[]
            {
                2
            }
        };
        Console.WriteLine($"{a}{b}{c}{d}{e}{f}{h}{i}{j}{k}{m}{n}");
    }

    public int V
    {
        get
        {
            return 1;
        }
        set
        {
        }
    }


    public int W;


    public int X;
}
