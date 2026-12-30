// rules: RedundantVerbatimPrefix
namespace F;
public class A
{
    public int @Value => 1; //~ RedundantVerbatimPrefix
    public void M()
    {
        var @local = @Value; //~ RedundantVerbatimPrefix RedundantVerbatimPrefix
    }
}
