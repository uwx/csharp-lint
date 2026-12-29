// rules: CS8644 CS9094 CS9095 CS9097 CS9204 CS9268 CS9270
#nullable enable
using System;
using System.Diagnostics.CodeAnalysis;
public interface I1<T> { void M1(); void M2(); }
public class A {}
public class C1 : I1<A?> { public void M1() {} void I1<A?>.M2() {} public virtual void M2() {} }
public class C2 : C1, I1<A> { } //~ CS8644
ref struct S { }
ref struct S2 { public S S; }
public class RefArg
{
    static unsafe void M(ref S p1, ref S2 p2) { p2 = Inner(ref p1); } //~ CS9094
    static unsafe void M2(ref S2 p2, ref S2 q) { q = Inner(ref p2.S); } //~ CS9095
    static S2 Inner(ref S s) => default;
}
public class RefAssign
{
    static unsafe void M(ref Span<int> s)
    {
        Span<int> local = stackalloc int[] { 1 };
        ref Span<int> rL = ref local;
        rL = ref s; //~ CS9097
    }
}
[Experimental(" ")] public class ExpA { }
[Experimental(" ", Message = "message")] public class ExpB { }
[Experimental("EXP001")] public class ExpC { }
public class ExpUse { void M() { _ = new ExpA(); _ = new ExpB(); _ = new ExpC(); } } //~ CS9204 CS9268
namespace MyIntercept
{
    public sealed class InterceptsLocationAttribute : Attribute
    {
        public InterceptsLocationAttribute(string path, int line, int column) { }
    }
}
public class InterceptUse
{
    [MyIntercept.InterceptsLocation("x", 1, 2)] //~ CS9270
    public static void M() { }
}
