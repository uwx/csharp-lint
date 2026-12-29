// rules: CS9073 CS9074
namespace System.Diagnostics.CodeAnalysis
{
    [System.AttributeUsage(System.AttributeTargets.Parameter)]
    public sealed class UnscopedRefAttribute : System.Attribute { }
}
public ref struct R { }
public interface I { void M(ref R r, ref int x); }
public class C : I
{
    public void M([System.Diagnostics.CodeAnalysis.UnscopedRef] ref R r, ref int x) { } //~ CS9074
    public delegate void D(ref R r, ref int x);
    static void F([System.Diagnostics.CodeAnalysis.UnscopedRef] ref R r, ref int x) { }
    void Use() { D d = F; } //~ CS9073
}
