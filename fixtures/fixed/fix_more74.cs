// rules: PossibleInvalidOperationExceptionCollectionWasModified
using System;
using System.Collections.Generic;

namespace More74;

public static class Loops
{
    public static void F()
    {
        var list = new List<int> { 1, 2 };
        foreach (var x in System.Linq.Enumerable.ToList(list))
        {
            if (x < 10) list.Add(x);
        }
    }
}
