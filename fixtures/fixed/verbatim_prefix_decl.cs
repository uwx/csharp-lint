// rules: RedundantVerbatimPrefix
namespace F;
public class A
{
    public int Value => 1;
    public void M()
    {
        var local = Value;
    }
}
