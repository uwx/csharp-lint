// rules: SuggestVarOrType_BuiltInTypes
using System.Collections.Generic;
using System.Linq;
namespace F;
public class A
{
    public bool M(IEnumerable<int> xs) => xs.TryGetNonEnumeratedCount(out int count) && count > 0; //~ SuggestVarOrType_BuiltInTypes
}
