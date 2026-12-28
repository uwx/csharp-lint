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
        public bool Equals(Point? other) => true;
        public int Hash() => 1;
    }

    public class SealedPoint : IEquatable<SealedPoint>
    {
        public bool Equals(SealedPoint? other) => true;
    }

    [CannotApplyEqualityOperator]
    public class Money
    {
        public int Value;
    }

    public static class Compare
    {
        public static bool Eq(Money a, Money b) => object.Equals(a, b);
        public static bool Ne(Money a, Money b) => !object.Equals(a, b);
        public static bool Null(Money? a) => a == null;
        public static bool Mixed(Money a, Money b) => object.Equals(a, b) && a.Value == b.Value;
    }
}
