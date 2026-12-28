// rules: IDE0290
namespace P
{
    public class Point(int x, int y)
    {
        private readonly int _x = x;
        private readonly int _y = y;

        public int Sum => _x + _y;
    }

    public class Base
    {
        protected Base(string name) { }
    }

    public class Derived(string name) : Base(name)
    {
    }

    internal class Hidden
    {
        internal Hidden(int value)
        {
            Value = value;
        }

        internal int Value { get; }
    }
}
