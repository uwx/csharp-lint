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
    public readonly int Raw; //~ MemberCanBePrivate.Global

    public Wide(int raw) => Raw = raw;

    public bool Matches(Wide other) => Raw == other.Raw;
}

class Frame
{
    private Wide _x; //~ FieldCanBeMadeReadOnly.Local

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
        return pick!.HasValue ? pick.Value : 0; //~ RedundantSuppressNullableWarningExpression
    }

    public static long Disposed()
    {
        using var stream = new MemoryStream { Position = 0 }; //~ UsingStatementResourceInitialization
        return stream.Length;
    }

    public static Expression<Func<int, bool>> Tree(int[] ids) => x => Enumerable.Contains(ids, x); //~ InvokeAsExtensionMember

    static int Sum(int[] values) => values.Length;

    public static int Arrays() => Sum(new int[] { 1 }) + Sum(new int[] { 2 }) + Sum(new int[] { 3 }); //~ CA1861
}

struct Lease
{
    private int _count; //~ FieldCanBeMadeReadOnly.Local

    public Lease(int count) => _count = count;

    public int Take()
    {
        var count = _count;
        this = default;
        return count;
    }
}

class Single //~ ClassCannotBeInstantiated
{
    private byte[]? _buffer; //~ UnassignedField.Compiler

    private Single() { }

    public static Single Create() => new Single();

    public int Size => _buffer?.Length ?? 0;
}
