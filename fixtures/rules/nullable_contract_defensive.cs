// rules: ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
#nullable enable
using System.Diagnostics;
namespace F;
public class A
{
    public void M(string s)
    {
        if (s == null) { } //~ ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
        Debug.Assert(s != null);
    }
}
public struct S
{
    public string F;
    public bool IsNull => F == null;
}
