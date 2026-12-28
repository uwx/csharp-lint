// rules: CA1851 CA2000 CA2025 CA2213
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Threading.Tasks;
using System.Threading;
using System;

namespace O1
{
public sealed class Own : IDisposable { public int P { get; set; } public CancellationTokenSource? Q { get; set; } public static Own Create() => new Own(); public void Go() { } public void Close() { } public void Dispose() { } }
public class T
{
    private CancellationTokenSource? _f; private readonly List<CancellationTokenSource> _l = new(); public CancellationTokenSource Prop => _l[0]; static void Take(CancellationTokenSource c) { } static void Out(out int a) { a = 1; } CancellationTokenSource Get() => _l[0]; static CancellationTokenSource Make() { return new CancellationTokenSource(); }
    public void A1(bool b) { var x = new CancellationTokenSource(); x.Cancel(); } //~ CA2000
    public void A2(bool b) { using var x = new CancellationTokenSource(); x.Cancel(); }
    public void A3(bool b) { using (var x = new CancellationTokenSource()) { x.Cancel(); } }
    public void A4(bool b) { var x = new CancellationTokenSource(); x.Dispose(); }
    public void A5(bool b) { var x = new CancellationTokenSource(); x.Cancel(); x.Dispose(); }
    public void A6(bool b) { var x = new CancellationTokenSource(); try { x.Cancel(); } finally { x.Dispose(); } }
    public void A7(bool b) { var x = new CancellationTokenSource(); if (b) x.Dispose(); } //~ CA2000
    public void A8(bool b) { var x = new CancellationTokenSource(); Take(x); } //~ CA2000
    public void A9(bool b) { new CancellationTokenSource().Cancel(); } //~ CA2000
    public void B1(bool b) { _ = new CancellationTokenSource(); } //~ CA2000
    public void B2(bool b) { _f = new CancellationTokenSource(); }
    public void B3(bool b) { var x = new CancellationTokenSource(); _f = x; }
    public void B4(bool b) { var x = new CancellationTokenSource(); _l.Add(x); }
    public void B5(bool b) { _l.Add(new CancellationTokenSource()); }
    public void B6(bool b) { var x = new CancellationTokenSource(); Action a = () => x.Cancel(); a(); x.Dispose(); }
    public void B8(bool b) { CancellationTokenSource x = null; if (b) x = new CancellationTokenSource(); x?.Dispose(); }
    public void B9(bool b) { var x = new CancellationTokenSource(); if (b) return; x.Dispose(); } //~ CA2000
    public void C1(bool b) { var s = new StreamReader(new FileStream("a", FileMode.Open)); s.Dispose(); }
    public void C2(bool b) { using var s = new StreamReader(new FileStream("a", FileMode.Open)); }
    public void C3(bool b) { var f = File.OpenRead("a"); f.ReadByte(); } //~ CA2000
    public void C4(bool b) { using var f = File.OpenRead("a"); }
    public void C5(bool b) { var m = new MemoryStream(); m.ReadByte(); }
    public void C6(bool b) { var m = new StringReader("a"); m.Read(); }
    public void C7(bool b) { var h = new HttpClient(); h.CancelPendingRequests(); } //~ CA2000
    public void C8(bool b) { using var h = new HttpClient(new HttpClientHandler()); } //~ CA2000
    public void C9(bool b) { using var h = new HttpClient(new HttpClientHandler(), true); } //~ CA2000
    public void D1(bool b) { var t = Task.Run(() => { }); t.Wait(); }
    public void D2(bool b) { var o = Own.Create(); o.Go(); } //~ CA2000
    public void D3(bool b) { var o = new Own(); o.Go(); } //~ CA2000
    public void D4(bool b) { var o = new Own { P = 1 }; o.Go(); } //~ CA2000
    public void D5(bool b) { foreach (var q in new List<int>()) { } }
    public void D6(bool b) { var e = new List<int>().GetEnumerator(); e.MoveNext(); }
    public void D7(bool b) { var o = new Own(); o.Close(); }
    public void D8(bool b) { object o = new CancellationTokenSource(); Console.WriteLine(o); } //~ CA2000
    public void D9(bool b) { var arr = new[] { new CancellationTokenSource() }; Console.WriteLine(arr); }
    public void E1(bool b) { var x = new CancellationTokenSource(); try { x.Cancel(); x.Dispose(); } catch (Exception) { } } //~ CA2000
    public void E2(bool b) { var x = new CancellationTokenSource(); throw new Exception(); }
    public void E3(bool b) { var x = new CancellationTokenSource(); var y = x; y.Dispose(); }
    public void E4(bool b) { CancellationTokenSource x; using (x = new CancellationTokenSource()) { } }
    public void E5(bool b) { var x = b ? new CancellationTokenSource() : null; x?.Cancel(); } //~ CA2000
    public void E6(bool b) { var x = new CancellationTokenSource(); Out(out _); Console.WriteLine(x); } //~ CA2000
    public void E7(bool b) { var r = new Own(); r.Q = new CancellationTokenSource(); r.Dispose(); }
    public void E8(bool b) { while (b) { var x = new CancellationTokenSource(); x.Cancel(); } } //~ CA2000
    public void E9(bool b) { var x = new CancellationTokenSource(); lock (x) { } ((IDisposable)x).Dispose(); }
    public void F1(bool b) { Process.Start("a"); }
    public void F2(bool b) { var p = Process.Start("a"); p.WaitForExit(); }
    public void F3(bool b) { var t = new Timer(_ => { }); t.Change(1, 1); } //~ CA2000
    public void F4(bool b) { var s = new SemaphoreSlim(1); s.Wait(); } //~ CA2000
    public void F5(bool b) { var r = _l[0]; r.Cancel(); }
    public void F6(bool b) { var x = Prop; x.Cancel(); }
    public void F7(bool b) { var x = Get(); x.Cancel(); }
    public void F8(bool b) { var x = Make(); x.Cancel(); } //~ CA2000
    public void F9(bool b) { using var b1 = new BinaryReader(File.OpenRead("a")); }
    public CancellationTokenSource R1() { var x = new CancellationTokenSource(); return x; }
    public CancellationTokenSource R2() => new CancellationTokenSource();
    public CancellationTokenSource R3(bool b) { var x = new CancellationTokenSource(); if (b) throw new InvalidOperationException(); return x; }
    public Stream R4() { var x = File.OpenRead("a"); x.ReadByte(); return x; }
    public StreamReader R5() => new StreamReader(File.OpenRead("a"));
    public IEnumerable<int> R6() { var x = new CancellationTokenSource(); yield return 1; x.Dispose(); }
    public async Task R7() { var x = new CancellationTokenSource(); await Task.Delay(1, x.Token).ConfigureAwait(false); } //~ CA2000
    public async Task R8() { await using var f = File.OpenRead("a"); }
    public async Task R9() { var f = File.OpenRead("a"); await f.DisposeAsync().ConfigureAwait(false); }
    public (CancellationTokenSource, int) S1() { var x = new CancellationTokenSource(); return (x, 1); }
    public Own S2() { return new Own { Q = new CancellationTokenSource() }; }
    public void S3(out CancellationTokenSource c) { c = new CancellationTokenSource(); }
    public void S4(ref CancellationTokenSource c) { var x = new CancellationTokenSource(); c = x; }
    public Lazy<Own> S5() => new Lazy<Own>(() => new Own());
}
public class G1 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { GC.SuppressFinalize(this); } } //~ CA2213
public class G2 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { _a.Dispose(); GC.SuppressFinalize(this); } }
public class G3 : IDisposable { private readonly CancellationTokenSource _a; public G3(CancellationTokenSource a) { _a = a; } public void Dispose() { GC.SuppressFinalize(this); } }
public class G4 : IDisposable { private CancellationTokenSource? _a; public void Set() { _a = new(); } public void Dispose() { GC.SuppressFinalize(this); } } //~ CA2213
public class G5 : IDisposable { private CancellationTokenSource? _a = new(); public void Dispose() { _a?.Dispose(); GC.SuppressFinalize(this); } }
public class G6 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { Clean(); GC.SuppressFinalize(this); } void Clean() { _a.Dispose(); } }
public class G7 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { using (_a) { } GC.SuppressFinalize(this); } }
public class G8 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { var x = _a; x.Dispose(); GC.SuppressFinalize(this); } }
public class G9 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { Dispose(true); GC.SuppressFinalize(this); } protected virtual void Dispose(bool d) { } } //~ CA2213
public class H1 : IDisposable { private readonly CancellationTokenSource _a = new(); public void Dispose() { Dispose(true); GC.SuppressFinalize(this); } protected virtual void Dispose(bool d) { if (d) _a.Dispose(); } }
public class H2 : IDisposable { private static readonly CancellationTokenSource _a = new(); public void Dispose() { GC.SuppressFinalize(this); } }
public class H3 : IDisposable { public CancellationTokenSource A { get; } = new(); public void Dispose() { GC.SuppressFinalize(this); } }
public class H4 : IDisposable { private readonly FileStream _a = File.OpenRead("a"); public void Dispose() { GC.SuppressFinalize(this); } } //~ CA2213
public class H5 : IDisposable { private readonly HttpClient _a = new(); public void Dispose() { _a.CancelPendingRequests(); GC.SuppressFinalize(this); } } //~ CA2213
public class H6 : IDisposable { private readonly MemoryStream _a = new(); public void Dispose() { GC.SuppressFinalize(this); } }
public class H7 : IDisposable { private readonly StreamReader _a = new(File.OpenRead("a")); public void Dispose() { _a.Close(); GC.SuppressFinalize(this); } }
public class H8 : IDisposable { private readonly List<CancellationTokenSource> _a = new(); public void Dispose() { GC.SuppressFinalize(this); } }
public class H9 : IDisposable { private readonly SemaphoreSlim _a = new(1), _b = new(1); public void Dispose() { _b.Dispose(); GC.SuppressFinalize(this); } } //~ CA2213
public class I1 : IDisposable { private CancellationTokenSource _a; public I1() { _a = new(); } public void Dispose() { Console.WriteLine(_a); GC.SuppressFinalize(this); } } //~ CA2213
public class I2 : IDisposable { private Task _a = Task.CompletedTask; private Timer _t = new(_ => { }); public void Dispose() { Interlocked.Exchange(ref _t, null!)?.Dispose(); Console.WriteLine(_a); GC.SuppressFinalize(this); } } //~ CA2213
public class I3 : IAsyncDisposable { private readonly CancellationTokenSource _a = new(); public ValueTask DisposeAsync() { GC.SuppressFinalize(this); return default; } } //~ CA2213
public class I4 : G9 { private readonly CancellationTokenSource _z = new(); public CancellationTokenSource Z() => _z; } //~ CA2213
public class I5 : G9 { private readonly CancellationTokenSource _z = new(); protected override void Dispose(bool d) { base.Dispose(d); } } //~ CA2213
public static class Un { public static Task A() { using var m = new CancellationTokenSource(); return Task.Delay(1, m.Token); } public static Task B() { using var m = new MemoryStream(); return m.WriteAsync(new byte[1]).AsTask(); } public static async Task C() { using var m = new MemoryStream(); await m.WriteAsync(new byte[1]).ConfigureAwait(false); } public static Task D() { using var m = new MemoryStream(); return Do(m); } static Task Do(Stream s) => Task.CompletedTask; public static void E() { using var m = new MemoryStream(); _ = Do(m); var t = Do(m); Do(m).Wait(); t.Wait(); } public static Task F() { using (var m = new MemoryStream()) { return Do(m); } } public static async Task G() { using var m = new MemoryStream(); var t = Do(m); await t.ConfigureAwait(false); } public static async Task H() { using var m = new MemoryStream(); var t = Do(m); await Task.Yield(); } } //~ CA2025 CA2025 CA2025 CA2025 CA2025 CA2025
}
namespace O3
{
public interface ISvc { void Use(IDisposable d); Stream Open(); }
public sealed class Res : IDisposable { private readonly Stream _s; public Res(Stream s) { _s = s; } public int Len => 1; public void Dispose() { _s.Dispose(); } public static Res Load(string p) { var s = File.OpenRead(p); return new Res(s); } public static Res Quick(string p) => new(File.OpenRead(p)); }
public sealed class Hold : IDisposable { public Hold(CancellationToken t) { Console.WriteLine(t); } public void Dispose() { } }
public class T
{
    private Stream? _s; private readonly Dictionary<string, Stream> _d = new(); private HttpClient? _c;
    public static byte[] Hash(byte[] b) { var h = SHA256.Create(); return h.ComputeHash(b); } //~ CA2000
    public static byte[] Hash2(byte[] b) { using var h = SHA256.Create(); return h.ComputeHash(b); }
    public static string Read(string p) { var r = new StreamReader(p); var t = r.ReadToEnd(); r.Close(); return t; }
    public static string Read2(string p) { var r = new StreamReader(p); return r.ReadToEnd(); } //~ CA2000
    public static string Read3(string p) { return new StreamReader(p).ReadToEnd(); } //~ CA2000
    public static string Read4(string p) => new StreamReader(p).ReadToEnd(); //~ CA2000
    public void Reg(string p) { var s = File.OpenRead(p); _d[p] = s; }
    public void Reg2(string p) { var s = File.OpenRead(p); _d.Add(p, s); }
    public void Reg3(string p) { var s = File.OpenRead(p); if (!_d.TryAdd(p, s)) { s.Dispose(); } }
    public void Svc(ISvc v) { var c = new CancellationTokenSource(); v.Use(c); } //~ CA2000
    public void Svc2(ISvc v) { var c = v.Open(); c.ReadByte(); }
    public void Cond(string p, bool b) { var s = File.OpenRead(p); if (b) { _s = s; } else { s.Dispose(); } }
    public void Cond2(string p, bool b) { var s = File.OpenRead(p); if (b) { s.Dispose(); } else { s.Close(); } }
    public static Res Mk(string p) { var s = File.OpenRead(p); return new Res(s); }
    public static void Mk2(string p) { var r = Res.Load(p); Console.WriteLine(r.Len); } //~ CA2000
    public static void Mk3(string p) { var r = Res.Quick(p); Console.WriteLine(r.Len); } //~ CA2000
    public static void Mk4(string p) { var s = File.OpenRead(p); using var r = new Res(s); Console.WriteLine(r.Len); }
    public static void Lp(string[] ps) { foreach (var p in ps) { var s = File.OpenRead(p); if (s.Length == 0) { continue; } s.Dispose(); } } //~ CA2000
    public static void Lp2(string[] ps) { foreach (var p in ps) { var s = File.OpenRead(p); s.Dispose(); } }
    public static void Cp(string a, string b) { using var i = File.OpenRead(a); var o = File.Create(b); i.CopyTo(o); } //~ CA2000
    public static void Cp2(string a, string b) { using var i = File.OpenRead(a); using var o = File.Create(b); i.CopyTo(o); }
    public static void Wr(string p) { var w = new StreamWriter(p); w.WriteLine("a"); w.Flush(); } //~ CA2000
    public static void Wr2(string p) { var f = new FileStream(p, FileMode.Open); var w = new StreamWriter(f); w.WriteLine("a"); w.Dispose(); }
    public static void Wr3(string p) { var w = File.CreateText(p); w.WriteLine("a"); } //~ CA2000
    public static void Wr4(string p) { File.Create(p).Dispose(); File.Create(p); File.Create(p).Close(); } //~ CA2000
    public static async Task Ht(Uri u) { var c = new HttpClient(); var r = await c.GetAsync(u).ConfigureAwait(false); Console.WriteLine(r.StatusCode); } //~ CA2000
    public static async Task Ht2(HttpClient c, Uri u) { var m = new HttpRequestMessage(HttpMethod.Get, u); await c.SendAsync(m).ConfigureAwait(false); } //~ CA2000
    public static async Task Ht3(HttpClient c, Uri u) { using var m = new HttpRequestMessage(HttpMethod.Get, u) { Content = new StringContent("a") }; await c.SendAsync(m).ConfigureAwait(false); }
    public static async Task Ht4(HttpClient c, Uri u) { var k = new StringContent("a"); await c.PostAsync(u, k).ConfigureAwait(false); } //~ CA2000
    public static async Task Ht5(HttpClient c, Uri u) { await c.PostAsync(u, new StringContent("a")).ConfigureAwait(false); } //~ CA2000
    public static void Lk() { var l = new ReaderWriterLockSlim(); l.EnterReadLock(); try { Console.WriteLine(1); } finally { l.ExitReadLock(); } } //~ CA2000
    public static void Tk() { var c = new CancellationTokenSource(1); using var h = new Hold(c.Token); } //~ CA2000
    public static void Rg() { var c = new CancellationTokenSource(1); c.Token.Register(() => { }); } //~ CA2000
    public static void Tm() { var t = new Timer(_ => { }, null, 1, 1); GC.KeepAlive(t); } //~ CA2000
    public static void Nl(bool b) { Stream? s = null; try { s = File.OpenRead("a"); s.ReadByte(); } finally { s?.Dispose(); } }
    public static void Nl2(bool b) { Stream? s = null; try { s = File.OpenRead("a"); s.ReadByte(); } finally { if (s != null) { s.Dispose(); } } }
    public static void Nl3(bool b) { Stream? s = null; if (b) { s = File.OpenRead("a"); } Console.WriteLine(s); } //~ CA2000
    public static void Sk() { var s = new Socket(SocketType.Stream, ProtocolType.Tcp); s.Connect("a", 1); s.Shutdown(SocketShutdown.Both); s.Close(); }
    public static Stream? Tr(string p) { var s = File.OpenRead(p); try { s.ReadByte(); return s; } catch (IOException) { s.Dispose(); return null; } }
    public static List<Stream> Ls(string p) { var s = File.OpenRead(p); var l = new List<Stream> { s }; return l; }
    public static Stream[] Ar(string p) { var s = File.OpenRead(p); return new Stream[] { s }; }
    public static void Ow(string p) { Consume(File.OpenRead(p)); Drop(File.OpenRead(p)); Peek(File.OpenRead(p)); } //~ CA2000 CA2000
    static void Consume(Stream s) { s.Dispose(); } static void Drop(Stream s) { Console.WriteLine(1); } static void Peek(Stream s) { Console.WriteLine(s.Length); }
    public static void Rn(byte[] b) { var g = RandomNumberGenerator.Create(); g.GetBytes(b); } //~ CA2000
    public static void Sb() { var w = new StringWriter(); w.Write("a"); Console.WriteLine(w.ToString()); } //~ CA2000
    public static void Td() { var t = new Thread(() => { }); t.Start(); var e = new ManualResetEventSlim(); e.Wait(1); var s = new BufferedStream(new MemoryStream()); s.ReadByte(); } //~ CA2000 CA2000
}
public class Fa : IDisposable { private readonly SHA256 _h = SHA256.Create(); private readonly StreamWriter _w; private readonly Res _r = Res.Load("a"); public Fa() { _w = File.CreateText("a"); } public void Dispose() { GC.SuppressFinalize(this); Console.WriteLine(_h); Console.WriteLine(_r); } } //~ CA2213 CA2213 CA2213
public sealed class Fb : IDisposable { private readonly Stream _a = File.OpenRead("a"), _b = File.OpenRead("b"); public void Dispose() { foreach (var s in new[] { _a, _b }) { s.Dispose(); } } } //~ CA2213 CA2213
public sealed class Fc : IAsyncDisposable { private readonly Stream _a = File.OpenRead("a"); private readonly HttpClient _c = new(); public async ValueTask DisposeAsync() { await _a.DisposeAsync().ConfigureAwait(false); } } //~ CA2213
public sealed class Fd : IDisposable { private CancellationTokenSource? _a = new(); public void Dispose() { Free(ref _a); } static void Free(ref CancellationTokenSource? c) { c?.Dispose(); c = null; } }
public static class En
{
    public static int A(IEnumerable<string> s) { if (!s.Any()) { throw new ArgumentException("x"); } return s.Count(); } //~ CA1851 CA1851
    public static int B(IEnumerable<string> s) { var l = s as IList<string> ?? s.ToList(); return l.Count + l.Count(); }
    public static int C(IEnumerable<string> s) { ArgumentNullException.ThrowIfNull(s); var a = s.ToArray(); return a.Length + a.Count(); }
    public static int D(IEnumerable<string> s) { var g = s.GroupBy(x => x); var n = g.Count(); foreach (var x in g) { n += x.Count(); } return n; } //~ CA1851 CA1851 CA1851
    public static string E(IEnumerable<string> s) { var sb = new StringBuilder(); foreach (var x in s) { sb.Append(x); } return sb + string.Concat(s); }
    public static int F(IEnumerable<string> s) { return s.Max(x => x.Length) - s.Min(x => x.Length); } //~ CA1851 CA1851
    public static int G(IEnumerable<string> s, int n) { return n > 0 ? s.Count() : s.Sum(x => x.Length); }
    public static int H(string[] s) { var q = s.Where(x => x.Length > 1); var n = 0; for (var i = 0; i < q.Count(); i++) { n += q.ElementAt(i).Length; } return n; } //~ CA1851 CA1851
    public static bool I(IEnumerable<string> s, IEnumerable<string> t) { return s.Except(t).Any() || t.Except(s).Any(); } //~ CA1851 CA1851 CA1851 CA1851
    public static int J(Dictionary<string, int> d) { var k = d.Select(x => x.Key); return k.Count() + k.First().Length; } //~ CA1851 CA1851
    public static int K(IEnumerable<string> s) { using var e = s.GetEnumerator(); return e.MoveNext() ? s.Count() : 0; }
    public static async Task<int> L(IEnumerable<string> s) { var a = s.Count(); await Task.Yield(); return a + s.Count(); } //~ CA1851 CA1851
    public static int M(IEnumerable<string> s) { try { return s.Count(); } catch (InvalidOperationException) { return s.Count(); } } //~ CA1851 CA1851
    public static int N(string p) { var q = File.ReadLines(p); return q.Count() + q.Count(); } //~ CA1851 CA1851
    public static int O(IEnumerable<string> s) { switch (s.FirstOrDefault()) { case null: return 0; default: return s.Count(); } } //~ CA1851 CA1851
    public static int P(IEnumerable<string> s) { var hs = new HashSet<string>(s); return hs.Count + s.Count(); } //~ CA1851 CA1851
    public static int Q(IEnumerable<string> s) { foreach (var x in s) { if (x.Length > 1) { return s.Count(); } } return 0; } //~ CA1851 CA1851
}
}
