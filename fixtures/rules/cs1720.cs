// rules: CS1720
using System;

namespace More
{
    public class NullCompare
    {
        public bool F(int x) => x == null; //~ CS1720
        public bool G(int? x) => x == null;
        public bool H(string s) => s == null;
    }
}
