// rules: AssignmentIsFullyDiscarded GenericEnumeratorNotDisposed
using System;
using System.Collections.Generic;

namespace More44;

public static class Enums
{
    public static void Run()
    {
        int a = 0, b = 0;
        (_, _) = (1, 2); //~ AssignmentIsFullyDiscarded
        var e = ((IEnumerable<int>)new List<int>()).GetEnumerator(); //~ GenericEnumeratorNotDisposed
        e.MoveNext();
        Console.WriteLine(a + b + e.Current);
    }
}
