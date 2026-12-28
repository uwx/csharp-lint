// rules: ReplaceAutoPropertyWithComputedProperty EqualExpressionComparison CS1718 SuspiciousParameterNameInArgumentNullException UnusedLocalFunctionReturnValue UseNullableReferenceTypesAnnotationSyntax CA2101
using System;
using System.Runtime.InteropServices;

namespace More3;

public class Props
{
    public int A { get; } = 1; //~ ReplaceAutoPropertyWithComputedProperty
    public string B { get; } = "x"; //~ ReplaceAutoPropertyWithComputedProperty
    public int C { get; set; } = 2;
    public int D => 3;
}

public class Selfs
{
    public bool A(int x) => x == x; //~ CS1718 EqualExpressionComparison
    public bool B(int x) => x != x; //~ CS1718 EqualExpressionComparison
    public bool C(int x) => x < x; //~ CS1718 EqualExpressionComparison
    public bool D(double x) => x == x;
    public bool E(string s) => s == s; //~ CS1718 EqualExpressionComparison
    public bool F(Money m) => m == m; //~ CS1718 EqualExpressionComparison
}

public struct Money
{
    public int Value;
    public static bool operator ==(Money a, Money b) => a.Value == b.Value;
    public static bool operator !=(Money a, Money b) => a.Value != b.Value;
    public override bool Equals(object? o) => false;
    public override int GetHashCode() => Value;
}

public class Guards
{
    public void A(string a, string b)
    {
        if (a == null) throw new ArgumentNullException("b"); //~ SuspiciousParameterNameInArgumentNullException
        if (b == null) throw new ArgumentNullException(nameof(a)); //~ SuspiciousParameterNameInArgumentNullException
        if (a == null || b == null) throw new ArgumentNullException("b");
        if (a == null) throw new ArgumentNullException("a");
    }

    public int Local(int n)
    {
        int Result() { return n + 1; } //~ UnusedLocalFunctionReturnValue
        int WithPrint() { Console.WriteLine(); return 5; } //~ UnusedLocalFunctionReturnValue
        int Nested(int k) { int Inner() { return k; } return Inner(); } //~ UnusedLocalFunctionReturnValue
        Result();
        WithPrint();
        Nested(1);
        return 0;
    }
}

public class CanBeNullAttribute : Attribute { }

public class Nulls
{
    [System.Diagnostics.CodeAnalysis.NotNull] public string? A { get; set; }
    public void F([System.Diagnostics.CodeAnalysis.NotNull] string? a, [CanBeNull] string b) { }
    public void G([System.Diagnostics.CodeAnalysis.NotNull] string a) { }
}

internal static class Native
{
    [DllImport("user32")] //~ CA2101
    public static extern int MessageBox(string text, int x);

    [DllImport("user32", CharSet = CharSet.Ansi)] //~ CA2101
    public static extern int Ansi(string text);

    [DllImport("user32", CharSet = CharSet.Unicode)]
    public static extern int Uni(string text);

    [DllImport("user32")]
    public static extern int Marked([MarshalAs(UnmanagedType.LPWStr)] string text);
}
