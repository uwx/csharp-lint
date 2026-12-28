// rules: CA1033 CannotApplyEqualityOperatorToType
using System;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.Class | AttributeTargets.Struct)]
    public sealed class CannotApplyEqualityOperatorAttribute : Attribute { }
}

namespace More6
{
    using JetBrains.Annotations;

    public class Point : IEquatable<Point>
    {
        bool IEquatable<Point>.Equals(Point? other) => true; //~ CA1033
        public int Hash() => 1;
    }

    public class SealedPoint : IEquatable<SealedPoint>
    {
        bool IEquatable<SealedPoint>.Equals(SealedPoint? other) => true; //~ CA1033
    }

    [CannotApplyEqualityOperator]
    public class Money
    {
        public int Value;
    }

    public static class Compare
    {
        public static bool Eq(Money a, Money b) => a == b; //~ CannotApplyEqualityOperatorToType
        public static bool Ne(Money a, Money b) => a != b; //~ CannotApplyEqualityOperatorToType
        public static bool Null(Money? a) => a == null;
        public static bool Mixed(Money a, Money b) => a == b && a.Value == b.Value; //~ CannotApplyEqualityOperatorToType
    }
}
