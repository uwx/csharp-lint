// rules: RedundantCast
namespace F;
public class A
{
    private static void N(object? o) { }
    public void M<T>(T value)
    {
        N((object?)value); //~ RedundantCast
    }
}
