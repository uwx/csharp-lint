// rules: InheritdocInvalidUsage
namespace More8;

public interface IA { void M(); }
public interface IB { void M(); }

public class Both : IA, IB
{
    public void M() { }

    /// <summary>Runs.</summary>
    public void N() { }
}
