// rules: InheritdocConsiderUsage InternalOrPrivateMemberNotDocumented
public interface IBase
{
    /// <summary>Does work.</summary>
    void Work();
}

public class Impl : IBase
{
    /// <summary>My own summary.</summary>
    public void Work() { } //~ InheritdocConsiderUsage

    /// <inheritdoc />
    public override string ToString() => "";

    internal void Hidden() { } //~ InternalOrPrivateMemberNotDocumented

    /// <summary>Documented internal.</summary>
    internal void Shown() { }

    private int _value; //~ InternalOrPrivateMemberNotDocumented

    /// <summary>Field.</summary>
    private int _documented;
}
