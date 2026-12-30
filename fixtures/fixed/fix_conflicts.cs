// rules: CS8602 RedundantSuppressNullableWarningExpression UsingStatementResourceInitialization UseObjectOrCollectionInitializer IDE0017 CSharp14OverloadResolutionWithSpanBreakingChange InvokeAsExtensionMember PossiblyImpureMethodCallOnReadonlyVariable FieldCanBeMadeReadOnly.Local CA1861 IDE0064 ClassCannotBeInstantiated MemberCanBePrivate.Global UnassignedField.Compiler RedundantDefaultMemberInitializer
#nullable enable
using System;
using System.IO;
using System.Linq;
using System.Linq.Expressions;

// Rules whose fixes could undo each other.
struct Pick
{
    public bool HasValue;
    public int Value;
}

readonly struct Wide
{
    private readonly int Raw;

    public Wide(int raw) => Raw = raw;

    public bool Matches(Wide other) => Raw == other.Raw;
}

class Frame
{
    private readonly Wide _x;

    public Frame(int x) => _x = new Wide(x);

    public bool Same(Wide other) => _x.Matches(other);
}

static class Conflicts
{
    static void Refine(ref Pick pick) => pick.Value++;

    public static int Struct()
    {
        var pick = new Pick();
        Refine(ref pick);
        if (!pick.HasValue || pick.Value != 0) Refine(ref pick);
        return pick.HasValue ? pick.Value : 0;
    }

    public static long Disposed()
    {
        using var stream = new MemoryStream();
        stream.Position = 0;
        return stream.Length;
    }

    public static Expression<Func<int, bool>> Tree(int[] ids) => x => Enumerable.Contains(ids, x);

    static int Sum(int[] values) => values.Length;

    public static int Arrays() => Sum(values1) + Sum(values2) + Sum(values3);
    private static readonly int[] values1 = new int[] { 1 };

    private static readonly int[] values2 = new int[] { 2 };

    private static readonly int[] values3 = new int[] { 3 };

}

struct Lease
{
    private int _count;

    public Lease(int count) => _count = count;

    public int Take()
    {
        var count = _count;
        this = default;
        return count;
    }
}

class Single
{
    private byte[]? _buffer;

    private Single() { }

    public static Single Create() => new Single();

    public int Size => _buffer?.Length ?? 0;
}
