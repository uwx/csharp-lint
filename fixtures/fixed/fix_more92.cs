// rules: NotAccessedPrimaryConstructorParameterCompiler
namespace More92;

public class C(int b)
{
    public int B() => b;
}

public static class Use
{
    public static int F() => new C(2).B();
}
