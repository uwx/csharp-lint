// rules: SYSLIB1057
using System;
using System.Runtime.InteropServices;

namespace System.Runtime.InteropServices.Marshalling
{
    public enum MarshalMode { Default }
    public sealed class CustomMarshallerAttribute : Attribute
    {
        public CustomMarshallerAttribute(Type managed, MarshalMode mode, Type marshaller) { }
    }
}

namespace More101
{
    using System.Runtime.InteropServices.Marshalling;

    [CustomMarshaller(typeof(int), MarshalMode.Default, typeof(Ma1))] //~ SYSLIB1057
    public static class Ma1 { }
}
