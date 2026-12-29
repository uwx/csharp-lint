// rules: IsExpressionAlwaysFalse IsExpressionAlwaysTrue
sealed class A { }
sealed class B { }
class IsExpressions
{
    bool F(A a) => false;
    bool G(A a) => a != null;
    bool H(A a) => a is A;
    bool I(object o) => o is string;
    bool J(string s) => s != null;
}
