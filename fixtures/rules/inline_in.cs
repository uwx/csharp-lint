// rules: InlineTemporaryVariable
namespace F;
public class A
{
    public static void M<T>(T item)
    {
        T? element = item; //~ InlineTemporaryVariable
        N(in element);
    }
    private static void N<T>(in T? x) { }
}
