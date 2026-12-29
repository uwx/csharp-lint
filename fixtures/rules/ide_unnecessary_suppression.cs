// rules: IDE0079 CA1822
using System.Diagnostics.CodeAnalysis;

class Suppressions
{
    private int value;

#pragma warning disable CA1822
    public int Needed(int x) { return x; }
#pragma warning restore CA1822

#pragma warning disable CA1822 //~ IDE0079
    public int UsesValue() { return value; }
#pragma warning restore CA1822

    [SuppressMessage("Performance", "CA1822:Mark members as static")]
    public int Attributed(int x) { return x; }

    [SuppressMessage("Performance", "CA1822:Mark members as static")] //~ IDE0079
    public int UnneededAttribute() { return value; }

#pragma warning disable CA1822 // kept for callers //~ IDE0079
    public int Commented() { return value; }
#pragma warning restore CA1822
}
