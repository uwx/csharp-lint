// rules: InconsistentlySynchronizedField
using System.Collections.Generic;

namespace More87;

public class K0
{
    private readonly List<object> _r = new();
    private readonly object _k = new object();

    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { if (_r.Contains(r)) _r.Remove(r); } //~ InconsistentlySynchronizedField
}
