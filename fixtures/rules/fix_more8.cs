// rules: InheritdocInvalidUsage
namespace More8;

public interface IA { void M(); }
public interface IB { void M(); }

public class Both : IA, IB
{
    /// <inheritdoc /> //~ InheritdocInvalidUsage
    public void M() { }

    /// <summary>Runs.</summary>
    /// <inheritdoc /> //~ InheritdocInvalidUsage
    public void N() { }
}
