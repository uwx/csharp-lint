// rules: ClassCannotBeInstantiated
using System;

namespace More13;

public class OnlyPrivate //~ ClassCannotBeInstantiated
{
    private OnlyPrivate() { }
    public static OnlyPrivate Create() => new();
}

public class Implicit //~ ClassCannotBeInstantiated
{
    Implicit() { }
}

public class Parameterized //~ ClassCannotBeInstantiated
{
    private Parameterized(int value) { }
    public static Parameterized Create() => new(1);
}

public sealed class SealedHandle : IDisposable //~ ClassCannotBeInstantiated
{
    private SealedHandle() { }
    public void Dispose() { }
}

public class StaticFactory //~ ClassCannotBeInstantiated
{
    private StaticFactory() { }
    public static StaticFactory Instance { get; } = new();
}
