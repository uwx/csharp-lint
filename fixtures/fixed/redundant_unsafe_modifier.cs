// rules: RedundantUnsafeContext
namespace F;
public class A
{
    public int M() { return 1; }
    public unsafe int N(int* p) { return *p; }
}
