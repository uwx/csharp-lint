// rules: CA2257
using System;

namespace System.Runtime.CompilerServices
{
    [AttributeUsage(AttributeTargets.Interface)]
    public sealed class DynamicInterfaceCastableImplementationAttribute : Attribute { }
}

namespace More71
{
    using System.Runtime.CompilerServices;

    [DynamicInterfaceCastableImplementation]
    public interface IImpl
    {
        void M() { } //~ CA2257
        int P => 1; //~ CA2257
    }
}
