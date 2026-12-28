// rules: AccessToForEachVariableInClosure
using System;
using System.Collections.Generic;

namespace More
{
    public class A
    {
        public void F(List<int> items)
        {
            foreach (var item in items)
            {
                Action a = () => Console.WriteLine(item); //~ AccessToForEachVariableInClosure
                a();
            }
        }
    }
}
