// rules: RedundantUnsafeContext
namespace F;
public class A
{
    public unsafe int M() { return 1; } //~ RedundantUnsafeContext
    public unsafe int N(int* p) { return *p; }
}
