// rules: UseNameOfInsteadOfTypeOf
namespace F;
public class C
{
    public string A => nameof(C);
    public string B => typeof(int).Name;
    public string D<T>() => typeof(T).Name;
}
