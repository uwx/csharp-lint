// rules: StaticMemberInGenericType
namespace F;
public sealed class G<T>
{
    public static readonly G<T> Default = new();
    public static G<T>? Mutable;
    public static readonly int[] Arr = [];
    public const int Const = 1;
    public static int Prop { get; set; }
    public static int GetOnly { get; }
    public static int Expr => 1;
    public static readonly G<int> Other = new();
    public static readonly int Size = typeof(T).GetHashCode();
    private static class Inner
    {
        public static int Value;
        public static G<T>? Self;
    }
}
