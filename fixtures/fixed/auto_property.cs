// rules: ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToAutoPropertyWithPrivateSetter
namespace F;
public class C
{
    public int A { get; private set; }
    public int B { get; private set; }
    public int C { get; private set; }
    public C() { A = 1; }
    public void Touch() { B++; }
    public int ReadC() => C;
}
public ref struct R
{
    public int Pos { get; private set; }
    public void M() { Pos++; }
}
