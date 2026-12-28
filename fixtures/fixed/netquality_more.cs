// rules: CA1514 CA2013 CA2244 CA2250
using System;
using System.Collections.Generic;
using System.Threading;

namespace P
{
    public class C
    {
        public void M(string s, int i, CancellationToken ct)
        {
            _ = s.Substring(0);
            _ = s.Substring(2);
            _ = ReferenceEquals(i, i);
            ct.ThrowIfCancellationRequested();
            _ = new Dictionary<int, int> { [1] = 3 };
        }
    }
}
