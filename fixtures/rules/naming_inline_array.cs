// rules: InconsistentNaming
using System.Runtime.CompilerServices;
namespace F;
[InlineArray(2)]
public struct S
{
    private int t;
}
public struct N
{
    private int t; //~ InconsistentNaming
}
