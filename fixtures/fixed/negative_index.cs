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
            Console.WriteLine(s.Substring(-1));
            Console.WriteLine(l.RemoveAt(-2));
            Console.WriteLine(Enumerable.Skip(l, -3));
        }
    }
}
