// rules: RedundantCallerArgumentExpressionDefaultValue
using System.Runtime.CompilerServices;
namespace F;
public static class A
{
    public static void M(object? x, [CallerArgumentExpression("x")] string? name = null) { }
    public static void Call(object? items)
    {
        M(items, nameof(items)); //~ RedundantCallerArgumentExpressionDefaultValue
    }
}
