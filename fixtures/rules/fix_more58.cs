// rules: FieldHidesInterfacePropertyWithDefaultImplementation
namespace More58;

public interface IHas
{
    int Stat { get => 2; }
}

public class H1 : IHas
{
    private int Stat; //~ FieldHidesInterfacePropertyWithDefaultImplementation
    public int G() => Stat;
}
