// rules: AnnotationConflictInHierarchy AnnotationRedundancyInHierarchy
using System;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NotNullAttribute : Attribute { }
}

namespace More46
{
    using JetBrains.Annotations;

    public class Base
    {
        [NotNull]
        public virtual string A() => "";
        [CanBeNull]
        public virtual string? B() => null;
    }

    public class Derived : Base
    {
        [CanBeNull] //~ AnnotationConflictInHierarchy
        public override string? A() => null;
        [CanBeNull] //~ AnnotationRedundancyInHierarchy
        public override string? B() => null;
    }
}
