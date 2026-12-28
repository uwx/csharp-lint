// rules: ConstantConditionalAccessQualifier
#nullable enable
namespace More39;

public class C
{
    public int F()
    {
        var a = ((System.Nullable<int>)"abc".Length);
        var b = ((System.Nullable<int>)new object().GetHashCode());
        var c = ((string?)"abc".Trim());
        return a.GetValueOrDefault() + b.GetValueOrDefault() + (c?.Length ?? 0);
    }
}
