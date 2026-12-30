// rules: UnusedParameter.Local
namespace System.Runtime.CompilerServices
{
    public sealed class InterpolatedStringHandlerAttribute : System.Attribute { }
}
namespace System.Runtime.Serialization
{
    public class SerializationInfo { }
    public struct StreamingContext { }
}
namespace F
{
    [System.Runtime.CompilerServices.InterpolatedStringHandler]
    public struct H
    {
        public H(int literalLength, int formattedCount) { }
    }
    public class S
    {
        protected S(System.Runtime.Serialization.SerializationInfo info, System.Runtime.Serialization.StreamingContext context) { }
    }
}
