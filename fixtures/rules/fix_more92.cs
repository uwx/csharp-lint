// rules: NotAccessedPrimaryConstructorParameterCompiler
namespace More92;

public class C(int a, int b) //~ NotAccessedPrimaryConstructorParameterCompiler
{
    public int B() => b;
}

public static class Use
{
    public static int F() => new C(1, 2).B();
}
