// rules: InheritdocInvalidUsage
namespace More8;

public interface IA { void M(); }
public interface IB { void M(); }

public class Both : IA, IB
{
    /// <inheritdoc />
    public void M() { }

    /// <summary>Runs.</summary>
    /// <inheritdoc />
    public void N() { }
}
