// rules: InconsistentlySynchronizedField
using System.Collections.Generic;
using System.Threading;
using System;

namespace S4
{
class K0
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } }
}
class K1
{
    private readonly List<object> _r = new(); private readonly object _k = new();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } }
}
class K2
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) { _r.Add(r); } }
    public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } }
}
class K3
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { _r.Remove(r); } }
}
class K4
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { _r.Clear(); } }
}
class K5
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public int B() { lock (_k) { return _r.Count; } }
}
class K6
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public int B() => _r.Count;
}
class K7
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public object B() => _r[0];
}
class K8
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    private void B(object r) { lock (_k) { _r.Remove(r); } }
}
class K9
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    internal void B(object r) { lock (_k) { _r.Remove(r); } }
}
class K10
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { _r.Remove(r); } public void C(object r) { _r.Remove(r); }
}
class K11
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); } public void D(object r) { lock (_k) _r.Remove(r); }
    public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } }
}
class K12
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { foreach (var x in _r) Console.WriteLine(x); } }
}
class K13
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public Action B() => () => _r.Clear();
}
class K14
{
    private readonly List<object> _r = new(); private readonly object _k = new object();
    public void A(object r) { lock (_k) _r.Add(r); }
    public void B(object r) { lock (_k) { _r.Add(1); } lock (_k) _r.Remove(r); }
}
class K15
{
    private int _r; private readonly object _k = new object();
    public void A() { lock (_k) _r = 1; }
    public void B() { _r = 2; }
}
class K16
{
    private int _r; private readonly object _k = new object();
    public void A() { lock (_k) _r = 1; }
    public int B() => _r;
}
class K17
{
    private int _r; private readonly object _k = new object();
    public void A() { lock (_k) _r++; }
    public int B() => _r;
}
class K18
{
    private int _r; private readonly object _k = new object();
    public void A() { lock (_k) { _r = 1; } }
    public void B() { _r++; }
}
class K19
{
    private int _r; private readonly object _k = new object();
    public int A() { lock (_k) return _r; }
    public void B() { lock (_k) { _r = 1; } }
}
class K20
{
    private volatile int _r; private readonly object _k = new object();
    public void A() { lock (_k) _r = 1; }
    public int B() => _r;
}
class K21
{
    private static int _r; private static readonly object _k = new object();
    public static void A() { lock (_k) _r = 1; }
    public static int B() => _r;
}
class K22
{
    public int R; private readonly object _k = new object();
    public void A() { lock (_k) R = 1; }
    public int B() => R;
}
class K23
{
    private string _r; private readonly object _k = new object();
    public void A() { lock (_k) _r = "a"; }
    public string B() => _r;
}
class K24
{
    private readonly int[] _r = new int[1]; private readonly object _k = new object();
    public void A() { lock (_k) _r[0] = 1; }
    public int B() => _r[0];
}
class K25
{
    private readonly string _r = "a"; private readonly object _k = new object();
    public void A() { lock (_k) Console.WriteLine(_r); }
    public string B() => _r;
}
class K26
{
    private readonly List<object> _r = new();
    public void A() { lock (_r) _r.Add(1); }
    public void B() { lock (_r) { _r.Clear(); } }
}
class K27
{
    private readonly List<object> _r = new();
    public void A() { lock (this) _r.Add(1); }
    public void B() { lock (this) { _r.Clear(); } }
}
class K28
{
    private int _r; private readonly Lock _k = new();
    public void A() { lock (_k) _r = 1; }
    public int B() => _r;
}
public class Q0 { private readonly List<object> _r = new(); private readonly object _k = new object(); public void A(object r) { lock (_k) _r.Add(r); } public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } } }
public class Q1 { private readonly List<object> _r = new(); private readonly object _k = new(); public void A(object r) { lock (_k) _r.Add(r); } public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } } }
public class Q2 { private readonly List<object> _r = new(); private readonly object _k = new object(); public void A(object r) { lock (_k) { _r.Add(r); } } public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } } }
public class Q3 { private readonly List<object> _r = new(); private readonly object _k = new object(); public void A(object r) { lock (_k) _r.Add(r); } public void B(object r) { lock (_k) { _r.Remove(r); } } }
public class Q4 { private int _r; private readonly object _k = new object(); public void A() { lock (_k) _r = 1; } public int B() => _r; }
class R0 { private readonly List<object> _r = new(); private readonly object _k = new object(); public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } } public void A(object r) { lock (_k) _r.Add(r); } }
class R1 : IDisposable { private readonly List<object> _r = new(); private readonly object _k = new object(); public void A(object r) { lock (_k) _r.Add(r); } public void B(object r) { lock (_k) { if (_r.Contains(r)) _r.Remove(r); } } public void Dispose() { } }
class R2 { private readonly List<object> _r = new(); private readonly object _k = new object(); public R2() { _r.Add(1); } public void A(object r) { lock (_k) _r.Add(r); } }
}
