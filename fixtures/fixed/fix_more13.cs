// rules: ClassCannotBeInstantiated
using System;

namespace More13;

public class OnlyPrivate
{
    private OnlyPrivate() { }
    public static OnlyPrivate Create() => new();
}

public class Implicit
{
    public Implicit() { }
}

public class Parameterized
{
    private Parameterized(int value) { }
    public static Parameterized Create() => new(1);
}

public sealed class SealedHandle : IDisposable
{
    public SealedHandle() { }
    public void Dispose() { }
}

public class StaticFactory
{
    private StaticFactory() { }
    public static StaticFactory Instance { get; } = new();
}
