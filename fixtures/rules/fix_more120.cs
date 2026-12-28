// rules: UseNullableAttributesSupportedByCompiler
using System;
using JetBrains.Annotations;

namespace JetBrains.Annotations
{
    public class NotNullAttribute : Attribute { }
}

namespace More120
{
    public class C<T>
    {
        [NotNull] //~ UseNullableAttributesSupportedByCompiler
        public T M() => default!;


        [NotNull] //~ UseNullableAttributesSupportedByCompiler
        public string P { get; set; } = "";

        public void F([NotNull] string s) { } //~ UseNullableAttributesSupportedByCompiler
    }
}
