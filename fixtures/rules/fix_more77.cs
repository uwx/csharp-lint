// rules: PartialMethodWithSinglePart
namespace More77;

public partial class Pa
{
    partial void A(); //~ PartialMethodWithSinglePart
    partial void B(string? a); //~ PartialMethodWithSinglePart
}
