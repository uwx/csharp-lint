// rules: InheritdocConsiderUsage InternalOrPrivateMemberNotDocumented
public interface IBase
{
    /// <summary>Does work.</summary>
    void Work();
}

public class Impl : IBase
{
    /// <inheritdoc />
    /// <summary>My own summary.</summary>
    public void Work() { }

    /// <inheritdoc />
    public override string ToString() => "";

    /// <summary>
    /// 
    /// </summary>
    internal void Hidden() { }

    /// <summary>Documented internal.</summary>
    internal void Shown() { }

    /// <summary>
    /// 
    /// </summary>
    private int _value;

    /// <summary>Field.</summary>
    private int _documented;
}
