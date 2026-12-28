// rules: AssignmentInsteadOfDiscard PossibleInvalidOperationException
#nullable disable
using System;

namespace More37;

public static class Nulls
{
    private static void Use(int x) { }
    private static int M() => 1;

    public static void Discard()
    {
        var value = M();
        value = M();
        Console.WriteLine(value);
    }

    public static void Values(int? q)
    {
        if (q == null)
        {
            Use(q.GetValueOrDefault());
        }
        int? n = null;
        Use(n.GetValueOrDefault());
        Use(q.GetValueOrDefault());
    }
}
