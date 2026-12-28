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
            _ = s.Substring(0, s.Length); //~ CA1514
            _ = s.Substring(2, s.Length - 2); //~ CA1514
            _ = ReferenceEquals(i, i); //~ CA2013
            if (ct.IsCancellationRequested) throw new OperationCanceledException(ct); //~ CA2250
            _ = new Dictionary<int, int> { [1] = 2, [1] = 3 }; //~ CA2244
        }
    }
}
