// rules: ConvertIfToOrExpression DuplicatedChainedIfBodies DuplicatedSwitchSectionBodies HeuristicUnreachableCode LoopVariableIsNeverChangedInsideLoop SeparateLocalFunctionsWithJumpStatement SpecifyACultureInStringConversionExplicitly VariableHidesOuterVariable VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus2;

public class Lop
{
    private bool _f = true;
    private static bool Cond(int i) => i > 1;
    public void L(bool p, int n)
    {
        var w1 = Cond(n); while (w1) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var w2 = Cond(n); while (!w2) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var w3 = Cond(n); while (w3) { if (Cond(1)) w3 = false; }
        while (p) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        while (_f) { Console.WriteLine(); }
        var w4 = n; while (w4 > 1) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var w5 = Cond(n); do { Console.WriteLine(); } while (w5); //~ LoopVariableIsNeverChangedInsideLoop
        var w6 = Cond(n); while (w6) { if (Cond(2)) break; } //~ LoopVariableIsNeverChangedInsideLoop
        var w7 = Cond(n); while (w7) { Action a = () => w7 = false; a(); }
        var w8 = n; for (; w8 < 3;) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var w9 = n; while (w9 > 1 && Cond(3)) { Console.WriteLine(); }
        for (var i = 0; i < n; ) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var w10 = n; while (w10 < p.GetHashCode()) { n++; }
    }
}

public class Sep
{
    private static bool Cond(int i) => i > 1;
    public void S1() { Console.WriteLine(); void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S2() { while (Cond(1)) { A(); } void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S3() { if (Cond(1)) { A(); } void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S4() { foreach (var x in "a") { A(); } void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S5() { A(); return; void A() { } }
    public void S6() { A(); B(); void A() { } void B() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public int S7() { var r = 1; void A() { } A(); return r; }
    public void S8() { try { A(); } finally { Console.WriteLine(); } void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S9() { void A() { } A(); }
    public void S10() { if (Cond(1)) { A(); void A() { } } }
    public void S11() { foreach (var x in "a") { A(); void A() { } } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S12() { using (new MemoryStream()) { A(); } void A() { } } //~ SeparateLocalFunctionsWithJumpStatement
    public void S13() { while (true) { A(); } void A() { } }
    public void S14()
    {
        A();

        void A() { } //~ SeparateLocalFunctionsWithJumpStatement
    }
}

public class Hid
{
    private int _fld;
    public void H(int p, List<int> l)
    {
        var v1 = 1; Func<int, int> f1 = v1 => v1; Console.WriteLine(f1(v1)); //~ VariableHidesOuterVariable
        Func<int, int> f2 = p => p; Console.WriteLine(f2(p)); //~ VariableHidesOuterVariable
        Func<int, Func<int, int>> f3 = a => a => a; Console.WriteLine(f3); //~ VariableHidesOuterVariable
        foreach (var it in l) { Func<int, int> f4 = it => it; Console.WriteLine(f4(it)); } //~ VariableHidesOuterVariable
        Func<int, int> f5 = _fld => _fld; Console.WriteLine(f5(1));
        void Loc(int p) { Console.WriteLine(p); } Loc(1); //~ VariableHidesOuterVariable
        Func<int, int> f6 = x => { var p = 1; return p + x; }; Console.WriteLine(f6(1)); //~ VariableHidesOuterVariable
        Func<int, int> f7 = late => late; var late = 1; Console.WriteLine(f7(late));
        var q = from l in l where l > 1 select l; Console.WriteLine(q); //~ VariableHidesOuterVariable
        void Loc2() { var v1 = 2; Console.WriteLine(v1); } Loc2(); //~ VariableHidesOuterVariable
        Func<int, int> f8 = delegate(int v1) { return v1; }; Console.WriteLine(f8(1)); //~ VariableHidesOuterVariable
        if (l.Count is var pat) { Func<int, int> f9 = pat => pat; Console.WriteLine(f9(pat)); } //~ VariableHidesOuterVariable
        Func<int, int, int> f10 = (p, v1) => p + v1; Console.WriteLine(f10(1, 2)); _fld++; //~ VariableHidesOuterVariable
    }
}

public class Dup
{
    private static void A() { } private static void B() { }
    public int D(int x, bool c, bool d, bool e)
    {
        if (c) A(); else if (d) A(); //~ DuplicatedChainedIfBodies
        if (c) { A(); } else if (d) { A(); } else B(); //~ DuplicatedChainedIfBodies
        if (c) A(); else if (d) B(); else if (e) A();
        if (c) A(); else if (d) A(); else A(); //~ DuplicatedChainedIfBodies
        if (c) A(); else A();
        if (c) { } else if (d) { }
        if (c) { A(); B(); } else if (d) { A(); B(); } //~ DuplicatedChainedIfBodies
        if (c) return 1; else if (d) return 1;
        if (c) return 1; else if (d) return 2; else if (e) return 2;
        if (c) { A(); /* one */ } else if (d) { A(); /* two */ }
        if (c) A(); else if (d) A(); else if (e) A(); //~ DuplicatedChainedIfBodies
        switch (x) { case 1: A(); break; case 2: A(); break; } //~ DuplicatedSwitchSectionBodies
        switch (x) { case 1: A(); break; case 2: B(); break; case 3: A(); break; }
        switch (x) { case 1: break; case 2: break; } //~ DuplicatedSwitchSectionBodies
        switch (x) { case 1: A(); break; default: A(); break; } //~ DuplicatedSwitchSectionBodies
        switch (x) { case 1: return 1; case 2: return 1; case 3: return 2; case 4: return 2; } //~ DuplicatedSwitchSectionBodies
        switch (x) { case 1: A(); break; case 2: A(); break; case 3: A(); break; } //~ DuplicatedSwitchSectionBodies
        return 0;
    }
}

public class Unr
{
    private static bool Cond(int i) => i > 1;
    public void U(int n)
    {
        var a = true; if (!a) { Console.WriteLine(1); Console.WriteLine(2); }
        var b = false; if (b) Console.WriteLine(3);
        var c = true; if (c) Console.WriteLine(4); else Console.WriteLine(5);
        var d = false; if (Cond(n)) d = true; if (d) Console.WriteLine(6); //~ ConvertIfToOrExpression
        var e = false; if (e && Cond(n)) Console.WriteLine(7);
        var f = false; while (f) { Console.WriteLine(8); } //~ LoopVariableIsNeverChangedInsideLoop
        var g = false; g = false; if (g) { Console.WriteLine(9); }
        var h = 1; if (h == 2) { Console.WriteLine(10); }
        object? o = null; if (o != null) { Console.WriteLine(11); }
        var i = false; if (i) { }
        const bool k = false; if (k) { Console.WriteLine(12); } //~ HeuristicUnreachableCode
        var m = false; if (m) { Console.WriteLine(13); } else { Console.WriteLine(14); }
        bool q; q = false; if (q) { Console.WriteLine(15); }
    }
}

public class Ors2
{
    private bool _f; private static bool Cond(int i) => i > 1;
    public bool R(bool p, int x, Ors2 o)
    {
        _f = Cond(x); if (Cond(x + 1)) _f = true; //~ ConvertIfToOrExpression
        p = Cond(x); if (Cond(x + 1)) p = true; //~ ConvertIfToOrExpression
        o._f = Cond(x); if (Cond(x + 1)) o._f = true; //~ ConvertIfToOrExpression
        bool b1 = Cond(x), b2 = Cond(x); if (Cond(x + 1)) b2 = true;
        bool b3 = Cond(x), b4 = Cond(x); if (Cond(x + 1)) b3 = true;
        var b5 = Cond(x); if (!b5 && Cond(x + 1)) b5 = true;
        var b6 = Cond(x); if (Cond(x + 1)) b6 = false;
        var b7 = Cond(x); if (Cond(x + 1)) b7 |= true;
        bool? b8 = Cond(x); if (Cond(x + 1)) b8 = true;
        return b1 | b2 | b3 | b4 | b5 | b6 | b7 | (b8 ?? false) | p;
    }
    public void Cv(double d, float f, decimal m, DateTime t, int i, object b, double? n, Half h)
    {
        Console.WriteLine(Convert.ToString(f)); Console.WriteLine(); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(Convert.ToString(m)); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(Convert.ToString(t)); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(Convert.ToString(i));
        Console.WriteLine(Convert.ToString(b));
        Console.WriteLine(n?.ToString());
        Console.WriteLine($"{d.ToString()}"); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine("a" + d.ToString()); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(d.ToString(null, null));
        Console.WriteLine(t.ToString() + h); //~ SpecifyACultureInStringConversionExplicitly
    }
}

public interface II { void Im(); }
public class Vb : II { public virtual void Im() { } public virtual void Own() { } public void Go() { Im(); Own(); Ov(1); Ov(""); } public virtual void Ov(int i) { } public virtual void Ov(string s) { } } //~ VirtualMemberNeverOverridden.Global
public class Vd : Vb { public override void Ov(int i) => Console.WriteLine(i); }
public sealed class Vs { public void Q() { new Vd().Go(); II i = new Vd(); i.Im(); } }
