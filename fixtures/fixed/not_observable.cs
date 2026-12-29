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
    public string Name { get; } = "Alice";
    public string? Other { get; set; }
}
