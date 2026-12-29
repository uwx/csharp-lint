// rules: TypeWithSuspiciousEqualityIsUsedInRecord.Global TypeWithSuspiciousEqualityIsUsedInRecord.Local
using System.Collections.Generic;

namespace Records
{
    public record Payload(string Header, int[] Bytes); //~ TypeWithSuspiciousEqualityIsUsedInRecord.Global

    public record Body
    {
        public byte[] Data { get; init; } = new byte[0]; //~ TypeWithSuspiciousEqualityIsUsedInRecord.Global
    }

    public record Fine(string Header, string Body);

    internal record InternalPayload(int[] Values); //~ TypeWithSuspiciousEqualityIsUsedInRecord.Global

    public class Use
    {
        private readonly Dictionary<Payload, int> _cache = new();
        private readonly HashSet<InternalPayload> _seen = new();

        public int Get(Payload payload) => _cache[payload];
        public int Hash(Body body) => body.GetHashCode();
        public bool Same(Payload left, Payload right) => left == right;
        public bool Contains(InternalPayload item) => _seen.Contains(item);
    }

    public class Container
    {
        private record PrivatePayload(int[] Values); //~ TypeWithSuspiciousEqualityIsUsedInRecord.Local

        public void Run()
        {
            var set = new HashSet<PrivatePayload>();
        }
    }
}
