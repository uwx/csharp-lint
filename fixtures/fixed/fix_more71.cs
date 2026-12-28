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
        static void M() { }
        static int P => 1;
    }
}
