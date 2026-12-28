// rules: CA1851
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Collections.ObjectModel;
using System.Linq;
using System;

namespace O2
{
public class T
{
    private readonly IEnumerable<int> _f = new List<int>(); public IEnumerable<int> P => _f; static IEnumerable<int> Src() { yield return 1; } static void Take(IEnumerable<int> x) { }
    public void A1(IEnumerable<int> e, List<int> l, bool b) { if (b) { e.Any(); } else { e.Count(); } }
    public void A2(IEnumerable<int> e, List<int> l, bool b) { if (b) { e.Any(); return; } e.Count(); }
    public void A3(IEnumerable<int> e, List<int> l, bool b) { if (b) { e.Any(); } e.Count(); } //~ CA1851 CA1851
    public void A4(IEnumerable<int> e, List<int> l, bool b) { while (b) { e.Any(); } } //~ CA1851
    public void A5(IEnumerable<int> e, List<int> l, bool b) { string.Join(",", e); e.Any(); }
    public void A7(IEnumerable<int> e, List<int> l, bool b) { l.AddRange(e); e.Any(); }
    public void A8(IEnumerable<int> e, List<int> l, bool b) { Take(e); Take(e); }
    public void A9(IEnumerable<int> e, List<int> l, bool b) { Take(e); e.Any(); }
    public void B1(IEnumerable<int> e, List<int> l, bool b) { e = e.ToList(); e.Any(); e.Count(); }
    public void B2(IEnumerable<int> e, List<int> l, bool b) { e.Any(); e = Src(); e.Any(); }
    public void B3(IEnumerable<int> e, List<int> l, bool b) { var q = Src(); q.Any(); q.Any(); } //~ CA1851 CA1851
    public void B4(IEnumerable<int> e, List<int> l, bool b) { var q = Src().Where(x => x > 1); q.Any(); }
    public void B5(IEnumerable<int> e, List<int> l, bool b) { var q = e; q.Any(); e.Any(); } //~ CA1851 CA1851
    public void B6(IEnumerable<int> e, List<int> l, bool b) { IEnumerable<int> q = new List<int>(); q.Any(); q.Any(); }
    public void B7(IEnumerable<int> e, List<int> l, bool b) { var q = l.Where(x => x > 1); q.Any(); q.Any(); } //~ CA1851 CA1851
    public void B8(IEnumerable<int> e, List<int> l, bool b) { IEnumerable<int> q = new int[1]; q.Any(); q.Any(); }
    public void B9(IEnumerable<int> e, List<int> l, bool b) { var q = e.Where(x => x > 1).Select(x => x); q.ToList(); q.ToArray(); } //~ CA1851 CA1851 CA1851
    public void C1(IEnumerable<int> e, List<int> l, bool b) { try { e.Any(); } catch (Exception) { e.Any(); } } //~ CA1851 CA1851
    public void C2(IEnumerable<int> e, List<int> l, bool b) { try { e.Any(); } finally { e.Any(); } } //~ CA1851 CA1851
    public void C3(IEnumerable<int> e, List<int> l, bool b) { switch (e.Count()) { case 1: e.Any(); break; default: e.First(); break; } } //~ CA1851 CA1851 CA1851
    public void C4(IEnumerable<int> e, List<int> l, bool b) { switch (l.Count) { case 1: e.Any(); break; default: e.First(); break; } }
    public void C5(IEnumerable<int> e, List<int> l, bool b) { var x = b ? e.Any() : e.Contains(1); }
    public void C6(IEnumerable<int> e, List<int> l, bool b) { var x = e.Any() && e.Contains(1); } //~ CA1851 CA1851
    public void C7(IEnumerable<int> e, List<int> l, bool b) { Action a = () => e.Any(); a(); e.Any(); }
    public void C8(IEnumerable<int> e, List<int> l, bool b) { Action a = () => { e.Any(); e.Any(); }; a(); }
    public void C9(IEnumerable<int> e, List<int> l, bool b) { e.GetEnumerator(); e.GetEnumerator(); }
    public void D1(IEnumerable<int> e, List<int> l, bool b) { foreach (var x in l) { foreach (var y in e) { } } }
    public void D2(IEnumerable<int> e, List<int> l, bool b) { foreach (var x in e) { foreach (var y in e) { } } } //~ CA1851 CA1851
    public void D3(IEnumerable<int> e, List<int> l, bool b) { _f.Any(); _f.Any(); }
    public void D4(IEnumerable<int> e, List<int> l, bool b) { P.Any(); P.Any(); }
    public void D5(IEnumerable<int> e, List<int> l, bool b) { e.Concat(e).ToList(); } //~ CA1851 CA1851
    public void D6(IEnumerable<int> e, List<int> l, bool b) { l.Concat(e).ToList(); e.Any(); } //~ CA1851 CA1851
    public void D7(IEnumerable<int> e, List<int> l, bool b) { var q = from x in e where x > 1 select x; q.Any(); q.Any(); } //~ CA1851 CA1851 CA1851
    public void D8(IEnumerable<int> e, List<int> l, bool b) { e.AsEnumerable().Any(); e.Cast<int>().Any(); } //~ CA1851 CA1851
    public void D9(IEnumerable<int> e, List<int> l, bool b) { (e as List<int>)?.Clear(); e.Any(); }
    public void F1(IEnumerable<int> e, List<int> l, bool b) { foreach (var x in l) { if (e.Contains(x)) return; } } //~ CA1851
    public void F2(IEnumerable<int> e, List<int> l, bool b) { foreach (var x in l) { e.Any(); break; } }
    public void F3(IEnumerable<int> e, List<int> l, bool b) { e?.Any(); e?.Any(); }
    public void F4(IEnumerable<int> e, List<int> l, bool b) { e.ToDictionary(x => x); e.ToHashSet(); } //~ CA1851 CA1851
    public void F5(IEnumerable<int> e, List<int> l, bool b) { e.TryGetNonEnumeratedCount(out _); e.Any(); }
    public void F6(IEnumerable<int> e, List<int> l, bool b) { do { e.Any(); } while (b); } //~ CA1851
    public void F7(IEnumerable<int> e, List<int> l, bool b) { foreach (var g in e.GroupBy(x => x)) { g.Any(); g.Any(); } }
    public void F8(IEnumerable<int> e, List<int> l, bool b) { l.All(x => e.Contains(x)); }
    public void F9(IEnumerable<int> e, List<int> l, bool b) { var q = b ? e : l; q.Any(); q.Any(); }
    public void G1(IEnumerable<int> e, List<int> l, bool b) { void Loc() { e.Any(); e.Any(); } Loc(); }
    public void G2(IEnumerable<int> e, List<int> l, bool b) { e.Any(); throw new Exception(); }
    public void G3(IEnumerable<int> e, List<int> l, bool b) { if (e.Any()) { return; } e.Any(); } //~ CA1851 CA1851
    public void G4(IEnumerable<int> e, List<int> l, bool b) { if (e.Any() || e.Count() > 2) { } } //~ CA1851 CA1851
    public void G5(IEnumerable<int> e, List<int> l, bool b) { for (var i = e.Count(); i > 0; i--) { } }
    public void G6(IEnumerable<int> e, List<int> l, bool b) { var a1 = e.OrderBy(x => x); a1.Any(); a1.ThenBy(x => x).ToList(); } //~ CA1851 CA1851 CA1851
    public void G7(IEnumerable<int> e, List<int> l, bool b) { e.SequenceEqual(e); } //~ CA1851 CA1851
    public void G8(IEnumerable<int> e, List<int> l, bool b) { Enumerable.Any(e); Enumerable.Any(e); } //~ CA1851 CA1851
    public void G9(IEnumerable<int> e, List<int> l, bool b) { e.Append(1); e.Prepend(1); e.Any(); }
}
}
namespace O4
{
public static class T
{
    public static int C0(IEnumerable<int> e) { var c = new List<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C1(IEnumerable<int> e) { var c = new HashSet<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C2(IEnumerable<int> e) { var c = new Queue<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C3(IEnumerable<int> e) { var c = new Stack<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C4(IEnumerable<int> e) { var c = new SortedSet<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C5(IEnumerable<int> e) { var c = new LinkedList<int>(e); return c.Count + e.Count(); } //~ CA1851 CA1851
    public static int C6(IEnumerable<int> e) { var c = new ConcurrentBag<int>(e); return c.Count + e.Count(); }
    public static int C7(IEnumerable<int> e) { var c = new ConcurrentQueue<int>(e); return c.Count + e.Count(); }
    public static int C8(IEnumerable<int> e) { var c = new ObservableCollection<int>(e); return c.Count + e.Count(); }
    public static int D0(IEnumerable<int> e) { return e.ToImmutableArray().Length + e.Count(); } //~ CA1851 CA1851
    public static int D1(IEnumerable<int> e) { return ImmutableArray.CreateRange(e).Length + e.Count(); }
    public static int D2(IEnumerable<int> e) { return ImmutableList.CreateRange(e).Count + e.Count(); }
    public static int D3(IEnumerable<int> e) { return new int[1].Concat(e).ToImmutableList().Count + e.Count(); } //~ CA1851 CA1851
    public static int D4(IEnumerable<int> e) { return string.Concat(e).Length + e.Count(); }
    public static int D6(IEnumerable<int> e) { return new Dictionary<int, int>(e.Select(x => new KeyValuePair<int, int>(x, x))).Count + e.Count(); } //~ CA1851 CA1851
    public static int D7(IEnumerable<int> e) { return ((int[])[.. e]).Length + e.Count(); }
    public static int D8(IEnumerable<int> e) { return new List<int> { e.First() }.Count + e.Count(); } //~ CA1851 CA1851
    public static int D9(IEnumerable<int> e) { return e.Chunk(2).Count() + e.Count(); } //~ CA1851 CA1851
    public static int D10(IEnumerable<int> e) { return e.Zip(e).Count() + e.Count(); } //~ CA1851 CA1851 CA1851
    public static int D11(IEnumerable<int> e) { return e.Min() + e.Max() + e.Count(); } //~ CA1851 CA1851 CA1851
}
}
