// rules: IDE0290
namespace P
{
    public class Point
    {
        private readonly int _x;
        private readonly int _y;

        public Point(int x, int y) //~ IDE0290
        {
            _x = x;
            _y = y;
        }

        public int Sum => _x + _y;
    }

    public class Base
    {
        protected Base(string name) { }
    }

    public class Derived : Base
    {
        public Derived(string name) : base(name) //~ IDE0290
        {
        }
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
