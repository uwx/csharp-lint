// rules: ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToAutoPropertyWithPrivateSetter
namespace F;
public class C
{
    private int _a;
    private int _b;
    private int _c;
    public int A => _a; //~ ConvertToAutoProperty
    public int B => _b; //~ ConvertToAutoPropertyWithPrivateSetter
    public int C => _c; //~ ConvertToAutoPropertyWhenPossible
    public C() { _a = 1; }
    public void Touch() { _b++; }
    public int ReadC() => _c;
}
public ref struct R
{
    private int _pos;
    public int Pos => _pos; //~ ConvertToAutoPropertyWhenPossible
    public void M() { _pos++; }
}
