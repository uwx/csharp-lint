// rules: ConstructorInitializerLoop
namespace More
{
    public class Cyclic
    {
        public Cyclic() : this(0) { }
        public Cyclic(int n) : this("") { }
        public Cyclic(string s) : this(0) { }
    }

    public class Fine
    {
        public Fine() : this(0) { }
        public Fine(int n) { }
    }
}
