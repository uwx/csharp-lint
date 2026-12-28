// rules: TypeWithSuspiciousEqualityIsUsedInRecord.Global TypeWithSuspiciousEqualityIsUsedInRecord.Local
namespace More
{
    public record Payload(string Header, int[] Bytes); //~ TypeWithSuspiciousEqualityIsUsedInRecord.Global

    record PrivatePayload(int[] Bytes); //~ TypeWithSuspiciousEqualityIsUsedInRecord.Local
}
