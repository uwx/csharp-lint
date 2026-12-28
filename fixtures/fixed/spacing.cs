// rules: BadAttributeBracketsSpaces BadBracesSpaces BadColonSpaces BadCommaSpaces BadControlBracesLineBreaks BadEmptyBracesLineBreaks BadGenericBracketsSpaces BadMemberAccessSpaces BadParensSpaces BadSemicolonSpaces BadSpacesAfterKeyword BadSquareBracketsSpaces BadSymbolSpaces MissingLinebreak MissingSpace MultipleSpaces MultipleStatementsOnOneLine RedundantSpace
using System;
using System.Collections.Generic;
using System.Threading.Tasks;

namespace G1;

public class T
{
    private static void F(int a)
    {
    }

    private static void F(int a, int b)
    {
    }

    private static void F()
    {
    }

    private static IDisposable D()
    {
        return null;
    }

    public void M0(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M1(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M2(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M3(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M4(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M5(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1;
    }

    public void M6(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);
    }

    public void M7(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);
    }

    public void M8(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);
    }

    public void M9(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1, 2);
    }

    public void M10(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1, 2);
    }

    public void M11(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1, 2);
    }

    public void M12(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F();
    }

    public void M13(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) F(1);
    }

    public void M14(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) F(1);
    }

    public void M15(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) F(1);
    }

    public void M16(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) F(1);
    }

    public void M17(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        while (b) F(1);
    }

    public void M18(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for (var i = 0; i < 1; i++) F(1);
    }

    public void M19(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for (var i = 0; i < 1; i++) F(1);
    }

    public void M20(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for (var i = 0; i < 1; i++) F(1);
    }

    public void M21(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        foreach (var x in z) F(x);
    }

    public void M22(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c) { case 1: break; }
    }

    public void M23(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c) { case 1: break; }
    }

    public void M24(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c) { case 1: break; }
    }

    public void M25(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c){ case 1: break; }
    }

    public void M26(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        lock (this) F(1);
    }

    public void M27(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        using (D()) F(1);
    }

    public void M28(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c + 1;
    }

    public void M29(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c + 1;
    }

    public void M30(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c + 1;
    }

    public void M31(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c * -1;
    }

    public void M32(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = -1;
    }

    public void M33(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = !b;
    }

    public void M34(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c++;
    }

    public void M35(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (int)1.0;
    }

    public void M36(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (int)1.0;
    }

    public void M37(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[0];
    }

    public void M38(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[0];
    }

    public void M39(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[0];
    }

    public void M40(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ? 1 : 2;
    }

    public void M41(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ? 1 : 2;
    }

    public void M42(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ? 1 : 2;
    }

    public void M43(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this.ToString();
    }

    public void M44(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this.ToString();
    }

    public void M45(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this.ToString();
    }

    public void M46(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new int [1];
    }

    public void M47(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new int[1];
    }

    public void M48(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1 };
    }

    public void M49(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1 };
    }

    public void M50(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1 };
    }

    public void M51(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1 };
    }

    public void M52(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1, 2 };
    }

    public void M53(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int>();
    }

    public void M54(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int>();
    }

    public void M55(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int>();
    }

    public void M56(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int>();
    }

    public void M57(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new Dictionary<int, int>();
    }

    public void M58(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = x => x;
    }

    public void M59(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = x => x;
    }

    public void M60(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = (x) => x;
    }

    public void M61(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = typeof(int);
    }

    public void M62(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = default(int);
    }

    public void M63(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = nameof(c);
    }

    public void M64(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        return;
    }

    public void M65(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        return;
    }

    public void M66(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        throw (e);
    }

    public void M67(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (1, 2);
    }

    public void M68(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (1, 2);
    }

    public void M69(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int? q = null; q ??= 1;
    }

    public void M70(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int? q = null;
    }

    public void M71(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int[] q = null;
    }

    public void M72(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int[] q = null;
    }

    public void M73(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c += 1;
    }

    public void M74(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c = 1;;
    }

    public void M75(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        {F(1); }
    }

    public void M76(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        { F(1);}
    }

    public void M77(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        {}
    }

    public void M78(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        { }
    }

    public void M79(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = $"{c}";
    }

    public void M80(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = $"{c}";
    }

    public void M81(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); F(2);
    }

    public void M82(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c is > 1 and < 3;
    }

    public void M83(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z is [1, ..];
    }

    public void M84(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[1 .. 2];
    }

    public void M85(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[1..2];
    }

    public void M86(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c is int;
    }

    public void M87(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        goto x; x: F(1);
    }

    public void M88(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try{ F(1); }catch{ }finally{ }
    }

    public void M89(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try { F(1); } catch (Exception) { }
    }

    public void M90(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try { F(1); } catch (Exception)when (b) { }
    }

    public void M91(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        do{ F(1); } while (b);
    }

    public void M92(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        do { F(1); } while (b);
    }

    public void M93(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) { F(1); }else { F(2); }
    }

    public void M94(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) { F(1); } else{ F(2); }
    }

    public void M95(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b){ F(1); }
    }

    public void M96(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        checked{ F(1); }
    }

    public void M97(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = checked(c);
    }

    public void M98(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = sizeof(int);
    }

    public void M99(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a: 1);
    }

    public void M100(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a: 1);
    }

    public void M101(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a: 1);
    }

    public void M102(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new { A = 1 };
    }

    public void M103(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c < 1;
    }

    public void M104(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c << 1;
    }

    public void M105(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b && b;
    }

    public void M106(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b || b;
    }

    public void M107(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x?.ToString();
    }

    public void M108(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x?.ToString();
    }

    public void M109(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x!.ToString();
    }

    public void M110(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = global::System.DateTime.Now;
    }

    public void M111(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c++;
    }

    public void M112(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1, b = 2;
    }

    public void M113(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1, b = 2;
    }

    public void M114(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); // x
    }

    public void M115(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); // x
    }

    public void M116(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); //x
    }

    public void M117(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); /*x*/ F(2);
    }

    public void M118(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); /*x*/F(2);
    }

    public async Task M119(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = await (t);
    }

    public void M120(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);
    }

    public void N1(int a, int b)
    {
    }

    public void N2(int a)
    {
    }

    public void N3(int a)
    {
    }

    public void N4(int a)
    {
    }

    public void N5(int a = 1)
    {
    }

    public void N6()
    {
    }

    public void N7<T1, T2>()
    {
    }

    public void N8<T1>()
    {
    }

    public void N9<T1>()
    {
    }

    public void P1()
    {
    }

    public void P2(params int[] a)
    {
    }

    public void P3<T1>() where T1 : class
    {
    }

    public void P4<T1>() where T1 : class
    {
    }

    public static T operator +(T a, T b)
    {
        return null;
    }

    public static implicit operator T(int a)
    {
        return null;
    }

    [Obsolete]
    public void P5()
    {
    }

    [Obsolete]
    public void P6()
    {
    }

    [Obsolete("x")]
    public void P7()
    {
    }

    [Obsolete("x"), CLSCompliant(false)]
    public void P8()
    {
    }

    [method: Obsolete]
    public void P9()
    {
    }

    public T(int a) : this()
    {
    }

    public T(long a) : this()
    {
    }

    public T(short a) : this()
    {
    }

    public T()
    {
    }

    public int A1 { get; set; }

    public int A2 { get; set; }

    public int A3 { get; set; }

    public int A4 { get; set; }

    public int A5 { get; set; }

    public int A6 { get; set; } = 1;

    public int A7 { get; set; } = 1;

    public int A8 => 1;

    public int A9 => 1;

    public int this[int i] => 1;

    public int B1 { get; set; }
}

public class U1 : T
{
}

public class U2 : T
{
}

public class U3 : T
{
}

public class U4 : T, IDisposable
{
    public void Dispose()
    {
    }
}

public class U5<T1, T2>
{
}

public enum E1
{
    A = 1,
    B = 2,
    C,
    D
}

public record R1(int A, int B);

public record R2(int A);

public delegate void D1(int a);
