// rules: CS1957
namespace More
{
    public class Base<T, S>
    {
        public virtual string Test(out T x) { x = default!; return ""; }
        public virtual void Test(ref S x) { }
    }

    public class Derived : Base<int, int>
    {
        public override string Test(out int x) { x = 0; return ""; } //~ CS1957
    }
}
