// rules: OperatorIsCanBeUsed
namespace F;
public class Base { }
public sealed class Sealed { }
public class A
{
    public void M(object o)
    {
        if (o.GetType() == typeof(Sealed)) { } //~ OperatorIsCanBeUsed
        if (o.GetType() != typeof(Base)) { }
    }
}
