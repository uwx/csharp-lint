// rules: RedundantTypeArgumentsOfMethod
using System.Collections.Generic;
namespace F;
public class A
{
    private static bool Resolve<T>(out T? value) { value = default; return true; }
    private static bool Wrap<T>(out List<T>? value) { value = null; return true; }
    public static void N<T>(T[] array) { }
    public static void M<T>()
    {
        T? x;
        Resolve<T>(out x); //~ RedundantTypeArgumentsOfMethod
        List<T>? list;
        Wrap<T>(out list); //~ RedundantTypeArgumentsOfMethod
        Resolve<T>(out var other);
        Resolve<T>(out _);
        N<int?>([1, 2]);
    }
}
