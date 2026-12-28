// rules: OperatorWithoutMatchedCheckedOperator
namespace More62;

public struct Op1
{
    public static Op1 operator checked ++(Op1 a) => a;
    public static Op1 operator ++(Op1 a) => a;
    public static Op1 operator *(Op1 a, Op1 b) => a;
    public static Op1 operator checked *(Op1 a, Op1 b) => a;
    public static Op1 operator %(Op1 a, Op1 b) => a;
}
