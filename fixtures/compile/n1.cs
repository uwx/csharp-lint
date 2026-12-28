using System.Collections;
using System.Diagnostics;
using System.Diagnostics.CodeAnalysis;
using System.Runtime.CompilerServices;
using System.Text;

namespace n1;

public class Dr : Bs { } public class Bs { } public sealed class Sl { }
[Flags] public enum Fl { None = 0, A = 1, B = 2 } public enum Nf { A = 1, B = 2 }
public class T1
{
    private static bool C(int x = 0) => x > 1;
    private static void Pf(string f, params object[] a) => Console.WriteLine(f, a);
    private static void Df(int a, int b = 5, string s = "x") => Console.WriteLine(a + b + s);
    private static void Pa(params int[] a) => Console.WriteLine(a.Length);
    private static void Dl(Action a) => a();
    private static string Nm([CallerMemberName] string n = "") => n;
    private int _i; private readonly object _lk = new(); private List<int> _l = new(); private string _s = "";
    public void Statements(int n, bool b, object o, string s, List<int> l, int[] a, Dictionary<int, int> d, HashSet<int> h, Bs bs, int? q, Fl f, Nf e)
    {
        ;
        if (b) ;
        for (int i = 0; i < n; i++) ;
        for (int i = 0; i < n; i++) { }
        while (C()) { }
        while (C()) ;
        for (; true;) { if (b) break; }
        for (; ;) { if (b) break; }
        foreach (var x in l) ;
        { ; }
        if (b = C()) { Console.WriteLine(1); }
        if ((b = C())) { Console.WriteLine(1); }
        while (b = C()) { Console.WriteLine(1); }
        b = n == 1 ? true : true;
        n = b ? 1 : 1;
        n = b ? 1 : 2;
        n = b ? n + 1 : n + 1;
        b = b ? true : false;
        b = b ? false : true;
        b = C() ? true : b;
        b = C() ? b : false;
        b = C() ? false : b;
        b = !(n == 1);
        b = !(n > 1);
        b = !(n == 1 && C());
        b = !(o is string);
        b = !(o is string t1 && t1.Length > 1);
        b = !(o == null);
        b = !b;
        b = !!b;
        try { C(); } finally { }
        try { C(); } catch { }
        try { C(); } catch (Exception) { }
        try { C(); } catch (Exception ex) { }
        try { C(); } catch (InvalidOperationException) { }
        try { C(); } catch { /* why */ }
        try { C(); } catch (Exception) { C(); }
        try { C(); } catch (Exception) when (b) { }
        try { try { C(); } finally { C(); } } catch (ArgumentException) { C(); }
        Fl f1 = f | Fl.A; Nf e1 = e | Nf.A; e1 |= Nf.B; e1 = ~e; b = (e & Nf.A) != 0; Console.WriteLine($"{f1}{e1}{b}");
        double r1 = n / 2; double r2 = n / 2.0; float r3 = 1 / 3; double r4 = (n + 1) / n; double r5 = (double)(n / 2); double r6 = 4 / 2; Console.WriteLine(r1 + r2 + r3 + r4 + r5 + r6); Math.Sqrt(n / 2);
        int m1 = n / 0 == 1 ? 1 : 2;
        n = n << 0; n = n << 32; n = n << 33; n = 0 << n; n = n >> 32; long lg = 1L << 64; lg = lg << 32; Console.WriteLine(lg);
        n = n + 0; n = n * 1; n = n - 0; n = n / 1; n = n * 0; n = 0 + n; n = n | 0; n = n & 0; n = n ^ 0; n = n % 1; n += 0; n *= 1; n = n & -1;
        n = Math.Abs(Math.Abs(n)); n = Math.Abs(n * n); n = Math.Clamp(n, 5, 1); n = Math.Clamp(n, 1, 5); n = Math.Max(n, n); n = Math.Sign(n);
        Console.WriteLine(o.GetType() == typeof(Bs)); Console.WriteLine(typeof(Bs).GetType()); Console.WriteLine(o.GetType().GetType());
        s = string.Format("a"); s = string.Format("{0}", n); s = string.Format("{0} {1}", n, b); s = string.Format("{0}", n, b); s = string.Format("{1}", n); s = string.Format("{0", n); s = string.Format(s, n);
        Console.WriteLine("{0}", n); Console.WriteLine("{0} {1}", n); Console.WriteLine("{0}"); Console.WriteLine(string.Format("{0}", n)); Pf("{0}", n); Pf("{0} {1}", n);
        s = $"a"; s = $"{s}"; s = $"{n}"; s = $"{s}{n}"; s = $"{n.ToString()}"; s = $"{n.ToString("X")}"; s = $"{s.ToString()}"; s = $"{"abc"}"; s = $"{$"{n}a"}b"; s = $"{'c'}"; s = $"{string.Format("{0}", n)}"; s = $"{s.PadLeft(5)}"; s = $"{1}";
        s = @"abc"; s = @"a\b"; s = $@"abc{n}"; s = @"a""b"; int @n2 = 1; int @class = 1; Console.WriteLine(@n2 + @class);
        foreach (var c in s.ToCharArray()) Console.WriteLine(c); n = s.ToCharArray().Length; var ca = s.ToCharArray(); char c0 = s.ToCharArray()[0]; Console.WriteLine(ca.Length + c0);
        Df(1, 5); Df(1, 5, "x"); Df(1, 6, "x"); Df(1, b: 5); Df(1, 6); Nm("a"); Nm(nameof(Statements)); Nm(""); Df(1, s: "x");
        Pa(new int[] { 1, 2 }); Pa(new[] { 1 }); Pa([1, 2]); Pa(new int[0]); Pa(Array.Empty<int>()); Pa(); Pa(a);
        Dl(new Action(() => C())); Dl(delegate { C(); }); Action a1 = new Action(Foo); Dl(() => Foo()); Dl(() => { Foo(); }); a1 += new Action(Foo); l.ForEach(x => Bar(x)); l.ForEach((int x) => Bar(x)); l.ForEach((x) => Bar(x)); l.Select(x => Baz(x)).ToList(); l.ForEach(x => { Bar(x); }); l.Select(x => { return x; }).ToList(); l.ForEach(x => Bar(x + 1)); l.ForEach(x => this.Inst(x));
        ((Action)(() => C()))(); new Action(() => C())();
        int? q1 = new int?(5); int? q2 = new Nullable<int>(5); Console.WriteLine(q1 + q2); int[] a2 = new int[2] { 1, 2 }; int[] a3 = new int[] { 1, 2 }; Console.WriteLine(a2.Length + a3.Length); Array.Empty<int>(); var a4 = new int[0]; int[] a5 = new int[0]; var a6 = new List<int>(0); var a7 = new List<int>(new int[0]); var a8 = new List<int>(2) { 1, 2 }; Console.WriteLine(a4.Length + a5.Length + a6.Count + a7.Count + a8.Count);
        l.Cast<int>().ToList(); l.OfType<int>().ToList(); l.ToList().ToList(); foreach (var x in l.ToList()) Console.WriteLine(x); l.OrderBy(x => x).OrderBy(x => -x).ToList(); l.OrderBy(x => x).ThenBy(x => -x).ToList(); l.OrderBy(x => x).Where(x => x > 1).OrderBy(x => x).ToList();
        b = !l.Any(x => x > 1); b = !l.All(x => x > 1); b = !l.Any(x => !(x > 1)); b = l.All(x => !(x > 1)); b = !l.Any(x => x == 1); b = !l.Any(); b = !l.All(x => x != 1); b = !l.Any(x => x != 1); b = !l.Any(x => !C(x));
        if (!h.Contains(1)) h.Add(1); if (h.Contains(1)) h.Remove(1); if (!h.Contains(1)) { h.Add(1); C(); } if (d.ContainsKey(1)) d.Remove(1); if (d.ContainsKey(1)) { d.Remove(1); } if (l.Contains(1)) l.Remove(1); if (d.TryGetValue(1, out var dv)) { n = dv; } else { n = 0; } n = d.TryGetValue(1, out var dw) ? dw : 0; n = d.TryGetValue(1, out var dx) ? dx : 5;
        if (!d.ContainsKey(1)) d[1] = 1; else d[1] = 2; h.Contains(1); if (o is Bs) { var z = (Bs)o; Console.WriteLine(z); } if (o as Bs != null) C(); if ((o as Bs) == null) C(); if ((o as Bs) is null) C(); if (typeof(Bs).IsAssignableFrom(o.GetType())) C(); if (typeof(Bs).IsInstanceOfType(o)) C(); if (o != null && typeof(Bs).IsAssignableFrom(o.GetType())) C();
        a[a.Length - 1] = 1; n = a[^1]; n = a[^0]; n = a[-1]; n = l[-1]; s = s[0..]; s = s[..^0]; s = s[..s.Length]; s = s[0..^0]; s = s[..]; s = s[1..^0]; s = s[0..3];
        n = q ?? 0; n = q.HasValue ? q.Value : 0; n = q != null ? q.Value : 0; n = q == null ? 0 : q.Value; s = s != null ? s : "a"; s = s == null ? "a" : s; q = q ?? 1; s = s ?? "b"; o = o != null ? o : new object(); s = o != null ? o.ToString() : null;
        if (o is not null and Bs) C(); if (o is not not Bs) C(); if (o is not (not Bs)) C(); if (n is not > 5) C(); if (n is not (> 5)) C(); if (n is not (1 or 2)) C(); if (n is (1)) C(); if (n is (> 1 and < 5)) C(); if (o is object) C(); if (s is string) C(); if (s is { }) C(); if (o is Bs { }) C(); if (o is Bs { } y1) C(); if (o is { } y2) C(); if (o is Bs _) C(); if (o is var y3) C(); if (n is >= 1 and <= 5 and > 0) C(); if (o is string and { Length: 1 }) C(); if (o is string { Length: var ln }) C(); if (o is KeyValuePair<Bs, Bs> { Key: { } }) C();
        Console.WriteLine(nameof(List<int>)); Console.WriteLine(typeof(Bs).Name); Console.WriteLine(typeof(List<int>).Name); Console.WriteLine(nameof(Bs)); Console.WriteLine(typeof(T1).Name + "a"); var ty = Type.EmptyTypes; ty = new Type[0]; ty = new Type[] { }; EventArgs ea = new EventArgs(); ea = EventArgs.Empty; Console.WriteLine(ty.Length + ea.ToString());
        n = default(int); n = default; int dd = default(int); var de = default(int); TimeSpan ts = default; ts = default; CancellationToken ct = default; Guid gu = default; ct = default(CancellationToken); s = default; string? sn = default; Console.WriteLine($"{ts}{ct}{gu}{sn}{dd}{de}"); Use(default); UseC(default); UseI(default);
        (int, string) tu = (n, s); (int a, string b) tv = (a: n, b: s); (int a, string b) tw = (n, b: s); var tx = (n: n, s: s); var tz = (n, s); Console.WriteLine(tu.Item1 + tv.a + tw.a + tx.n + tz.n); (int e3, _) = tu; (var g1, var g2) = tu; var (g3, g4) = tu; (int g5, string g6) = tu; (_, _) = tu; Console.WriteLine($"{e3}{g1}{g2}{g3}{g4}{g5}{g6}"); _ = n; _ = C(); var _x = 1; var unusedV = C();
        b = s.IndexOf("a") >= 0; b = s.IndexOf("a") != -1; b = s.IndexOf('a') == 0; b = s == "a" + "b"; b = s.Equals("a"); b = string.Compare(s, "a") == 0; b = s.ToLower() == "a"; b = string.Equals(s, "a"); b = s.StartsWith("a"); b = s.CompareTo("a") == 0; n = s.IndexOf("a"); b = s.EndsWith("a"); n = s.LastIndexOf("a");
        checked { n = 1; } unchecked { n = n + 1; } n = checked(1); n = unchecked(n + 1); checked { n = n + 1; } checked { checked { n = n + 1; } } unsafe { n = 1; } unsafe { int* p = &n; *p = 1; }
        lock (this) { C(); } lock (typeof(Bs)) { C(); } lock ("a") { C(); } lock (_lk) { C(); } lock (new object()) { C(); } var sem = new SemaphoreSlim(1); lock (sem) { C(); } var lkk = new Lock(); lock (lkk) { C(); }
        using var hc = new HttpClient(); using (var hc2 = new HttpClient()) { C(); } var hc3 = new HttpClient(); var ms = new MemoryStream(); ms.Read(new byte[1], 0, 1); var got = ms.Read(new byte[1], 0, 1); ms.Read(new byte[1]); Console.WriteLine(got + $"{hc3}"); ms.Dispose(); GC.SuppressFinalize(this); GC.SuppressFinalize(new Fz());
        new Bs(); new StringBuilder(5, 5); new StringBuilder('a'); new string('a', 3); var sb = new StringBuilder(); sb.Append(string.Format("{0}", n)); sb.AppendFormat("{0}", n); sb.AppendFormat("a"); sb.Append($"{n}"); sb.Append(n.ToString()); sb.Append(s + "a"); sb.Append("a" + n); Console.WriteLine(sb);
        for (int i = 0; i < 5; i++) { Span<int> sp = stackalloc int[2]; Console.WriteLine(sp.Length); } object ob = new string[1]; object[] oa = new string[1]; oa[0] = 1; Bs[] ba = new Dr[1]; IEnumerable<object> ie = new string[1]; Console.WriteLine($"{ob}{oa}{ba}{ie}"); TakeO(new string[1]); TakeP("a", "b"); TakeP(new string[1]);
        goto end; unusedLabel: C(); end: C(); switch (n) { case 1: case 2: default: C(); break; } switch (n) { case 1: C(); break; case 2: default: break; } n = n switch { 1 => 2, 2 => 2, _ => 3 }; n = n switch { 1 => 2, _ => 2 }; n = n switch { 1 => 3, 2 => 3, _ => 3 }; s = f switch { Fl.A => "a", _ => throw new ArgumentOutOfRangeException() }; s = e switch { Nf.A => "a", Nf.B => "b", _ => throw new Exception() };
        n = b ? 1 : n == 1 ? 2 : n == 3 ? 4 : 5; n = n == 1 ? 1 : n == 2 ? 2 : n == 3 ? 3 : 4; if (b) { C(); } else { } if (b) { } else { C(); } int s1 = 0, s2 = 1; s1 = s2 = n; Console.WriteLine(s1 + s2); n = n; this._i = this._i; _i = _i; b = n == n; b = b == b; b = _i == _i; b = b == true; b = b != false; b = true && b; b = b || false; b = b && b; b = b | b; b = n > 1 && n > 1; b = n > 1 || n > 1;
    }
    private void Inst(int i) => _i = i; private static void Foo() { } private static void Bar(int i) { } private static int Baz(int i) => i; private static void Use(TimeSpan t) { } private static void UseC(CancellationToken t) { } private static void UseI(int t) { } private static void TakeO(object[] o) { } private static void TakeP(params object[] o) { }
}
public class Fz { ~Fz() { } }
