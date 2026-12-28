// rules: CompareNonConstrainedGenericWithNull
using System;

namespace More14;

public static class Gen
{
    public static bool A<T>(T t) => t == null; //~ CompareNonConstrainedGenericWithNull
    public static bool B<T>(T t) => t != null; //~ CompareNonConstrainedGenericWithNull
    public static bool C<T>(T t) where T : class => t == null;
    public static bool D<T>(T t) where T : IComparable => t == null; //~ CompareNonConstrainedGenericWithNull
    public static bool E<T, U>(T t, U u) where U : class => t == null && u == null; //~ CompareNonConstrainedGenericWithNull
    public static bool F<T>(T t) { return t == null; } //~ CompareNonConstrainedGenericWithNull
}
