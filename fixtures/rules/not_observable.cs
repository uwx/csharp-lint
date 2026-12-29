// rules: NotObservableAnnotationRedundancy
using JetBrains.Annotations;
namespace JetBrains.Annotations
{
    public sealed class NotNullAttribute : System.Attribute { }
    public sealed class CanBeNullAttribute : System.Attribute { }
}
class Person
{
    [NotNull]
    [field: NotNull] //~ NotObservableAnnotationRedundancy
    public string Name { get; } = "Alice";
    [field: CanBeNull] //~ NotObservableAnnotationRedundancy
    public string? Other { get; set; }
}
