// rules: CA2119
namespace More27;

internal interface ISeci
{
    bool Check();
}

public class Sec : ISeci
{
    public virtual bool Check() => true; //~ CA2119
}

public class SecBase : ISeci
{
    public virtual bool Check() => true; //~ CA2119
}

public class Derived : SecBase
{
    public override bool Check() => false; //~ CA2119
}
