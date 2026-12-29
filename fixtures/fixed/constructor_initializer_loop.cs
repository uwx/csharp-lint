// rules: ConstructorInitializerLoop
using System;

namespace More
{
    public class Cyclic
    {
        public Cyclic(int n) : this("") { }
        public Cyclic(string s) : this(0) { }
        public Cyclic() : this(1) { }
    }

    public class Direct
    {
        public Direct() : this() { }
    }

    public class Fine
    {
        public Fine(int n) : this("") { }
        public Fine(string s) { }
        public Fine(long x) : this(1) { }
    }
}
