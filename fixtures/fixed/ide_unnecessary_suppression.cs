// rules: IDE0079 CA1822
using System.Diagnostics.CodeAnalysis;

class Suppressions
{
    private int value;

#pragma warning disable CA1822
    public int Needed(int x) { return x; }
#pragma warning restore CA1822

    public int UsesValue() { return value; }

    [SuppressMessage("Performance", "CA1822:Mark members as static")]
    public int Attributed(int x) { return x; }

    public int UnneededAttribute() { return value; }

#pragma warning disable CA1822 // kept for callers
    public int Commented() { return value; }
#pragma warning restore CA1822
}
