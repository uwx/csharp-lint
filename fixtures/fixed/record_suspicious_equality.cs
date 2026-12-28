// rules: TypeWithSuspiciousEqualityIsUsedInRecord.Global TypeWithSuspiciousEqualityIsUsedInRecord.Local
namespace More
{
    public record Payload(string Header, int[] Bytes);

    record PrivatePayload(int[] Bytes);
}
