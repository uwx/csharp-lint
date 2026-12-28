// rules: IDE0260
#nullable enable
namespace More21;

public class Expr
{
    public int Val { get; set; }
    public Expr? Next { get; set; }

    public static bool A(object o) => o is Expr { Val: 1 };
    public static bool B(object o) => o is Expr { Val: > 1 };
    public static bool C(object o) => o is Expr { Next: not null };
    public static bool D(object o) => (o as Expr)?.Next?.Val == 1;
    public static bool E(object o) => (o as Expr) == null;
    public static bool F(object o) => !(o is Expr { Val: 1 });
}
