// rules: CA2256
using System.Runtime.InteropServices;

namespace More31;

public interface IDynBase
{
    void M();
    int P { get; }
}

[DynamicInterfaceCastableImplementation]
public interface IDyn2 : IDynBase
{
    void IDynBase.M() { }

    int IDynBase.P { get => throw new System.NotImplementedException(); }
}

[DynamicInterfaceCastableImplementation]
public interface IDyn3 : IDynBase
{
    void IDynBase.M() { }
    int IDynBase.P => 1;
}
