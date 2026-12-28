// rules: CanReplaceCastWithTypeArgument
using System;
using System.Collections.Generic;

namespace More56;

public class Casts
{
    private static void Go<T>(T value) { Console.WriteLine(value); }
    private static void Go2<T>(T value) { Console.WriteLine(value); }
    private static void Two<T, U>(T value, U other) { Console.WriteLine(value); Console.WriteLine(other); }

    public static void Run(List<int> l)
    {
        Go((IEnumerable<int>)l); //~ CanReplaceCastWithTypeArgument
        Go2((object)"a"); //~ CanReplaceCastWithTypeArgument
        Two((IEnumerable<int>)l, 1); //~ CanReplaceCastWithTypeArgument
    }
}
