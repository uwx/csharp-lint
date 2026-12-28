// rules: CA1024 CA1725
using System; using System.Collections.Generic; using System.IO; using System.Linq;
namespace ca9;
public class P
{
    private int f; private List<int> l = new(); private int[] ar = new int[1]; private int B() => 1;
    public int GetA() { return f; } //~ CA1024
    public int GetB() { foreach (var x in l) { f += x; } return f; } //~ CA1024
    public int GetC() { for (int i = 0; i < 2; i++) { } return f; } //~ CA1024
    public int GetD() { while (f > 1) { break; } return f; } //~ CA1024
    public int GetE() { return B(); }
    public int GetF() { return l.Count; } //~ CA1024
    public int GetG() { if (f > 1) { return 2; } return f; } //~ CA1024
    public int GetH() { var x = new P(); return x.f; } //~ CA1024
    public int GetI() { f = 2; return f; } //~ CA1024
    public int GetJ() { return ar[0]; } //~ CA1024
    public int[] GetK() { return ar; }
    public P GetL() { return new P(); } //~ CA1024
    public int GetM() { throw new Exception(); } //~ CA1024
    public int GetN() { try { return 1; } finally { } } //~ CA1024
    public int GetO() => f; //~ CA1024
    public int GetQ() { do { } while (f > 1); return 1; } //~ CA1024
    public int GetR() { lock (l) { return 1; } } //~ CA1024
    public int GetS() { return l.Sum(x => x); }
    public int GetT() { l.Add(1); return 1; }
    public static int GetU() { return 1; } //~ CA1024
    public virtual int GetV() { return 1; }
    public int GetW() { f++; return 1; } //~ CA1024
    public int GetX() { int a = 1; a = f; return a; } //~ CA1024
    public Func<int> GetY() { return () => f; } //~ CA1024
    public int GetZ() { switch (f) { case 1: return 1; default: return 2; } } //~ CA1024
    public string GetAa() { return $"{f}"; } //~ CA1024
    public int GetAb() { goto a; a: return 1; } //~ CA1024
    public int GetAc() { int[] q = { 1 }; return q[0]; } //~ CA1024
    public int GetAd() { using (var m = new MemoryStream()) { return 1; } } //~ CA1024
    public IEnumerable<int> GetAe() { yield return 1; } //~ CA1024
    public int GetAf() { return this.GetA() + 1; }
    public string GetAg() { return f.ToString(); }
    public string GetAh() { return nameof(f); } //~ CA1024
    public int Geta() => f; public int Get() => f; public int Get1() => f; public int GetAAA() => f; //~ CA1024
}
public class L1 : IList<int>
{
    public int this[int i] { get => 1; set { } }
    public int Count => 1; public bool IsReadOnly => false;
    public void Add(int x) { } public void Clear() { } public virtual bool Contains(int x) => false; public void CopyTo(int[] a, int i) { } //~ CA1725
    public IEnumerator<int> GetEnumerator() => null; System.Collections.IEnumerator System.Collections.IEnumerable.GetEnumerator() => null;
    public int IndexOf(int x) => 1; public virtual void Insert(int idx, int item) { } public bool Remove(int x) => true; public void RemoveAt(int idx) { } //~ CA1725
}
public class L2 : L1 { public override void Insert(int q, int item) { } public override bool Contains(int item) => true; } //~ CA1725
public interface IA { void M(int a, int b); } public interface IB { void M(int c, int d); }
public class L3 : IA, IB { public void M(int a, int d) { } } //~ CA1725
public class L4 : IA { void IA.M(int x, int y) { } }
internal class L5 : IA { public void M(int x, int y) { } }
public class L6 : IA { public virtual void M(int a, int b) { } } public class L7 : L6, IA { public override void M(int q, int b) { } } //~ CA1725
public class Gen<T> : IEqualityComparer<T> { public bool Equals(T a, T b) => true; public int GetHashCode(T o) => 1; }
public class Eq { public override bool Equals(object other) => true; public override int GetHashCode() => 1; } //~ CA1725
