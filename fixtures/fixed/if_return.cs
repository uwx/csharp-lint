// rules: ConvertIfStatementToReturnStatement
namespace F;
public class A
{
    private static bool Try(int k, out int v) { v = 0; return true; }
    private static string? G() => null;
    public string? M() { return G() is not null ? G() : null; }
    public int N(int k) { return Try(k, out int v) ? v : 0; }
    public int[] C(bool ok) { if (ok) return []; return [1]; }
    public string? L(int[] xs) { return Array.Exists(xs, i => i > 0) ? G() : null; }
    public int R(int k) { return !Try(k, out int v) ? 0 : v; }
}
