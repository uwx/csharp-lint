// rules: CA2119
namespace More27;

internal interface ISeci
{
    bool Check();
}

public class Sec : ISeci
{
    public bool Check() => true;
}

public class SecBase : ISeci
{
    public virtual bool Check() => true;
}

public class Derived : SecBase
{
    public override bool Check() => false;
}
