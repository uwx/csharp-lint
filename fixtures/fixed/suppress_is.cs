// rules: SuppressNullableWarningExpressionAsInvertedIsExpression
#nullable enable
class SuppressIs
{
    bool F(object? value) => value is not string;
    bool G(string s) => s! is string;
    bool H(object? value) => value! is not null;
}
