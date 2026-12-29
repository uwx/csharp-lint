// rules: StaticMemberInGenericType
namespace F;
public sealed class G<T>
{
    public static readonly G<T> Default = new();
    public static G<T>? Mutable;
    public static readonly int[] Arr = []; //~ StaticMemberInGenericType
    public const int Const = 1;
    public static int Prop { get; set; } //~ StaticMemberInGenericType
    public static int GetOnly { get; } //~ StaticMemberInGenericType
    public static int Expr => 1;
    public static readonly G<int> Other = new(); //~ StaticMemberInGenericType
    public static readonly int Size = typeof(T).GetHashCode();
    private static class Inner
    {
        public static int Value; //~ StaticMemberInGenericType
        public static G<T>? Self;
    }
}
