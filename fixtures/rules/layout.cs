// rules: BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks BadExpressionBracesLineBreaks IncorrectBlankLinesNearBraces MissingBlankLines MissingLinebreak RedundantBlankLines RedundantLinebreak
// header
using System; //~ MissingBlankLines
using System.Collections.Generic;
using System.Linq;
namespace G2; //~ MissingBlankLines
public class A1 { } //~ BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks MissingBlankLines
public class A2 {} //~ BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks MissingBlankLines
public class A3 { public int F; } //~ BadDeclarationBracesLineBreaks MissingBlankLines
public class A4 //~ MissingBlankLines
{
    public int F1;
    public int F2;
    public int P1 { get; set; }
    public int P2 { get; set; }
    public int P3 => 1;
    public int P4 { get { return 1; } } //~ BadDeclarationBracesLineBreaks
    public int P5 //~ MissingBlankLines
    {
        get { return 1; }
        set { F1 = value; }
    }
    public int P6 //~ MissingBlankLines
    {
        get => 1;
        set => F1 = value;
    }
    public int M1() => 1; //~ MissingBlankLines
    public int M2() => 2;
    public int M3() { return 1; } //~ BadDeclarationBracesLineBreaks
    public void M4() { } //~ BadEmptyBracesLineBreaks
    public void M5() //~ MissingBlankLines
    {
    }
    public A4() { } //~ BadEmptyBracesLineBreaks MissingBlankLines
    public A4(int a) { F1 = a; F2 = a; } //~ BadDeclarationBracesLineBreaks
    [Obsolete] public int F3;
    [Obsolete] //~ MissingBlankLines
    public int F4; //~ RedundantLinebreak
    [Obsolete] //~ MissingBlankLines
    public int P7 { get; set; }
    public event Action E1; //~ MissingBlankLines
    public event Action E2 { add { } remove { } } //~ BadDeclarationBracesLineBreaks MissingLinebreak
    public const int C1 = 1;
    public static readonly int[] S1 = //~ MissingBlankLines
    {
        1
    };
    public int F5; //~ MissingBlankLines
    private class N1 { } //~ BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks MissingBlankLines
    private enum N2 { A, B } //~ BadDeclarationBracesLineBreaks MissingBlankLines
    private delegate void D1(); //~ MissingBlankLines
    private delegate void D2(); //~ MissingBlankLines

    #region R
    public int F6; //~ MissingBlankLines
    #endregion //~ MissingBlankLines
    public int F7; //~ MissingBlankLines
}
public enum E1 //~ MissingBlankLines
{
    A,
    /// <summary>x</summary> //~ MissingBlankLines
    B,
    // y //~ MissingBlankLines
    C,
    [Obsolete] //~ MissingBlankLines
    D, //~ RedundantLinebreak
    E
}
public interface I1 //~ MissingBlankLines
{
    int A { get; }
    void B();
    void C();
    /// <summary>x</summary> //~ MissingBlankLines
    void D();
    void E(); //~ MissingBlankLines
}
public class B1 //~ MissingBlankLines
{
    public void S(int a, List<int> l)
    {
        if (a > 1)
        {
            a++;
        }
        a++; //~ MissingBlankLines
        while (a > 1)
        {
            a--;
        }
        // c //~ MissingBlankLines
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
        void L() //~ MissingBlankLines
        {
        }
        a++; //~ MissingBlankLines
        try
        {
            a++;
        }
        catch (Exception)
        {
        }
        a++; //~ MissingBlankLines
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
                break; //~ MissingBlankLines
        }
        a++; //~ MissingBlankLines
        do
        {
            a++;
        } while (a > 1);
        a++; //~ MissingBlankLines
        using (null)
        {
        }
        if (a > 1) //~ MissingBlankLines
        {
            return;
        } a++;
        foreach (var q in l) { Console.WriteLine(q); }
        a++; //~ MissingBlankLines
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
    public void T() //~ MissingBlankLines
    {

        T(); //~ IncorrectBlankLinesNearBraces

    } //~ IncorrectBlankLinesNearBraces
    public void U() { //~ BadDeclarationBracesLineBreaks MissingBlankLines
        var a = new { A = 1 };
        var b = new { //~ BadExpressionBracesLineBreaks
            A = 1
        };
        var c = new int[] { 1, //~ BadExpressionBracesLineBreaks
            2 }; //~ BadExpressionBracesLineBreaks
        var d = new int[] { //~ BadExpressionBracesLineBreaks
            1 }; //~ BadExpressionBracesLineBreaks
        var e = a.A switch { 1 => 2, _ => 3 };
        var f = a.A switch { //~ BadExpressionBracesLineBreaks
            1 => 2,
            _ => 3
        };
        var g = new A4 { //~ BadExpressionBracesLineBreaks
            F1 = 1
        };
        var h = g is { //~ BadExpressionBracesLineBreaks
            F1: 1
        };
        Action i = () => { T(); };
        Action j = () => { T(); T(); }; //~ BadExpressionBracesLineBreaks
        Action k = () => { //~ BadExpressionBracesLineBreaks
            T();
        };
        Action m = delegate { //~ BadExpressionBracesLineBreaks
            T();
        };
        int[][] n = { //~ BadExpressionBracesLineBreaks
            new[] { 1 },
            new[] { //~ BadExpressionBracesLineBreaks
                2
            }
        };
        Console.WriteLine($"{a}{b}{c}{d}{e}{f}{h}{i}{j}{k}{m}{n}");
    }
    public int V { //~ BadDeclarationBracesLineBreaks MissingBlankLines
        get { //~ BadDeclarationBracesLineBreaks
            return 1;
        }
        set { //~ BadEmptyBracesLineBreaks
        }
    }


    public int W;



    public int X; //~ RedundantBlankLines
}
