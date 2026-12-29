// rules: IntroduceOptionalParameters.Global
namespace F;
public sealed class A
{
    public A() : this(1, 2) { }
    public A(int x, int y) { }
}
public sealed class C
{
    public C(int x) : this(x, 2) { } //~ IntroduceOptionalParameters.Global
    public C(int x, int y) { }
}
