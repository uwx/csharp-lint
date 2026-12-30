// rules: PropertyCanBeMadeInitOnly.Global
namespace F;
public class A
{
    public int this[int i]
    {
        get => i;
        set { } //~ PropertyCanBeMadeInitOnly.Global
    }
    public static A Create() { var a = new A { [0] = 1 }; _ = a[0]; return a; }
}
