// rules: MemberCanBePrivate.Global
namespace F;
public class Used
{
    public static readonly Used Default = new();
    public Used() { } //~ MemberCanBePrivate.Global
}
public class Other
{
    public System.Type T => typeof(Used);
}
public class Unused
{
    public Unused() { }
}
