// rules: ConvertIfStatementToReturnStatement
namespace F;
public class A
{
    private static bool Try(int k, out int v) { v = 0; return true; }
    private static string? G() => null;
    public string? M() { if (G() is not null) return G(); return null; }
    public int N(int k) { return Try(k, out int v) ? v : 0; }
    public int[] C(bool ok) { if (ok) return []; return [1]; }
    public string? L(int[] xs) { if (Array.Exists(xs, i => i > 0)) return G(); return null; }
    public int R(int k) { if (!Try(k, out int v)) return 0; return v; }
}
