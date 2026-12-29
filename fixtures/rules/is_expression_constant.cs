// rules: IsExpressionAlwaysFalse IsExpressionAlwaysTrue
sealed class A { }
sealed class B { }
class IsExpressions
{
    bool F(A a) => a is B; //~ IsExpressionAlwaysFalse
    bool G(A a) => a is object; //~ IsExpressionAlwaysTrue
    bool H(A a) => a is A;
    bool I(object o) => o is string;
    bool J(string s) => s is object; //~ IsExpressionAlwaysTrue
}
