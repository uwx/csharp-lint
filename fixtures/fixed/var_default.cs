// rules: SuggestVarOrType_SimpleTypes
namespace F;
public class A
{
    public T M<T>(object? value)
    {
        var typed = value is null ? default! : (T)value;
        return typed;
    }
}
