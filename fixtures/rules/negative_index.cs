// rules: NegativeIndex
using System;
using System.Collections.Generic;
using System.Linq;

namespace More
{
    public class Neg
    {
        public void F(string s, List<int> l)
        {
            Console.WriteLine(s.Substring(-1)); //~ NegativeIndex
            Console.WriteLine(l.RemoveAt(-2)); //~ NegativeIndex
            Console.WriteLine(Enumerable.Skip(l, -3)); //~ NegativeIndex
        }
    }
}
