// rules: ConstructorInitializerLoop
namespace More
{
    public class Cyclic
    {
        public Cyclic() : this(0) { } //~ ConstructorInitializerLoop
        public Cyclic(int n) : this("") { } //~ ConstructorInitializerLoop
        public Cyclic(string s) : this(0) { } //~ ConstructorInitializerLoop
    }

    public class Fine
    {
        public Fine() : this(0) { }
        public Fine(int n) { }
    }
}
