// rules: MoveToExistingPositionalDeconstructionPattern
namespace F;
public record R(bool A, int B);
public class C
{
    public bool M(R r) => r is (true, 1);
}
