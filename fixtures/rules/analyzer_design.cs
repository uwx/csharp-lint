// rules: CA1003 CA1027 CA1043 CA1054 CA1055 CA1056 CA1058 CA1508 CA1517 CA1700 CA1713 CA1802 CA1810 CA1844 CA1859 CA1874 CA1875 CA2012 CA2026 CA2235 CA2237 CA2243
#nullable enable
using System;
using System.Buffers;
using System.Collections;
using System.Collections.Generic;
using System.Collections.Concurrent;
using System.Data;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Runtime.InteropServices;
using System.Runtime.Serialization;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
namespace a1;
public delegate void MyHandler(int a); public delegate void EvHandler(object s, EventArgs e); //~ CA1003
public class Ev1 { public event MyHandler? A; public event EvHandler? B; public event Action? C; public void R() { A?.Invoke(1); B?.Invoke(this, EventArgs.Empty); C?.Invoke(); } } //~ CA1003
public class Gen3<A, B, C> { } public class Gen2<TA, TB> { }
public enum Flagish { None = 0, A = 1, B = 2, C = 4 } public enum Resv { A, ReservedB } public enum Seq { A, B, C, D } //~ CA1027 CA1700
public class Idx { public int this[float a] => 1; public string this[string a] => a; public int this[int a, int b] => 1; public int this[Idx a] => 1; } //~ CA1043
public class EqOp { public static bool operator ==(EqOp a, EqOp b) => true; public static bool operator !=(EqOp a, EqOp b) => false; public override bool Equals(object? o) => true; public override int GetHashCode() => 1; }
public interface IVis { void F(); } public class Vis : IVis { void IVis.F() { } }
public class Uris { public void F(string url) { } public string GetUrl() => ""; public string MyUri { get; set; } = ""; public void G(string uriText, int a) { } public void H(string uri) { } public void H(Uri uri) { } } //~ CA1054 CA1055 CA1056
public class NatHide { [DllImport("user32.dll")] public static extern int MessageBox(IntPtr h, string t, string c, uint ty); }
public class HB { public virtual void F(string a) { } public void G(object a) { } } public class HD : HB { public void G(string a) { } public void F(object a) { } }
public class Deep0 { } public class Deep1 : Deep0 { } public class Deep2 : Deep1 { } public class Deep3 : Deep2 { } public class Deep4 : Deep3 { } public class Deep5 : Deep4 { } public class Deep6 : Deep5 { }
public class Null1 { public void F(string? s) { if (s == null) return; if (s == null) Console.WriteLine(1); int x = 1; if (x == 1) Console.WriteLine(2); } } //~ CA1508
public class Thr { public void F(string s, int n, object o) { if (string.IsNullOrEmpty(s)) throw new ArgumentException("m", nameof(s)); if (string.IsNullOrWhiteSpace(s)) throw new ArgumentException("m", nameof(s)); if (n < 0) throw new ArgumentOutOfRangeException(nameof(n)); if (o is null) throw new ArgumentNullException(nameof(o)); Console.WriteLine(s); } }
public class BeforeClosing { } public class EventsBeforeX { public event EventHandler? BeforeClose; public event EventHandler? AfterClose; public void R() { BeforeClose?.Invoke(this, EventArgs.Empty); AfterClose?.Invoke(this, EventArgs.Empty); } } //~ CA1713
public class Consts { public static readonly int A = 5; static readonly string B = "b"; internal static readonly int C = 1; public static readonly int D = Math.Abs(1); static int e; static Consts() { e = 5; } public static int E => e; public static string Bb => B + C; } //~ CA1802 CA1810
public class Lq { public async Task F(IQueryable<int> q, IEnumerable<int> e, Task t, CancellationToken c) { await Task.WhenAll(t); Task.WaitAll(t); if (e.Count() > 0) { } if (e.Any()) foreach (var x in e) Console.WriteLine(x); Console.WriteLine(e.First() + e.Last()); await Task.Yield(); } }
public class Strm : Stream { public override bool CanRead => true; public override bool CanSeek => true; public override bool CanWrite => true; public override long Length => 1; public override long Position { get; set; } public override void Flush() { } public override int Read(byte[] buffer, int offset, int count) => 0; public override long Seek(long offset, SeekOrigin origin) => 0; public override void SetLength(long value) { } public override void Write(byte[] buffer, int offset, int count) { } public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) => Task.FromResult(1); } //~ CA1844
public class Fmt { public void F(int a, StringBuilder sb) { var s = string.Format("{0}", a); var s2 = string.Format(CultureInfo.InvariantCulture, "x{0}y{1}", a, a); sb.AppendFormat(CultureInfo.InvariantCulture, "a{0}", a); s.StartsWith("a"); s.StartsWith("a", StringComparison.Ordinal); s2.EndsWith("b", StringComparison.Ordinal); Span<int> sp = new int[3]; for (int i = 0; i < sp.Length; i++) sp[i] = 0; } }
public class Dflt { IList<int> _l = new List<int>(); private IEnumerable<int> Get() => new List<int>(); IDictionary<int, int> _d = new Dictionary<int, int>(); public int U() { IList<int> x = new List<int>(); x.Add(1); return x.Count + _l.Count + _d.Count + Get().Count(); } void P(IList<int> a) { a.Add(1); } public void Q() { P(new List<int>()); } } //~ CA1859
public class Js { public int F(string s) { var d = JsonDocument.Parse(s).RootElement; var o = new JsonSerializerOptions(); JsonSerializer.Serialize(1, new JsonSerializerOptions()); return d.GetInt32(); } public ReadOnlyMemory<byte> Mm(Memory<byte> m, Span<int> s) { Console.WriteLine(s.Length); return m; } int Mp(Memory<byte> m, Span<int> s) { return s.Length + m.Length; } public void U() { Mp(default, default); } } //~ CA1517 CA2026
public class Dsp { public void F() { var f = new MemoryStream(); f.WriteByte(1); var h = new HttpClient(); Console.WriteLine(h); } public ValueTask<int> V() => new(1); public async Task G() { V(); var v = V(); await v; await v; var r = V().Result; V().GetAwaiter().GetResult(); Task<int> t = Task.Run(() => 1); await t.ConfigureAwait(false); } MemoryStream _m = new(); FileStream? _fs; public void H() { _fs = new FileStream("a", FileMode.Open); } } //~ CA2012
public class Dsp2 : IDisposable { MemoryStream _m = new(); public void Dispose() { GC.SuppressFinalize(this); } } public class Dsp3 : IDisposable { public MemoryStream M { get; } = new(); ~Dsp3() { } public void Dispose() { M.Dispose(); } }
public class Ser1 : ISerializable { public void GetObjectData(SerializationInfo i, StreamingContext c) { } } [Serializable] public class Ser2 : ISerializable { public void GetObjectData(SerializationInfo i, StreamingContext c) { } } [Serializable] public class Ser3 { public Deep0 D = new(); [NonSerialized] public Deep0 E = new(); } //~ CA2235 CA2237
public class Sq { public void F(IDbCommand c, string n) { c.CommandText = "select " + n; c.CommandText = $"select {n}"; } } public class Rx { public void F(string s) { Regex.IsMatch(s, "["); Regex.Match(s, "a").Success.ToString(); if (Regex.Match(s, "a").Success) { } var c = Regex.Matches(s, "a").Count; var r = new Regex("a(b"); var g = new Regex("abc"); } } //~ CA1874 CA1875
public class Guids { public class A { } public void F() { var a = "abc".IndexOf('a') > -1; ArrayPool<byte>.Shared.Rent(1); lock (typeof(int)) { } var l = new Lock(); lock (l) { } Monitor.Enter(l); throw new Exception(); } [Obsolete] public static void X() { } }
[AttributeUsage(AttributeTargets.All)] public sealed class PosAttribute : Attribute { public PosAttribute(string url) { U = url; } public string U { get; } } [Pos("not a url %%")] public class Pp { } //~ CA2243
