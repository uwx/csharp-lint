// rules: PreferConcreteValueOverDefault
namespace F;
public class A
{
    public void M(out string? s, out decimal d, out object? o)
    {
        s = null;
        d = 0;
        o = null;
    }
}
