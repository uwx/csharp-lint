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
        int a=1; //~ MissingSpace
    }

    public void M1(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a =1; //~ MissingSpace
    }

    public void M2(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a= 1; //~ MissingSpace
    }

    public void M3(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a  = 1; //~ MultipleSpaces
    }

    public void M4(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1 ; //~ BadSemicolonSpaces
    }

    public void M5(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int  a = 1; //~ MultipleSpaces
    }

    public void M6(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F( 1); //~ BadParensSpaces
    }

    public void M7(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1 ); //~ BadParensSpaces
    }

    public void M8(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F (1); //~ BadParensSpaces
    }

    public void M9(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1,2); //~ BadCommaSpaces
    }

    public void M10(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1 , 2); //~ BadCommaSpaces
    }

    public void M11(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1,  2); //~ MultipleSpaces
    }

    public void M12(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F( ); //~ BadParensSpaces
    }

    public void M13(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if(b) F(1); //~ BadSpacesAfterKeyword
    }

    public void M14(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b)F(1); //~ MissingSpace
    }

    public void M15(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if ( b) F(1); //~ BadParensSpaces
    }

    public void M16(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b ) F(1); //~ BadParensSpaces
    }

    public void M17(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        while(b) F(1); //~ BadSpacesAfterKeyword
    }

    public void M18(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for(var i = 0; i < 1; i++) F(1); //~ BadSpacesAfterKeyword
    }

    public void M19(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for (var i = 0;i < 1;i++) F(1); //~ BadSemicolonSpaces
    }

    public void M20(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        for (var i = 0 ; i < 1 ; i++) F(1); //~ BadSemicolonSpaces
    }

    public void M21(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        foreach(var x in z) F(x); //~ BadSpacesAfterKeyword
    }

    public void M22(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch(c) { case 1: break; } //~ BadControlBracesLineBreaks BadSpacesAfterKeyword
    }

    public void M23(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c) { case 1 : break; } //~ BadColonSpaces BadControlBracesLineBreaks
    }

    public void M24(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c) { case 1:break; } //~ BadColonSpaces BadControlBracesLineBreaks
    }

    public void M25(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        switch (c){ case 1: break; } //~ BadControlBracesLineBreaks
    }

    public void M26(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        lock(this) F(1); //~ BadSpacesAfterKeyword
    }

    public void M27(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        using(D()) F(1); //~ BadSpacesAfterKeyword
    }

    public void M28(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c+1; //~ BadSymbolSpaces
    }

    public void M29(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c +1; //~ BadSymbolSpaces
    }

    public void M30(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c  + 1; //~ MultipleSpaces
    }

    public void M31(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c * -1;
    }

    public void M32(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = - 1; //~ BadSymbolSpaces
    }

    public void M33(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = ! b; //~ BadSymbolSpaces
    }

    public void M34(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c ++; //~ BadSymbolSpaces
    }

    public void M35(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (int) 1.0; //~ RedundantSpace
    }

    public void M36(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (int)1.0;
    }

    public void M37(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z [0]; //~ BadSquareBracketsSpaces
    }

    public void M38(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[ 0]; //~ BadSquareBracketsSpaces
    }

    public void M39(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z[0 ]; //~ BadSquareBracketsSpaces
    }

    public void M40(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b?1:2; //~ BadSymbolSpaces
    }

    public void M41(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ? 1: 2; //~ BadSymbolSpaces
    }

    public void M42(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ?1 : 2; //~ BadSymbolSpaces
    }

    public void M43(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this . ToString(); //~ BadMemberAccessSpaces
    }

    public void M44(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this. ToString(); //~ BadMemberAccessSpaces
    }

    public void M45(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = this .ToString(); //~ BadMemberAccessSpaces
    }

    public void M46(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new int [1];
    }

    public void M47(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new int[ 1 ]; //~ BadSquareBracketsSpaces
    }

    public void M48(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new [] { 1 }; //~ BadSquareBracketsSpaces
    }

    public void M49(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[]{ 1 }; //~ BadBracesSpaces
    }

    public void M50(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] {1}; //~ BadBracesSpaces
    }

    public void M51(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1}; //~ BadBracesSpaces
    }

    public void M52(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new[] { 1 , 2 }; //~ BadCommaSpaces
    }

    public void M53(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List <int>(); //~ BadGenericBracketsSpaces
    }

    public void M54(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List< int>(); //~ BadGenericBracketsSpaces
    }

    public void M55(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int >(); //~ BadGenericBracketsSpaces
    }

    public void M56(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new List<int> (); //~ BadParensSpaces
    }

    public void M57(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new Dictionary<int,int>(); //~ BadCommaSpaces
    }

    public void M58(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = x=>x; //~ BadSymbolSpaces
    }

    public void M59(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = x =>x; //~ BadSymbolSpaces
    }

    public void M60(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        Func<int, int> q = (x)  => x; //~ MultipleSpaces
    }

    public void M61(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = typeof (int); //~ BadSpacesAfterKeyword
    }

    public void M62(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = default (int); //~ BadSpacesAfterKeyword
    }

    public void M63(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = nameof (c); //~ BadSpacesAfterKeyword
    }

    public void M64(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        return ; //~ BadSemicolonSpaces
    }

    public void M65(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        return  ; //~ BadSemicolonSpaces
    }

    public void M66(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        throw(e); //~ BadSpacesAfterKeyword
    }

    public void M67(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = (1,2); //~ BadCommaSpaces
    }

    public void M68(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = ( 1, 2 ); //~ BadParensSpaces
    }

    public void M69(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int? q = null; q ??=1; //~ MissingSpace MultipleStatementsOnOneLine
    }

    public void M70(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int ? q = null; //~ RedundantSpace
    }

    public void M71(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int [] q = null; //~ BadSquareBracketsSpaces
    }

    public void M72(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int[ ] q = null; //~ BadSquareBracketsSpaces
    }

    public void M73(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c+=1; //~ MissingSpace
    }

    public void M74(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c = 1;; //~ MultipleStatementsOnOneLine
    }

    public void M75(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        {F(1); } //~ BadControlBracesLineBreaks
    }

    public void M76(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        { F(1);} //~ BadControlBracesLineBreaks
    }

    public void M77(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        {} //~ BadEmptyBracesLineBreaks
    }

    public void M78(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        { } //~ BadEmptyBracesLineBreaks
    }

    public void M79(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = $"{ c }"; //~ RedundantSpace
    }

    public void M80(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = $"{c }"; //~ RedundantSpace
    }

    public void M81(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); F(2); //~ MultipleStatementsOnOneLine
    }

    public void M82(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c is > 1 and<3; //~ BadSpacesAfterKeyword BadSymbolSpaces
    }

    public void M83(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = z is [1,..]; //~ BadCommaSpaces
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
        var q = c  is int; //~ MultipleSpaces
    }

    public void M87(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        goto  x; x: F(1); //~ MultipleSpaces MultipleStatementsOnOneLine
    }

    public void M88(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try{ F(1); }catch{ }finally{ } //~ BadControlBracesLineBreaks BadEmptyBracesLineBreaks MissingLinebreak
    }

    public void M89(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try { F(1); } catch(Exception) { } //~ BadControlBracesLineBreaks BadEmptyBracesLineBreaks BadSpacesAfterKeyword MissingLinebreak
    }

    public void M90(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        try { F(1); } catch (Exception)when (b) { } //~ BadControlBracesLineBreaks BadEmptyBracesLineBreaks MissingLinebreak
    }

    public void M91(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        do{ F(1); }while(b); //~ BadControlBracesLineBreaks BadSpacesAfterKeyword MissingSpace
    }

    public void M92(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        do { F(1); } while(b); //~ BadControlBracesLineBreaks BadSpacesAfterKeyword
    }

    public void M93(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) { F(1); }else { F(2); } //~ BadControlBracesLineBreaks MissingLinebreak
    }

    public void M94(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b) { F(1); } else{ F(2); } //~ BadControlBracesLineBreaks MissingLinebreak
    }

    public void M95(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        if (b){ F(1); } //~ BadControlBracesLineBreaks
    }

    public void M96(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        checked{ F(1); } //~ BadControlBracesLineBreaks
    }

    public void M97(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = checked (c); //~ BadSpacesAfterKeyword
    }

    public void M98(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = sizeof (int); //~ BadSpacesAfterKeyword
    }

    public void M99(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a : 1); //~ BadColonSpaces
    }

    public void M100(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a:1); //~ BadColonSpaces
    }

    public void M101(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(a: 1);
    }

    public void M102(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = new { A=1 }; //~ MissingSpace
    }

    public void M103(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c<1; //~ BadSymbolSpaces
    }

    public void M104(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = c<<1; //~ BadSymbolSpaces
    }

    public void M105(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b&&b; //~ BadSymbolSpaces
    }

    public void M106(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = b ||b; //~ BadSymbolSpaces
    }

    public void M107(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x ?.ToString(); //~ BadMemberAccessSpaces
    }

    public void M108(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x?. ToString(); //~ BadMemberAccessSpaces
    }

    public void M109(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = x! .ToString(); //~ BadMemberAccessSpaces
    }

    public void M110(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = global :: System.DateTime.Now; //~ BadMemberAccessSpaces
    }

    public void M111(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        c  ++; //~ BadSymbolSpaces
    }

    public void M112(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1,b = 2; //~ BadCommaSpaces
    }

    public void M113(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        int a = 1 ,b = 2; //~ BadCommaSpaces
    }

    public void M114(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);// x //~ MissingSpace
    }

    public void M115(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);  // x //~ MultipleSpaces
    }

    public void M116(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); //x
    }

    public void M117(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1); /*x*/ F(2); //~ MultipleStatementsOnOneLine
    }

    public void M118(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);/*x*/F(2); //~ MissingSpace MultipleStatementsOnOneLine
    }

    public async Task M119(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        var q = await(t); //~ BadSpacesAfterKeyword
    }

    public void M120(bool b, int c, int[] z, object x, Exception e, Task<int> t)
    {
        F(1);
    }

    public void N1(int a,int b) //~ BadCommaSpaces
    {
    }

    public void N2( int a) //~ BadParensSpaces
    {
    }

    public void N3(int a ) //~ BadParensSpaces
    {
    }

    public void N4 (int a) //~ BadParensSpaces
    {
    }

    public void N5(int a=1) //~ MissingSpace
    {
    }

    public  void N6() //~ MultipleSpaces
    {
    }

    public void N7<T1,T2>() //~ BadCommaSpaces
    {
    }

    public void N8<T1> () //~ BadParensSpaces
    {
    }

    public void N9< T1>() //~ BadGenericBracketsSpaces
    {
    }

    public void P1( ) //~ BadParensSpaces
    {
    }

    public void P2(params int [] a) //~ BadSquareBracketsSpaces
    {
    }

    public void P3<T1>() where T1:class //~ BadColonSpaces
    {
    }

    public void P4<T1>() where T1 :class //~ BadColonSpaces
    {
    }

    public static T operator+(T a, T b) //~ MissingSpace
    {
        return null;
    }

    public static implicit operator T (int a) //~ BadParensSpaces
    {
        return null;
    }

    [Obsolete ] //~ BadAttributeBracketsSpaces
    public void P5()
    {
    }

    [ Obsolete] //~ BadAttributeBracketsSpaces
    public void P6()
    {
    }

    [Obsolete ("x")] //~ BadParensSpaces
    public void P7()
    {
    }

    [Obsolete("x"),CLSCompliant(false)] //~ BadCommaSpaces
    public void P8()
    {
    }

    [method:Obsolete] //~ BadColonSpaces
    public void P9()
    {
    }

    public T(int a):this() //~ BadColonSpaces
    {
    }

    public T(long a): this() //~ BadColonSpaces
    {
    }

    public T(short a) :this() //~ BadColonSpaces
    {
    }

    public T()
    {
    }

    public int A1{ get; set; } //~ BadBracesSpaces

    public int A2 {get; set; } //~ BadBracesSpaces

    public int A3 { get;set; } //~ MissingSpace

    public int A4 { get; set;} //~ BadBracesSpaces

    public int A5 { get ; set; } //~ BadSemicolonSpaces

    public int A6 { get; set; }=1; //~ MissingSpace

    public int A7 { get; set; } =1; //~ MissingSpace

    public int A8=>1; //~ BadSymbolSpaces

    public int A9 =>1; //~ BadSymbolSpaces

    public int this [int i] => 1; //~ BadParensSpaces

    public int B1  { get; set; } //~ MultipleSpaces
}

public class U1:T //~ BadColonSpaces
{
}

public class U2 :T //~ BadColonSpaces
{
}

public class U3: T //~ BadColonSpaces
{
}

public class U4 : T,IDisposable //~ BadCommaSpaces
{
    public void Dispose()
    {
    }
}

public class U5<T1 , T2> //~ BadCommaSpaces
{
}

public enum E1
{
    A=1, //~ MissingSpace
    B =2, //~ MissingSpace
    C , //~ BadCommaSpaces
    D
}

public record R1(int A,int B); //~ BadCommaSpaces

public record R2 (int A); //~ BadParensSpaces

public delegate void D1 (int a); //~ BadParensSpaces
