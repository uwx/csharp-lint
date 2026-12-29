// rules: NullnessAnnotationConflictWithJetBrainsAnnotations
using System;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NotNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class ItemNotNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class ItemCanBeNullAttribute : Attribute { }
}

#nullable disable
namespace NullnessJb
{
    using JetBrains.Annotations;

    public class Base
    {
        [CanBeNull] public virtual string GetText() => "";
        [NotNull] public virtual string GetName() => "";
        [ItemNotNull] public virtual string[] GetItems() => new string[0];
        [ItemCanBeNull] public virtual string[] GetMaybeItems() => new string[0];
        public virtual void Take([NotNull] string value) { }
    }
}

#nullable enable
namespace NullnessJb
{
    using JetBrains.Annotations;

    public class Derived : Base
    {
        public override string GetText() => ""; //~ NullnessAnnotationConflictWithJetBrainsAnnotations
        public override string? GetName() => ""; //~ NullnessAnnotationConflictWithJetBrainsAnnotations
        public override string?[] GetItems() => new string?[0]; //~ NullnessAnnotationConflictWithJetBrainsAnnotations
        public override string[] GetMaybeItems() => new string[0]; //~ NullnessAnnotationConflictWithJetBrainsAnnotations
        public override void Take(string? value) { } //~ NullnessAnnotationConflictWithJetBrainsAnnotations
    }
}
