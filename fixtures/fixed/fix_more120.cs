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
        [return: System.Diagnostics.CodeAnalysis.NotNull]
        public T M() => default!;


        [System.Diagnostics.CodeAnalysis.NotNull]
        public string P { get; set; } = "";

        public void F([System.Diagnostics.CodeAnalysis.NotNull] string s) { }
    }
}
