// rules: ReplaceAutoPropertyWithComputedProperty EqualExpressionComparison CS1718 SuspiciousParameterNameInArgumentNullException UnusedLocalFunctionReturnValue UseNullableReferenceTypesAnnotationSyntax CA2101
using System;
using System.Runtime.InteropServices;

namespace More3;

public class Props
{
    public int A => 1;
    public string B => "x";
    public int C { get; set; } = 2;
    public int D => 3;
}

public class Selfs
{
    public bool A(int x) => true;
    public bool B(int x) => false;
    public bool C(int x) => false;
    public bool D(double x) => x == x;
    public bool E(string s) => true;
    public bool F(Money m) => m == m;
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
        if (a == null) throw new ArgumentNullException("a");
        if (b == null) throw new ArgumentNullException(nameof(b));
        if (a == null || b == null) throw new ArgumentNullException("b");
        if (a == null) throw new ArgumentNullException("a");
    }

    public int Local(int n)
    {
        void Result() { _ = n + 1; }
        void WithPrint() { Console.WriteLine(); _ = 5; }
        void Nested(int k) { int Inner() { return k; } _ = Inner(); }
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
    [DllImport("user32", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
    public static extern int MessageBox(string text, int x);

    [DllImport("user32", CharSet = CharSet.Ansi)]
    public static extern int Ansi(string text);

    [DllImport("user32", CharSet = CharSet.Unicode)]
    public static extern int Uni(string text);

    [DllImport("user32")]
    public static extern int Marked([MarshalAs(UnmanagedType.LPWStr)] string text);
}
