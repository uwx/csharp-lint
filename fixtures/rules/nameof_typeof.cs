// rules: UseNameOfInsteadOfTypeOf
namespace F;
public class C
{
    public string A => typeof(C).Name; //~ UseNameOfInsteadOfTypeOf
    public string B => typeof(int).Name;
    public string D<T>() => typeof(T).Name;
}
