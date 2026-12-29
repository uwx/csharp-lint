// rules: ConstructorInitializerLoop
using System;

namespace More
{
    public class Cyclic
    {
        public Cyclic(int n) : this("") { } //~ ConstructorInitializerLoop
        public Cyclic(string s) : this(0) { } //~ ConstructorInitializerLoop
        public Cyclic() : this(1) { } //~ ConstructorInitializerLoop
    }

    public class Direct
    {
        public Direct() : this() { } //~ ConstructorInitializerLoop
    }

    public class Fine
    {
        public Fine(int n) : this("") { }
        public Fine(string s) { }
        public Fine(long x) : this(1) { }
    }
}
