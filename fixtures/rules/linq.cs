// rules: InvertCondition.1 ReplaceWithFirstOrDefault.1 ReplaceWithFirstOrDefault.2 ReplaceWithFirstOrDefault.3 ReplaceWithFirstOrDefault.4 ReplaceWithLastOrDefault.1 ReplaceWithLastOrDefault.2 ReplaceWithLastOrDefault.3 ReplaceWithLastOrDefault.4 ReplaceWithOfType.Any.1 ReplaceWithOfType.Any.2 ReplaceWithOfType.Count.1 ReplaceWithOfType.Count.2 ReplaceWithOfType.First.1 ReplaceWithOfType.First.2 ReplaceWithOfType.FirstOrDefault.1 ReplaceWithOfType.FirstOrDefault.2 ReplaceWithOfType.Last.1 ReplaceWithOfType.Last.2 ReplaceWithOfType.LastOrDefault.1 ReplaceWithOfType.LastOrDefault.2 ReplaceWithOfType.LongCount ReplaceWithOfType.Single.1 ReplaceWithOfType.Single.2 ReplaceWithOfType.SingleOrDefault.1 ReplaceWithOfType.SingleOrDefault.2 ReplaceWithOfType.Where ReplaceWithSingleCallToAny ReplaceWithSingleCallToCount ReplaceWithSingleCallToFirst ReplaceWithSingleCallToFirstOrDefault ReplaceWithSingleCallToLast ReplaceWithSingleCallToLastOrDefault ReplaceWithSingleCallToSingle ReplaceWithSingleCallToSingleOrDefault ReplaceWithSingleOrDefault.1 ReplaceWithSingleOrDefault.2 ReplaceWithSingleOrDefault.3 ReplaceWithSingleOrDefault.4 StringCompareIsCultureSpecific.2 StringCompareIsCultureSpecific.3 StringEndsWithIsCultureSpecific StringIndexOfIsCultureSpecific.2 StringIndexOfIsCultureSpecific.3 StringLastIndexOfIsCultureSpecific.2 StringLastIndexOfIsCultureSpecific.3 StringStartsWithIsCultureSpecific UseArrayCreationExpression.1 UseArrayCreationExpression.2 UseMethodAny.0 UseMethodAny.1 UseMethodAny.2 UseMethodAny.3 UseMethodAny.4
using System.Collections.Generic;
using System.Data;
using System.Globalization;
using System.Linq;
using System;


namespace E1
{

public class P { public int V; public P N; }
public class Q : P { public int W; public bool B() => W > 1; }
public class T
{
    private static void U(object o) => Console.WriteLine(o);
    public void M1(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Any()); } //~ ReplaceWithSingleCallToAny
    public void M2(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Count()); } //~ ReplaceWithSingleCallToCount
    public void M3(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).First()); } //~ ReplaceWithSingleCallToFirst
    public void M4(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).FirstOrDefault()); } //~ ReplaceWithSingleCallToFirstOrDefault
    public void M5(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Last()); } //~ ReplaceWithSingleCallToLast
    public void M6(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).LastOrDefault()); } //~ ReplaceWithSingleCallToLastOrDefault
    public void M7(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Single()); } //~ ReplaceWithSingleCallToSingle
    public void M8(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).SingleOrDefault()); } //~ ReplaceWithSingleCallToSingleOrDefault
    public void M9(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).LongCount()); }
    public void M10(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(q.Where(x => x.V > 1).First()); } //~ ReplaceWithSingleCallToFirst
    public void M11(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where((x, k) => x.V > k).First()); }
    public void M12(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).First(x => x.V < 5)); }
    public void M13(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => { return x.V > 1; }).Any()); }
    public void M14(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { Func<P, bool> f = x => true; U(l.Where(f).Any()); }
    public void M15(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(IsP).Any()); }
    public void M16(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U((from x in l where x.V > 1 select x).Any()); }
    public void M17(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l?.Where(x => x.V > 1).Any()); }
    public void M18(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.AsParallel().Where(x => x.V > 1).Any()); } //~ ReplaceWithSingleCallToAny
    public void M19(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(Enumerable.Any(l.Where(x => x.V > 1))); }
    public void M20(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Where(x => x.V < 4).Any()); } //~ ReplaceWithSingleCallToAny
    public void M21(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).FirstOrDefault()?.V); } //~ ReplaceWithSingleCallToFirstOrDefault
    public void M22(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).FirstOrDefault(p)); }
    private static bool IsP(P p) => p != null;
    public void M23(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Any()); } //~ ReplaceWithSingleCallToAny
    public void M24(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any(x => x is Q)); }
    public void M25(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).Any()); } //~ ReplaceWithSingleCallToAny
    public void M26(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Any(x => x != null)); } //~ ReplaceWithOfType.Any.1
    public void M27(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any(x => x is Q && ((Q)x).W > 1)); }
    public void M28(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Any(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.Any.2
    public void M29(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Count()); } //~ ReplaceWithSingleCallToCount
    public void M30(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count(x => x is Q)); }
    public void M31(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).Count()); } //~ ReplaceWithSingleCallToCount
    public void M32(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Count(x => x != null)); } //~ ReplaceWithOfType.Count.1
    public void M33(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count(x => x is Q && ((Q)x).W > 1)); }
    public void M34(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Count(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.Count.2
    public void M35(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).First()); } //~ ReplaceWithSingleCallToFirst
    public void M36(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.First(x => x is Q)); }
    public void M37(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).First()); } //~ ReplaceWithSingleCallToFirst
    public void M38(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).First(x => x != null)); } //~ ReplaceWithOfType.First.1
    public void M39(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.First(x => x is Q && ((Q)x).W > 1)); }
    public void M40(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).First(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.First.2
    public void M41(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).FirstOrDefault()); } //~ ReplaceWithSingleCallToFirstOrDefault
    public void M42(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.FirstOrDefault(x => x is Q)); }
    public void M43(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).FirstOrDefault()); } //~ ReplaceWithSingleCallToFirstOrDefault
    public void M44(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).FirstOrDefault(x => x != null)); } //~ ReplaceWithOfType.FirstOrDefault.1
    public void M45(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.FirstOrDefault(x => x is Q && ((Q)x).W > 1)); }
    public void M46(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).FirstOrDefault(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.FirstOrDefault.2
    public void M47(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Last()); } //~ ReplaceWithSingleCallToLast
    public void M48(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Last(x => x is Q)); }
    public void M49(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).Last()); } //~ ReplaceWithSingleCallToLast
    public void M50(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Last(x => x != null)); } //~ ReplaceWithOfType.Last.1
    public void M51(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Last(x => x is Q && ((Q)x).W > 1)); }
    public void M52(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Last(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.Last.2
    public void M53(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).LastOrDefault()); } //~ ReplaceWithSingleCallToLastOrDefault
    public void M54(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.LastOrDefault(x => x is Q)); }
    public void M55(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).LastOrDefault()); } //~ ReplaceWithSingleCallToLastOrDefault
    public void M56(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).LastOrDefault(x => x != null)); } //~ ReplaceWithOfType.LastOrDefault.1
    public void M57(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.LastOrDefault(x => x is Q && ((Q)x).W > 1)); }
    public void M58(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).LastOrDefault(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.LastOrDefault.2
    public void M59(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Single()); } //~ ReplaceWithSingleCallToSingle
    public void M60(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Single(x => x is Q)); }
    public void M61(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).Single()); } //~ ReplaceWithSingleCallToSingle
    public void M62(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Single(x => x != null)); } //~ ReplaceWithOfType.Single.1
    public void M63(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Single(x => x is Q && ((Q)x).W > 1)); }
    public void M64(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Single(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.Single.2
    public void M65(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).SingleOrDefault()); } //~ ReplaceWithSingleCallToSingleOrDefault
    public void M66(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.SingleOrDefault(x => x is Q)); }
    public void M67(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).SingleOrDefault()); } //~ ReplaceWithSingleCallToSingleOrDefault
    public void M68(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).SingleOrDefault(x => x != null)); } //~ ReplaceWithOfType.SingleOrDefault.1
    public void M69(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.SingleOrDefault(x => x is Q && ((Q)x).W > 1)); }
    public void M70(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).SingleOrDefault(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.SingleOrDefault.2
    public void M71(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).LongCount()); }
    public void M72(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.LongCount(x => x is Q)); }
    public void M73(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null).LongCount()); }
    public void M74(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).LongCount(x => x != null)); } //~ ReplaceWithOfType.LongCount
    public void M75(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.LongCount(x => x is Q && ((Q)x).W > 1)); }
    public void M76(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).LongCount(x => x != null && x.W > 1)); }
    public void M77(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Select(x => (Q)x)); }
    public void M78(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Cast<Q>()); }
    public void M79(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q)); }
    public void M80(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null)); }
    public void M81(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q).Select(x => x as Q)); }
    public void M82(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.OfType<Q>().Where(x => x.W > 1).Any()); } //~ ReplaceWithSingleCallToAny
    public void M83(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q { W: > 1 }).Any()); } //~ ReplaceWithSingleCallToAny
    public void M84(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any(x => x is Q z && z.W > 1)); }
    public void M85(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Where(x => x is Q && ((Q)x).W > 1)); }
    public void M86(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x != null && x.W > 1)); } //~ ReplaceWithOfType.Where
    public void M87(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any(x => x is Q && (x as Q).W > 1)); }
    public void M88(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Select(x => x as Q).Where(x => x is not null).Any()); } //~ ReplaceWithSingleCallToAny
    public void M89(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any(x => x is int)); }
    public void M90(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any(x => x is Q)); }
    public void M91(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.First() : null); }
    public void M92(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any(x => x.V > 1) ? l.First(x => x.V > 1) : null); } //~ ReplaceWithFirstOrDefault.1
    public void M93(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any()) r = l.First(); else r = null; U(r); }
    public void M94(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any(x => x.V > 1)) r = l.First(x => x.V > 1); else r = null; U(r); }
    public void M95(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(!l.Any() ? null : l.First()); }
    public void M96(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count > 0 ? l.First() : null); }
    public void M97(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() > 0 ? l.First() : null); } //~ UseMethodAny.0
    public void M98(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r = null; if (l.Any()) r = l.First(); U(r); }
    public void M99(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.First() : default(P)); }
    public void M100(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() != 0 ? l.First() : null); }
    public void M101(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.Last() : null); }
    public void M102(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any(x => x.V > 1) ? l.Last(x => x.V > 1) : null); } //~ ReplaceWithLastOrDefault.1
    public void M103(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any()) r = l.Last(); else r = null; U(r); }
    public void M104(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any(x => x.V > 1)) r = l.Last(x => x.V > 1); else r = null; U(r); }
    public void M105(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(!l.Any() ? null : l.Last()); }
    public void M106(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count > 0 ? l.Last() : null); }
    public void M107(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() > 0 ? l.Last() : null); } //~ UseMethodAny.0
    public void M108(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r = null; if (l.Any()) r = l.Last(); U(r); }
    public void M109(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.Last() : default(P)); }
    public void M110(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() != 0 ? l.Last() : null); }
    public void M111(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.Single() : null); }
    public void M112(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any(x => x.V > 1) ? l.Single(x => x.V > 1) : null); } //~ ReplaceWithSingleOrDefault.1
    public void M113(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any()) r = l.Single(); else r = null; U(r); }
    public void M114(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r; if (l.Any(x => x.V > 1)) r = l.Single(x => x.V > 1); else r = null; U(r); }
    public void M115(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(!l.Any() ? null : l.Single()); }
    public void M116(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count > 0 ? l.Single() : null); }
    public void M117(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() > 0 ? l.Single() : null); } //~ UseMethodAny.0
    public void M118(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { P r = null; if (l.Any()) r = l.Single(); U(r); }
    public void M119(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Any() ? l.Single() : default(P)); }
    public void M120(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() != 0 ? l.Single() : null); }
    public P Rf(List<P> l) { if (l.Any()) return l.First(); return null; }
    public P Rg(List<P> l) { if (l.Any()) return l.First(); else return null; }
    public P Rh(List<P> l) { return l.Any() ? l.First() : null; }
    public int Ri(List<int> l) { return l.Any() ? l.First() : 0; }
    public void M121(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() > 0); } //~ UseMethodAny.0
    public void M122(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() != 0); }
    public void M123(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() >= 1); } //~ UseMethodAny.1
    public void M124(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() == 0); } //~ UseMethodAny.2
    public void M125(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count() < 1); } //~ UseMethodAny.4
    public void M126(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(0 < l.Count()); } //~ UseMethodAny.0
    public void M127(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count(x => x.V > 1) > 0); }
    public void M128(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count(x => x.V > 1) == 0); }
    public void M129(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Count() > 0); } //~ ReplaceWithSingleCallToCount UseMethodAny.0
    public void M130(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Count > 0); }
    public void M131(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(a.Count() > 0); } //~ UseMethodAny.0
    public void M132(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() > 0); } //~ UseMethodAny.0
    public void M133(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() != 0); }
    public void M134(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() == 0); } //~ UseMethodAny.2
    public void M135(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() >= 1); } //~ UseMethodAny.1
    public void M136(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() < 1); } //~ UseMethodAny.4
    public void M137(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() <= 0); } //~ UseMethodAny.3
    public void M138(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count() > 1); }
    public void M139(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(0 != e.Count()); }
    public void M140(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(0 == e.Count()); } //~ UseMethodAny.2
    public void M141(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(1 <= e.Count()); } //~ UseMethodAny.1
    public void M142(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count(x => x != null) > 0); }
    public void M143(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Count(x => x != null) == 0); }
    public void M144(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.LongCount() > 0); }
    public void M145(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(q.Count() > 0); } //~ UseMethodAny.0
    public void M146(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.Any() == false); }
    public void M147(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToList().Count > 0); }
    public void M148(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.FirstOrDefault() != null); }
    public void M149(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.FirstOrDefault() == null); }
    public void M150(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.FirstOrDefault(x => x != p) != null); }
    public void M151(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(!(e.Count() > 0)); } //~ UseMethodAny.0
    public void M152(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.Count() > 0); } //~ UseMethodAny.0
    public void M153(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Where(x => x.V > 1).Any() && c); } //~ ReplaceWithSingleCallToAny
    public void M154(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.FindIndex(x => x.V > 1) >= 0); }
    public void M155(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(l.Find(x => x.V > 1) != null); }
    public void M156(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { foreach (var x in e.ToList()) U(x); }
    public void M157(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { foreach (var x in l.Where(x => x.V > 1).ToList()) l.Remove(x); }
    public void M158(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToList().First()); }
    public void M159(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToList().Select(x => x)); }
    public void M160(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToArray().Any()); }
    public void M161(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { foreach (var x in e.ToArray()) U(x); }
    public void M162(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { foreach (var x in l.ToList()) U(x); }
    public void M163(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToList().ToList()); }
    public void M164(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(q.ToList().Where(x => x.V > 1)); }
    public void M165(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Join(",", e.ToList())); }
    public void M166(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(e.ToList().Count); }
    public void M167(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, t)); }
    public void M168(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, t, true)); } //~ StringCompareIsCultureSpecific.3
    public void M169(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, t, c)); }
    public void M170(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, t, StringComparison.Ordinal)); }
    public void M171(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, 0, t, 0, 1)); }
    public void M172(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, 0, t, 0, 1, true)); }
    public void M173(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, t, true, CultureInfo.InvariantCulture)); }
    public void M174(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Compare(s, 0, t, 0, 1, StringComparison.Ordinal)); }
    public void M175(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.CompareTo(t)); }
    public void M176(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.IndexOf(t)); }
    public void M177(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.IndexOf(t, 1)); } //~ StringIndexOfIsCultureSpecific.2
    public void M178(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.IndexOf(t, 1, 2)); } //~ StringIndexOfIsCultureSpecific.3
    public void M179(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.IndexOf('a')); }
    public void M180(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.IndexOf(t, StringComparison.Ordinal)); }
    public void M181(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.LastIndexOf(t)); }
    public void M182(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.LastIndexOf(t, 1)); } //~ StringLastIndexOfIsCultureSpecific.2
    public void M183(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.LastIndexOf(t, 1, 2)); } //~ StringLastIndexOfIsCultureSpecific.3
    public void M184(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.StartsWith(t)); } //~ StringStartsWithIsCultureSpecific
    public void M185(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.EndsWith(t)); } //~ StringEndsWithIsCultureSpecific
    public void M186(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.StartsWith("a")); } //~ StringStartsWithIsCultureSpecific
    public void M187(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.EndsWith('a')); }
    public void M188(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.StartsWith(t, StringComparison.Ordinal)); }
    public void M189(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(s.StartsWith(t, true, null)); }
    public void M190(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(object.ReferenceEquals(p, null)); }
    public void M191(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(ReferenceEquals(p, null)); }
    public void M192(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U((object)p == null); }
    public void M193(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U((object)p != null); }
    public void M194(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U((object)p == (object)l); }
    public void M195(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(ReferenceEquals(null, p)); }
    public void M196(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(!ReferenceEquals(p, null)); }
    public void M197(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U((object)p == p.N); }
    public void M198(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(p == (object)null); }
    public void M199(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(ReferenceEquals(p, p.N)); }
    public void M200(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(object.Equals(p, null)); }
    public void M201(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(p.Equals(null)); }
    public void M202(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(null == (object)p); }
    public void M203(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(p as object == null); }
    public void M204(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { int[] z = { 1 }; U(z); int[] y = new int[] { 1, 2 }; U(y); }
    public void M205(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(Array.CreateInstance(typeof(int), 3)); int[] y = (int[])Array.CreateInstance(typeof(int), i); U(y); int[,] w = (int[,])Array.CreateInstance(typeof(int), 1, 2); U(w); } //~ UseArrayCreationExpression.1 UseArrayCreationExpression.2
    public void M206(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { long k = 1l; U(k); U(10l); U(1ul); U(1L); U(0x1l); }
    public void M207(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { void F(int z, int y) { U(z); } F(1, 2); static int G(int z) => 1; G(1); int H(int z) { U(1); return z; } H(1); }
    public void M208(IEnumerable<object> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c) { U(string.Format("{0} {1}", 1)); U(string.Format("{0}", 1, 2)); Console.WriteLine("{0} {1}", 1); }
    public void Oo(out int z, out int y) { z = 1; y = 2; } public bool Op(out int z) { if (T2.X > 1) { z = 1; return true; } throw new Exception(); }
    public int Sw(DayOfWeek d) { switch (d) { case DayOfWeek.Monday: return 1; case DayOfWeek.Friday: return 2; } return 3; } public int Sx(DayOfWeek d) { switch (d) { case DayOfWeek.Monday: case DayOfWeek.Sunday: case DayOfWeek.Tuesday: case DayOfWeek.Wednesday: case DayOfWeek.Thursday: case DayOfWeek.Friday: case DayOfWeek.Saturday: return 1; } return 3; }
}
public static class T2 { public static int X; private static T _t; private static volatile T _v; private static readonly object L = new(); public static T Gt() { if (_t == null) { lock (L) { if (_t == null) _t = new T(); } } return _t; } public static T Gv() { if (_v == null) { lock (L) { if (_v == null) _v = new T(); } } return _v; } public static T Gw() { if (_t != null) return _t; lock (L) { if (_t != null) return _t; _t = new T(); return _t; } } }
}

namespace E2
{

public class P { public int V; public P N; public static bool operator ==(P a, P b) => true; public static bool operator !=(P a, P b) => false; public override bool Equals(object o) => true; public override int GetHashCode() => 1; }
public struct Sv { public int A; }
public class T
{
    private static void U(object o) => Console.WriteLine(o);
    public void M1(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.First() : null); }
    public void M2(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.First(x => x.V > 1) : default(P)); } //~ ReplaceWithFirstOrDefault.3
    public void M3(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.First(x => x.V > 1) : default); }
    public void M4(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(!e.Any(x => x.V > 1) ? null : e.First(x => x.V > 1)); } //~ InvertCondition.1
    public void M5(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Count(x => x.V > 1) > 0 ? e.First(x => x.V > 1) : null); }
    public void M6(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Where(x => x.V > 1).First() : null); } //~ ReplaceWithSingleCallToFirst
    public void M7(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r; if (e.Any(x => x.V > 1)) { r = e.First(x => x.V > 1); } else { r = null; } U(r); }
    public void M8(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any() ? k.First() : 0); }
    public void M9(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.First(x => x > 1) : 0); }
    public void M10(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.First(x => x > 1) : default(int)); } //~ ReplaceWithFirstOrDefault.3
    public void M11(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.First(y => y.V > 1) : null); }
    public void M12(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.First(x => x.V > 2) : null); }
    public void M13(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.First() : default(P)); }
    public void M14(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(q.Any(x => x.V > 1) ? q.First(x => x.V > 1) : null); } //~ ReplaceWithFirstOrDefault.1
    public void M15(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = null; if (e.Any(x => x.V > 1)) r = e.First(x => x.V > 1); U(r); }
    public void M16(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = e.Any(x => x.V > 1) ? e.First(x => x.V > 1) : null; U(r); } //~ ReplaceWithFirstOrDefault.1
    public void M17(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(l.Any(x => x.V > 1) ? l.First(x => x.V > 1).N : null); }
    public void M18(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.Last() : null); }
    public void M19(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Last(x => x.V > 1) : default(P)); } //~ ReplaceWithLastOrDefault.3
    public void M20(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Last(x => x.V > 1) : default); }
    public void M21(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(!e.Any(x => x.V > 1) ? null : e.Last(x => x.V > 1)); } //~ InvertCondition.1
    public void M22(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Count(x => x.V > 1) > 0 ? e.Last(x => x.V > 1) : null); }
    public void M23(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Where(x => x.V > 1).Last() : null); } //~ ReplaceWithSingleCallToLast
    public void M24(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r; if (e.Any(x => x.V > 1)) { r = e.Last(x => x.V > 1); } else { r = null; } U(r); }
    public void M25(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any() ? k.Last() : 0); }
    public void M26(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.Last(x => x > 1) : 0); }
    public void M27(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.Last(x => x > 1) : default(int)); } //~ ReplaceWithLastOrDefault.3
    public void M28(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Last(y => y.V > 1) : null); }
    public void M29(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Last(x => x.V > 2) : null); }
    public void M30(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.Last() : default(P)); }
    public void M31(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(q.Any(x => x.V > 1) ? q.Last(x => x.V > 1) : null); } //~ ReplaceWithLastOrDefault.1
    public void M32(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = null; if (e.Any(x => x.V > 1)) r = e.Last(x => x.V > 1); U(r); }
    public void M33(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = e.Any(x => x.V > 1) ? e.Last(x => x.V > 1) : null; U(r); } //~ ReplaceWithLastOrDefault.1
    public void M34(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(l.Any(x => x.V > 1) ? l.Last(x => x.V > 1).N : null); }
    public void M35(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.Single() : null); }
    public void M36(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Single(x => x.V > 1) : default(P)); } //~ ReplaceWithSingleOrDefault.3
    public void M37(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Single(x => x.V > 1) : default); }
    public void M38(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(!e.Any(x => x.V > 1) ? null : e.Single(x => x.V > 1)); } //~ InvertCondition.1
    public void M39(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Count(x => x.V > 1) > 0 ? e.Single(x => x.V > 1) : null); }
    public void M40(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Where(x => x.V > 1).Single() : null); } //~ ReplaceWithSingleCallToSingle
    public void M41(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r; if (e.Any(x => x.V > 1)) { r = e.Single(x => x.V > 1); } else { r = null; } U(r); }
    public void M42(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any() ? k.Single() : 0); }
    public void M43(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.Single(x => x > 1) : 0); }
    public void M44(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(k.Any(x => x > 1) ? k.Single(x => x > 1) : default(int)); } //~ ReplaceWithSingleOrDefault.3
    public void M45(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Single(y => y.V > 1) : null); }
    public void M46(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any(x => x.V > 1) ? e.Single(x => x.V > 2) : null); }
    public void M47(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Any() ? e.Single() : default(P)); }
    public void M48(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(q.Any(x => x.V > 1) ? q.Single(x => x.V > 1) : null); } //~ ReplaceWithSingleOrDefault.1
    public void M49(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = null; if (e.Any(x => x.V > 1)) r = e.Single(x => x.V > 1); U(r); }
    public void M50(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { P r = e.Any(x => x.V > 1) ? e.Single(x => x.V > 1) : null; U(r); } //~ ReplaceWithSingleOrDefault.1
    public void M51(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(l.Any(x => x.V > 1) ? l.Single(x => x.V > 1).N : null); }
    public void M52(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, t, false)); } //~ StringCompareIsCultureSpecific.2
    public void M53(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, t, false, CultureInfo.CurrentCulture)); }
    public void M54(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, 0, t, 0, i, false)); }
    public void M55(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, 0, t, 0, i)); }
    public void M56(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, t, ignoreCase: true)); } //~ StringCompareIsCultureSpecific.3
    public void M57(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, t, CultureInfo.CurrentCulture, CompareOptions.None)); }
    public void M58(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, t, StringComparison.CurrentCulture)); }
    public void M59(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare(s, 0, t, 0, i, true)); }
    public void M60(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(string.Compare("a", s)); U(string.Compare("a", "b", true)); U("a".IndexOf("b", 1)); } //~ StringCompareIsCultureSpecific.3 StringIndexOfIsCultureSpecific.2
    public void M61(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(p == null); U(p != null); U(p.Equals(null)); U(p == p.N); U(null == p); }
    public void M62(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(object.Equals(p, null)); U(Equals(p, null)); U(ReferenceEquals(p, null)); U((object)p == null); }
    public void M75(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.First(x => x.V > 1) : null); } //~ ReplaceWithFirstOrDefault.2
    public void M76(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.Last(x => x.V > 1) : null); } //~ ReplaceWithLastOrDefault.2
    public void M77(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.Single(x => x.V > 1) : null); } //~ ReplaceWithSingleOrDefault.2
    public void M78(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.First(x => x.V > 1) : default(P)); } //~ ReplaceWithFirstOrDefault.4
    public void M79(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.Last(x => x.V > 1) : default(P)); } //~ ReplaceWithLastOrDefault.4
    public void M80(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.Single(x => x.V > 1) : default(P)); } //~ ReplaceWithSingleOrDefault.4
    public void M81(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && k.Any(x => x > 1) ? k.First(x => x > 1) : default(int)); } //~ ReplaceWithFirstOrDefault.4
    public void M82(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any() ? e.First() : null); }
    public void M83(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(c && e.Any(x => x.V > 1) ? e.First(y => y.V > 1) : null); }
    public void M63(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { foreach (var x in e.Where(y => y.V > 1).ToList()) U(x); }
    public void M64(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { e.ToList().ForEach(x => U(x)); }
    public void M65(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { foreach (var x in q.ToList()) U(x); }
    public void M66(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.ToList().Any(x => x.V > 1)); }
    public void M67(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(q.ToList().Any()); }
    public void M68(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.ToList().Count()); }
    public void M69(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U((from x in e.ToList() select x).First()); }
    public void M70(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Select(x => x.V).ToList().Max()); }
    public void M71(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Count() * 2 > 0); U(e.Count() > 0 && c); if (e.Count() > 0) U(1); while (e.Count() > 0) U(1); U(k.Count() > i); U(e.Count() is 0); U(e.Count() is > 0); } //~ UseMethodAny.0
    public void M72(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Where(x => x.V > 1 || c).First()); U(e.Where(x => /* c */ x.V > 1).First()); U(e.Where((x) => x.V > 1).First()); U(e.Where((P x) => x.V > 1).First()); U(e.Where(predicate: x => x.V > 1).First()); U(e.Where(delegate(P x) { return x.V > 1; }).First()); U(e.OrderBy(x => x.V) //~ ReplaceWithSingleCallToFirst
            .Where(x => x.V > 1)
            .First()); }
    public void M73(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { var ar = Array.CreateInstance(typeof(P), i); U(ar); U(Array.CreateInstance(typeof(int[]), 2)); U(Array.CreateInstance(typeof(List<int>), 2)); U(Array.CreateInstance(typeof(int), 1, 2, 3)); U(Array.CreateInstance(typeof(int), new[] { 1, 2 })); U(Array.CreateInstance(p.GetType(), 2)); U(Array.CreateInstance(typeof(Sv), 2)); U(Array.CreateInstance(typeof(int), 2L)); } //~ UseArrayCreationExpression.1
    public void M74(IEnumerable<P> e, List<P> l, P[] a, IQueryable<P> q, string s, string t, int i, P p, bool c, IEnumerable<int> k) { U(e.Select(x => x as object).Any(x => x != null)); U(k.Select(x => (object)x).Select(x => x as int?).Any(x => x != null)); U(e.Select(x => (P)x).Any(x => x != null)); U(e.Select(x => x as object).Any(x => null != x)); U(e.Select(x => x as object).Any(y => y != null && y != p)); U(e.Select(x => x as object).Any(x => x != null && c && x != p)); U(e.Select(x => x as object).Any(x => c && x != null)); U(e.Select(x => x as object).Any(x => x is not null)); U(e.Select((x, z) => x as object).Any(x => x != null)); U(q.Select(x => x as object).Any(x => x != null)); } //~ ReplaceWithOfType.Any.1 ReplaceWithOfType.Any.2
}
}
