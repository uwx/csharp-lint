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
        var _ = M();
        _ = M(); //~ AssignmentInsteadOfDiscard
        Console.WriteLine(_);
    }

    public static void Values(int? q)
    {
        if (q == null)
        {
            Use(q.Value); //~ PossibleInvalidOperationException
        }
        int? n = null;
        Use(n.Value); //~ PossibleInvalidOperationException
        Use(q.GetValueOrDefault());
    }
}
