// rules: SuggestVarOrType_SimpleTypes
namespace F;
public class A
{
    public T M<T>(object? value)
    {
        T typed = value is null ? default! : (T)value; //~ SuggestVarOrType_SimpleTypes
        return typed;
    }
}
