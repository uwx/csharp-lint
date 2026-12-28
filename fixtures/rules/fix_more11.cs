// rules: PossibleNullReferenceException
#nullable disable
namespace More11;

public class Deref
{
    public int A() { string s = null; return s.Length; } //~ PossibleNullReferenceException
    public int B() { string s = null; return (s).Length; } //~ PossibleNullReferenceException
    public int C(string s) { return s.Length; }
    public int D(bool c) { string s = c ? null : "x"; return s.Length; } //~ PossibleNullReferenceException
}
