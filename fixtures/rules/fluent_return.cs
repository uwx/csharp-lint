// rules: UnusedMethodReturnValue.Global
namespace F;
public class A
{
    public A() { Append(); NotFluent(); }
    public A Append() { return this; }
    public int NotFluent() { return 1; } //~ UnusedMethodReturnValue.Global
}
