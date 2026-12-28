// rules: PossibleStructMemberModificationOfNonVariableStruct
namespace More66;

public interface IHasCount
{
    int Count { get; set; }
}

public class Example<T> where T : IHasCount
{
    private readonly T value = default!;
    public void Set() { value.Count = 1; } //~ PossibleStructMemberModificationOfNonVariableStruct
}
