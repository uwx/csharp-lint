// rules: UnusedLocalFunction
using System;

namespace More
{
    public class Locals
    {
        public int M(int x)
        {
            int Unused() => 3; //~ UnusedLocalFunction
            int Used() => x + 1;
            return Used();
        }
    }
}
