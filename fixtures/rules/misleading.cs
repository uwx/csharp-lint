// rules: BadChildStatementIndent CSharp14OverloadResolutionWithSpanBreakingChange MisleadingBodyLikeStatement RemoveRedundantOrStatement.False RemoveRedundantOrStatement.True ReplaceWithSimpleAssignment.False ReplaceWithSimpleAssignment.True ReplaceWithSingleAssignment.False ReplaceWithSingleAssignment.True
using System.Collections.Generic;
using System.IO;
using System.Linq.Expressions;
using System.Linq;
using System.Threading.Tasks;
using System.Threading;
using System;


namespace S1
{

public class Span14
{
    private readonly string[] _f = ["a"];
    public void A1(string[] a, IQueryable<string> q) { Console.WriteLine(q.Where(x => a.Contains(x)).Count()); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void A2(string[] a, List<string> q) { Console.WriteLine(q.Where(x => a.Contains(x)).Count()); }
    public void A3(string[] a) { Expression<Func<string, bool>> e = x => a.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void A4(int[] a) { Expression<Func<int, bool>> e = x => a.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void A5(List<int> a) { Expression<Func<int, bool>> e = x => a.Contains(x); Console.WriteLine(e); }
    public void A6(int[] a) { Expression<Func<int, bool>> e = x => Enumerable.Contains(a, x); Console.WriteLine(e); }
    public void A7(int[] a) { Expression<Func<int[], bool>> e = x => a.SequenceEqual(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void A8(int[] a) { Expression<Func<int, IEnumerable<int>>> e = x => a.Reverse(); Console.WriteLine(e); }
    public void A9(int[] a) { Console.WriteLine(a.Contains(1)); Console.WriteLine(a.SequenceEqual(a)); foreach (var x in a.Reverse()) { Console.WriteLine(x); } }
    public void B1(IQueryable<string> q) { Console.WriteLine(q.Where(x => _f.Contains(x)).Count()); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B2(IQueryable<string> q) { Console.WriteLine(q.Where(x => new[] { "a" }.Contains(x)).Count()); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B3(IQueryable<string> q, string[] a) { Console.WriteLine((from x in q where a.Contains(x) select x).Count()); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B4(int[] a) { Expression<Func<int, bool>> e = x => a.Any(y => y == x); Console.WriteLine(e); }
    public void B5(DayOfWeek[] a) { Expression<Func<DayOfWeek, bool>> e = x => a.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B6(object[] a) { Expression<Func<object, bool>> e = x => a.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B7(string[] a) { Expression<Func<string, bool>> e = x => a.Contains(x, StringComparer.Ordinal); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B8(int?[] a) { Expression<Func<int, bool>> e = x => a.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
    public void B9(string[]? a) { Expression<Func<string, bool>> e = x => a != null && !a!.Contains(x); Console.WriteLine(e); } //~ CSharp14OverloadResolutionWithSpanBreakingChange
}

public class Misl
{
    private static bool C(int i) => i > Environment.TickCount;
    private static void P(int i) => Console.WriteLine(i);
    public void A1() { if (C(1)) P(1); P(2); }
    public void A2()
    {
        if (C(1)) P(1); P(2);
        if (C(1)) { P(1); } P(2);
        if (C(1))
            P(1); P(2);
        if (C(1))
            P(1);
            P(2); //~ BadChildStatementIndent
        P(3);
    }
    public void A3()
    {
        while (C(1)) P(1); P(2);
        for (;;) { P(1); } P(2);
        foreach (var x in new[] { 1 }) P(x); P(2);
        if (C(1)) P(1); else P(2); P(3);
        if (C(1)) { P(1); } else { P(2); } P(3);
        do P(1); while (C(2)); P(3);
        using (new CancellationTokenSource()) P(1); P(2);
        lock (this) P(1); P(2);
        try { P(1); } finally { P(2); } P(3);
        P(1); P(2);
        var y = 1; P(y);
        switch (y) { case 1: P(1); break; } P(3);
        { P(1); } P(2);
        if (C(1)) { P(1); } else P(2); P(3);
        if (C(1)) { } P(5);
        while (C(1)) { } P(6);
        foreach (var x in new[] { 1 }) { } P(7);
        using (new CancellationTokenSource()) { } P(8);
        if (C(1)) return; P(9);
    }
    public void A4()
    {
        while (C(1)) ;
        { P(1); } //~ MisleadingBodyLikeStatement
        for (var i = 0; i < 1; i++) ;
        { //~ MisleadingBodyLikeStatement
            P(2);
        }
        if (C(3)) { }
        { P(3); } //~ MisleadingBodyLikeStatement
        if (C(4)) { P(4); } if (C(5)) { P(5); }
        if (C(4)) { P(4); } while (C(5)) { P(5); }
        if (C(4)) { P(4); } return;
    }
    public void A5()
    {
        if (C(1)) { P(1); } /* c */ P(2);
        if (C(1)) { P(1); }

        P(2);
        if (C(1))
        {
            P(1);
        } P(2);
        while (C(1))
        {
            P(1);
        } P(2);
        if (C(1)) { if (C(2)) P(1); } P(4);
        using var m = new CancellationTokenSource(); P(4);
        using var n = new CancellationTokenSource(); using var o = new CancellationTokenSource();
        P(o.Token.GetHashCode() + n.Token.GetHashCode() + m.Token.GetHashCode()); //~ MisleadingBodyLikeStatement
    }
    public void A6()
    {
        if (C(1))
        P(1); //~ BadChildStatementIndent
        P(2);
        if (C(1))
            if (C(2))
                P(1);
            P(2); //~ BadChildStatementIndent
        P(3);
        foreach (var x in new[] { 1 })
            P(x);
            P(4); //~ BadChildStatementIndent
        while (C(1))
            P(1);
            // c
            P(2);
        if (C(1))
            P(1);
        else
            P(3);
            P(2); //~ BadChildStatementIndent
    }
}

public class Assign
{
    private static bool C(int i) => i > Environment.TickCount;
    public void A1()
    {
        var a = false; if (C(1)) a = true; Console.WriteLine(a); //~ ReplaceWithSingleAssignment.False
        bool b = true; if (C(1)) b = false; Console.WriteLine(b); //~ ReplaceWithSingleAssignment.True
        var c = false; if (C(1)) { c = true; } Console.WriteLine(c); //~ ReplaceWithSingleAssignment.False
        var d = false; if (C(1)) d = true; else d = false; Console.WriteLine(d);
        var e = false; if (C(1)) e = true; if (C(2)) e = true; Console.WriteLine(e); //~ ReplaceWithSingleAssignment.False
        var f = false; Console.WriteLine(1); if (C(1)) f = true; Console.WriteLine(f);
        var g = C(1); if (C(2)) g = true; Console.WriteLine(g);
        var h = C(1); if (C(2)) h = false; Console.WriteLine(h);
        bool i; i = false; if (C(1)) i = true; Console.WriteLine(i);
        var j = 0; if (C(1)) j = 1; Console.WriteLine(j);
        bool? k = false; if (C(1)) k = true; Console.WriteLine(k); //~ ReplaceWithSingleAssignment.False
        object l = false; if (C(1)) l = true; Console.WriteLine(l); //~ ReplaceWithSingleAssignment.False
        var m = false; if (C(1) && C(2)) m = true; Console.WriteLine(m); //~ ReplaceWithSingleAssignment.False
        var n = false; if (C(1) || C(2)) n = true; Console.WriteLine(n); //~ ReplaceWithSingleAssignment.False
        var o = false; if (!C(1)) o = true; Console.WriteLine(o); //~ ReplaceWithSingleAssignment.False
        var p = true; if (!C(1)) p = false; Console.WriteLine(p); //~ ReplaceWithSingleAssignment.True
        var q = true; if (C(1) && C(2)) q = false; Console.WriteLine(q); //~ ReplaceWithSingleAssignment.True
        var r = false; if (C(1)) r |= true; Console.WriteLine(r); //~ ReplaceWithSimpleAssignment.True
        var s = C(1); if (C(2)) s |= true; Console.WriteLine(s); //~ ReplaceWithSimpleAssignment.True
        var t = C(1); if (C(2)) t &= false; Console.WriteLine(t); //~ ReplaceWithSimpleAssignment.False
        var u = C(1); u |= true; Console.WriteLine(u); //~ ReplaceWithSimpleAssignment.True
        var v = C(1); u &= false; Console.WriteLine(u); Console.WriteLine(v); //~ ReplaceWithSimpleAssignment.False
        var w = C(1); w |= C(2); Console.WriteLine(w); w |= false; w &= true; Console.WriteLine(w); //~ RemoveRedundantOrStatement.False RemoveRedundantOrStatement.True
        var x = false; if (x) x = true; Console.WriteLine(x); //~ ReplaceWithSingleAssignment.False
        var y = false; if (C(1)) y = C(2); Console.WriteLine(y);
        var z = false; if (C(1)) y = true; Console.WriteLine(z); Console.WriteLine(y);
    }
    private bool _f;
    public void A2()
    {
        _f = false; if (C(1)) _f = true;
        _f = true; if (C(1)) _f = false;
        _f = C(1); if (C(2)) _f = true;
        var a = false; //~ ReplaceWithSingleAssignment.False
        // why
        if (C(1)) a = true;
        Console.WriteLine(a);
        var b = false; //~ ReplaceWithSingleAssignment.False
        if (C(1))
        {
            // why
            b = true;
        }
        Console.WriteLine(b);
        bool c = false, d = false; if (C(1)) c = true; if (C(1)) d = true; Console.WriteLine(c); Console.WriteLine(d);
        var f = false; if (C(1)) f = true; else Console.WriteLine(2); Console.WriteLine(f);
    }
}
}
namespace S2
{
public class Ds : IDisposable { public void Dispose() { GC.SuppressFinalize(this); } }
public class Da : IAsyncDisposable { public ValueTask DisposeAsync() { GC.SuppressFinalize(this); return default; } }
public class M
{
    private static bool C(int i) => i > Environment.TickCount;
    private static void P(int i) => Console.WriteLine(i);
    public unsafe void M0()
    {
        if (C(1)) P(1); P(2);
    }
    public unsafe void M1()
    {
        if (C(1)) { P(1); } P(2);
    }
    public unsafe void M2()
    {
        if (C(1)) { } P(2);
    }
    public unsafe void M3()
    {
        if (C(1)) { }
        P(2);
    }
    public unsafe void M4()
    {
        if (C(1)) { }

        P(2);
    }
    public unsafe void M5()
    {
        if (C(1)) { }
            P(2); //~ MisleadingBodyLikeStatement
    }
    public unsafe void M6()
    {
        if (C(1)) ;
        P(2);
    }
    public unsafe void M7()
    {
        if (C(1)) ; P(2);
    }
    public unsafe void M8()
    {
        while (C(1)) { } P(2);
    }
    public unsafe void M9()
    {
        while (C(1)) ;
        P(2);
    }
    public unsafe void M10()
    {
        while (C(1)) { }
        { P(2); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M11()
    {
        for (var i = 0; i < 1; i++) { } P(2);
    }
    public unsafe void M12()
    {
        foreach (var x in new[] { 1 }) { } P(2);
    }
    public unsafe void M13()
    {
        using (new Ds()) { } P(2);
    }
    public unsafe void M14()
    {
        using (new Ds()) { }
        P(2);
    }
    public unsafe void M15()
    {
        lock (this) { } P(2);
    }
    public unsafe void M16()
    {
        using var m = new Ds(); P(2);
    }
    public unsafe void M17()
    {
        using var m = new Ds();
        P(2);
    }
    public unsafe void M18()
    {
        using var m = new Ds(); P(2); P(3);
    }
    public unsafe void M19()
    {
        using var m = new Ds(); return;
    }
    public unsafe void M20()
    {
        using var m = new Ds(); using var n = new Ds();
    }
    public unsafe void M21()
    {
        using var m = new Ds(); using var n = new Ds();
        P(2); //~ MisleadingBodyLikeStatement
    }
    public unsafe void M22()
    {
        using var m = new Ds(); using var n = new Ds(); P(2);
    }
    public unsafe void M23()
    {
        using var m = new Ds();
        using var n = new Ds();
        P(2);
    }
    public unsafe void M24()
    {
        P(0); using var m = new Ds();
        P(2); //~ MisleadingBodyLikeStatement
    }
    public unsafe void M25()
    {
        P(0); using var m = new Ds(); P(2);
    }
    public unsafe void M26()
    {
        if (C(1)) { } else { } P(2);
    }
    public unsafe void M27()
    {
        if (C(1)) { } else ; P(2);
    }
    public unsafe void M28()
    {
        if (C(1)) { P(1); } else { } P(2);
    }
    public unsafe void M29()
    {
        if (C(1)) { } else { P(1); } P(2);
    }
    public unsafe void M30()
    {
        if (C(1)) { } if (C(2)) { P(1); }
    }
    public unsafe void M31()
    {
        if (C(1)) { }
        if (C(2)) { P(1); }
    }
    public unsafe void M32()
    {
        if (C(1)) { }
        var k = 1; P(k);
    }
    public unsafe void M33()
    {
        if (C(1)) { }
        P(2);
        P(3);
    }
    public unsafe void M34()
    {
        if (C(1)) { } P(2); P(3);
    }
    public unsafe void M35()
    {
        if (C(1)) { } P(2);
        P(3);
    }
    public unsafe void M36()
    {
        if (C(1)) { /* c */ } P(2);
    }
    public unsafe void M37()
    {
        if (C(1))
        {
        } P(2);
    }
    public unsafe void M38()
    {
        if (C(1))
        {
        }
        P(2);
    }
    public unsafe void M39()
    {
        do { } while (C(1)); P(2);
    }
    public unsafe void M40()
    {
        try { } finally { } P(2);
    }
    public unsafe void M41()
    {
        while (C(1)) { }
        P(2);
    }
    public unsafe void M42()
    {
        for (var i = 0; i < 1; i++) { }
        P(2);
    }
    public unsafe void M43()
    {
        for (var i = 0; i < 1; i++) ;
        P(2);
    }
    public unsafe void M44()
    {
        foreach (var x in new[] { 1 }) ;
        P(2);
    }
    public unsafe void M45()
    {
        P(0); if (C(1)) { }
        P(2); //~ MisleadingBodyLikeStatement
    }
    public unsafe void M46()
    {
        { } P(2);
    }
    public unsafe void M47()
    {
        if (C(1)) if (C(2)) { } P(3);
    }
    public unsafe void M48()
    {
        while (C(1)) if (C(2)) ;
        P(3);
    }
    public unsafe void M49()
    {
        fixed (char* z = "a") { } P(3);
    }
    public unsafe void M50()
    {
        while (C(1)) ; // c
        P(2);
    }
    public unsafe void M51()
    {
        if (C(1)) { }
        // c
        P(2);
    }
    public unsafe void M52()
    {
        while (C(1)) ;
        { //~ MisleadingBodyLikeStatement
            P(2);
        }
    }
    public unsafe void M53()
    {
        var i = 0; if (C(1)) { }
        var q = true; if (!q) { P(1); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M54()
    {
        if (C(1)) { }
        { P(2); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M55()
    {
        while (C(1)) { }
        { P(2); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M56()
    {
        P(0);
        if (C(1)) { }
        P(2);
    }
    public unsafe void M57()
    {
        P(0); P(1);
        if (C(1)) { }
        P(2);
    }
    public unsafe void M58()
    {
        P(0); if (C(1)) { P(1); }
        P(2);
    }
    public unsafe void M59()
    {
        P(0); while (C(1)) ;
        P(2); //~ MisleadingBodyLikeStatement
    }
    public unsafe void M60()
    {
        P(0); if (C(1)) P(1);
        P(2);
    }
    public unsafe void M61()
    {
        { if (C(1)) { } P(2); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M62()
    {
        if (C(0)) { using var m = new Ds(); P(2); } //~ MisleadingBodyLikeStatement
    }
    public unsafe void M63()
    {
        using var m = new Ds(); { P(2); } //~ MisleadingBodyLikeStatement
    }
    public async Task M64()
    {
        await using var m = new Da(); P(2);
    }
    public unsafe void M65()
    {
        using var m = new Ds();     // x
        P(2);
    }
    public void L1() { using var m = new Ds(); P(2); } //~ MisleadingBodyLikeStatement
    public void L2() { if (C(1)) { } P(2); } //~ MisleadingBodyLikeStatement
    public void L3() { if (C(1)) { } }
    public void L4() { using var m = new Ds();
        P(2); //~ MisleadingBodyLikeStatement
    }
    public int L5() { using var m = new Ds(); return 1; } //~ MisleadingBodyLikeStatement
    public void L6() { P(1); using var m = new Ds(); P(2); }
    public void L7() { P(1); using var m = new Ds();
        P(2); } //~ MisleadingBodyLikeStatement
    public void L8() {
        using var m = new Ds(); P(2); P(3); }
}
}

namespace S7
{

public class T
{
    private readonly object _l = new();
    private static bool C(int i) => i > Environment.TickCount;
    private static void P(int i) => Console.WriteLine(i);
    public void A(int[] a)
    {
        foreach (var x in a)
        foreach (var y in a)
            P(x + y);
        foreach (var x in a)
        for (var i = 0; i < x; i++) //~ BadChildStatementIndent
            P(i);
        while (C(1))
        foreach (var y in a) //~ BadChildStatementIndent
            P(y);
        using (var m = new MemoryStream())
        foreach (var y in a) //~ BadChildStatementIndent
            P(y + m.ReadByte());
        lock (_l)
        using (var m = new MemoryStream()) //~ BadChildStatementIndent
            P(m.ReadByte());
        if (C(1))
        foreach (var y in a) //~ BadChildStatementIndent
            P(y);
        foreach (var y in a)
        if (C(y)) //~ BadChildStatementIndent
            P(y);
        if (C(1))
        if (C(2)) //~ BadChildStatementIndent
            P(4);
        foreach (var y in a)
        // why
        P(y);
        foreach (var y in a)

        P(y); //~ BadChildStatementIndent
        do
        P(1); //~ BadChildStatementIndent
        while (C(1));
        if (C(1))
            P(1);
        else
        P(2); //~ BadChildStatementIndent
        if (C(1))
            P(1);
        else
        foreach (var y in a) //~ BadChildStatementIndent
            P(y);
        if (C(1))
      P(1); //~ BadChildStatementIndent
        foreach (var y in a)
        try { P(y); } finally { P(1); } //~ BadChildStatementIndent
    }
    public bool B()
    {
        var changed = false; //~ ReplaceWithSingleAssignment.False

        if (C(1))
        {
            changed = true;
        }

        if (C(2)) changed = true;
        return changed;
    }
    public bool D()
    {
        var changed = false;
        P(1);
        if (C(1)) changed = true;
        return changed;
    }
}
}
