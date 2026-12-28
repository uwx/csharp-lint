// rules: ConstantConditionalAccessQualifier
#nullable enable
namespace More39;

public class C
{
    public int F()
    {
        var a = "abc"?.Length; //~ ConstantConditionalAccessQualifier
        var b = new object()?.GetHashCode(); //~ ConstantConditionalAccessQualifier
        var c = "abc"?.Trim(); //~ ConstantConditionalAccessQualifier
        return a.GetValueOrDefault() + b.GetValueOrDefault() + (c?.Length ?? 0);
    }
}
