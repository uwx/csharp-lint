// rules: CompareNonConstrainedGenericWithNull
using System;

namespace More14;

public static class Gen
{
    public static bool A<T>(T t) => t is null;
    public static bool B<T>(T t) => t is not null;
    public static bool C<T>(T t) where T : class => t == null;
    public static bool D<T>(T t) where T : IComparable => t is null;
    public static bool E<T, U>(T t, U u) where U : class => t is null && u == null;
    public static bool F<T>(T t) { return t is null; }
}
