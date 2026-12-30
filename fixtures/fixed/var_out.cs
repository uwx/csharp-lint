// rules: SuggestVarOrType_BuiltInTypes
using System.Collections.Generic;
using System.Linq;
namespace F;
public class A
{
    public bool M(IEnumerable<int> xs) => xs.TryGetNonEnumeratedCount(out var count) && count > 0;
}
