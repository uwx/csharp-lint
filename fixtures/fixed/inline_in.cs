// rules: InlineTemporaryVariable
namespace F;
public class A
{
    public static void M<T>(T item)
    {
        N(in item);
    }
    private static void N<T>(in T? x) { }
}
