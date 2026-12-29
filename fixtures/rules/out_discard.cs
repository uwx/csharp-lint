// rules: OutParameterValueIsAlwaysDiscarded.Global
namespace F;
public class A
{
    public bool TryGet(out int value) { value = 0; return true; } //~ OutParameterValueIsAlwaysDiscarded.Global
    public bool Keep(out int value) { value = 0; return true; }
    public void M() { TryGet(out _); Keep(out int x); System.Console.WriteLine(x); }
}
