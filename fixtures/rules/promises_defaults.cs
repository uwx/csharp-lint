// rules: EventNeverInvoked.Global IncorrectConstantExpectedAnnotation IntVariableOverflow MemberHidesInterfaceMemberWithDefaultImplementation RegExpErrors RegExpInspections RemoveToList.1 RemoveToList.2 UnusedTupleComponentInReturnValue UseConfigureAwaitFalse UseConfigureAwaitFalseForAsyncDisposable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;

namespace J2;

// events
public class E1 { public virtual event EventHandler? A; public event EventHandler? B; protected virtual event EventHandler? C; internal virtual event Action? D; public virtual event Action? F { add { } remove { } } public void S(E1 e) { e.A += (_, _) => { }; } } //~ EventNeverInvoked.Global
public interface IE { event EventHandler? A; } //~ EventNeverInvoked.Global
public class E2 : IE { public virtual event EventHandler? A; }
public abstract class E3 { protected abstract event Action? A; internal abstract event Action? B; public abstract event Action? C; } //~ EventNeverInvoked.Global
public class E4 : E3 { protected override event Action? A; internal override event Action? B; public override event Action? C; public void X() { C?.Invoke(); } }

// default implementations
public interface ID { void M() { } int P => 1; void N(int a) { } static void S() { } event Action E { add { } remove { } } void Q(); int this[int i] => i; private void R() { } }
public class D1 : ID { private void M() { } private int P => 2; protected void N(int a) { } public void Q() { } private void R() { } private static void S() { } public void U() { M(); N(P); R(); S(); } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public class D2 : ID { void M(int a) { } internal string N(int a) => ""; public void Q() { } private event Action? E; protected int this[int i] => 1; public void U() { M(1); N(1); E?.Invoke(); } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public class D3 : ID { void ID.M() { } private void M() { } public void Q() { M(); } }
public abstract class D4 : D1 { private void M() { } protected void X() { M(); } }
public struct D5 : ID { private void M() { } public void Q() { M(); } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public class D6 : ID { public void M() { } public int P => 1; public void Q() { } }

public class T
{
    private readonly List<string> _s = ["a"]; private readonly IEnumerable<string> _q = ["a"];
    public void ToL(string w)
    {
        var a = _q.ToList().Count(x => x == ""); var b = _q.ToList().Any(); var c = _q.ToList().First(); var d = _q.ToList().Select(x => x).ToList(); var e = _q.ToArray().Any(x => x == ""); //~ RemoveToList.2
        var f = _s.ToList().Any(x => x == ""); var g = _q.ToList().Count; var h = _q.ToList().All(x => x == ""); var i = _q.ToList().Sum(x => x.Length); var j = _q.ToList().Max(x => x.Length);
        var k = _q.ToList().Where(x => x == ""); var l = _q.ToList().Single(x => x == ""); var m = _q.ToList().SingleOrDefault(x => x == ""); var n = _q.ToList().FirstOrDefault(); var o = _q.ToList().LastOrDefault(x => x == "");
        var p = _q.ToList().Average(x => x.Length); var q = _q.ToList().ToDictionary(x => x); var r = _q.ToList().ToArray(); var s = _q.ToList().Aggregate((x, y) => x + y); var t = _q.ToList().Min(x => x.Length); var u = _q.ToList().Contains(""); //~ RemoveToList.1
        var v = _q.ToList().OrderBy(x => x); var x1 = _q.ToList().Skip(1); var x2 = _q.ToList().Count(); var x3 = _q.ToList().Last(); var x4 = _q.Where(x => x == w).ToList().Any(x => x == ""); var x5 = _q.ToList().Distinct().Count(); var x6 = _q.ToList().ElementAt(1); var x7 = _q.ToHashSet().Count(x => x == ""); var x8 = _q.ToList().First(x => x == "");
        Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k}{l}{m}{n}{o}{p}{q}{r}{s}{t}{u}{v}{x1}{x2}{x3}{x4}{x5}{x6}{x7}{x8}");
        foreach (var x in _q.ToList()) Console.WriteLine(x); foreach (var x in _q.ToArray()) Console.WriteLine(x); _q.ToList().ForEach(Console.WriteLine);
        var y1 = _q.ToList().Cast<object>(); var y2 = _q.ToList().OfType<object>(); var y3 = _q.ToList().Join(_s, x => x, x => x, (x, y) => x + y); var y4 = _q.ToList().GroupBy(x => x); var y5 = _q.ToList().Take(1); var y6 = _q.ToList().SequenceEqual(_s); Console.WriteLine($"{y1}{y2}{y3}{y4}{y5}{y6}");
    }
    public void Rx(string a)
    {
        _ = new Regex("[a-a]"); _ = new Regex("a{3,1}"); _ = new Regex("(?<a>x)\\k<b>"); _ = new Regex("\\2(a)"); _ = new Regex("[aa]"); _ = new Regex("a**"); _ = new Regex("(?z)"); _ = new Regex("[]"); _ = new Regex("\\p{Foo}"); _ = new Regex("a{2}{3}"); _ = new Regex("(a|a)"); _ = new Regex("()"); //~ RegExpErrors RegExpInspections
        _ = new Regex("*a"); _ = new Regex("a)"); _ = new Regex("[a"); _ = new Regex("\\"); _ = new Regex("(?<"); _ = new Regex("(?<1a>x)"); _ = new Regex("\\u12"); _ = new Regex("\\x1"); _ = new Regex("\\c"); _ = new Regex("(?(a)b|c|d)"); _ = new Regex("[z-a]", RegexOptions.IgnoreCase); _ = new Regex("a+?+"); _ = new Regex("\\q"); _ = new Regex("[\\w-a]"); _ = new Regex("[a-\\w]"); _ = new Regex("\\k<a>"); _ = new Regex("\\kx"); _ = new Regex("(?#a"); _ = new Regex("[[:alpha:]]"); _ = new Regex("a{,3}"); _ = new Regex("x{99999999999}"); //~ RegExpErrors RegExpInspections
        _ = Regex.IsMatch(a, "[9-0]"); _ = Regex.Replace(a, "(a", "$2"); _ = Regex.Replace(a, "(a)", "$2"); _ = Regex.Split(a, "+"); _ = Regex.Replace(a, "(a)", "${x}"); const string c = "[z-a]"; _ = new Regex(c); _ = new Regex("a" + "[z-a]"); _ = new Regex(@"[z-a]"); _ = new Regex("""[z-a]"""); _ = new Regex($"[z-a]"); //~ RegExpErrors RegExpInspections
    }
    public void Ov(int n, long l)
    {
        Console.WriteLine(Math.Abs(int.MinValue)); Console.WriteLine(Math.Abs(long.MinValue)); Console.WriteLine(Math.Abs(short.MinValue)); var m = int.MinValue; Console.WriteLine(Math.Abs(m)); Console.WriteLine(-m); var x = int.MaxValue; Console.WriteLine(x + 1); Console.WriteLine(x * 2); x++; x += 5; Console.WriteLine(x); //~ IntVariableOverflow
        if (n == int.MinValue) { Console.WriteLine(-n); Console.WriteLine(Math.Abs(n)); Console.WriteLine(n - 1); } if (n > int.MaxValue - 1) Console.WriteLine(n + 1); var big = 2000000000; Console.WriteLine(big + big); Console.WriteLine(big * 2); long r = big * 2; Console.WriteLine(r); var lx = long.MaxValue; Console.WriteLine(lx + 1); uint ux = 0; Console.WriteLine(ux - 1); var sh = 1 << 31; Console.WriteLine(sh - 1); byte by = 255; by++; Console.WriteLine(by); Console.WriteLine(checked(big + big)); Console.WriteLine(unchecked(big + big)); int day = 86400000 * 1; Console.WriteLine(day * 365); Console.WriteLine(l);
        for (var i = 0; i < 10; i++) { big += 200000000; } Console.WriteLine(int.MinValue / n); var mm = int.MinValue; Console.WriteLine(mm / -1); Console.WriteLine(int.Abs(int.MinValue)); //~ IntVariableOverflow
    }
    public async Task<int> Aw(Task t, Task<int> u, ValueTask v, ValueTask<int> w, IAsyncEnumerable<int> e, Stream s, IAsyncDisposable ad)
    {
        await v; await w; await Task.Delay(1); await Task.Yield(); await Task.WhenAll(t, u); await new Aw1(); var a = await u + 1; Func<Task> f = async () => await t; f = async () => { await t; }; await f(); await t.ConfigureAwait(ConfigureAwaitOptions.ForceYielding); await e.GetAsyncEnumerator().MoveNextAsync(); //~ UseConfigureAwaitFalse
        await using (var q = s) { Console.WriteLine(q); } await using (s.ConfigureAwait(false)) { } await using var z = s; await using var z2 = ad; await using (var q1 = new MemoryStream()) { Console.WriteLine(q1); } await foreach (var x in e.ConfigureAwait(false)) { Console.WriteLine(x); } await foreach (var x in G()) { Console.WriteLine(x); } //~ UseConfigureAwaitFalse UseConfigureAwaitFalseForAsyncDisposable
        dynamic d = t; await d; await (t); await (a > 1 ? t : u); return await u; //~ UseConfigureAwaitFalse
    }
    private async IAsyncEnumerable<int> G() { await Task.Delay(1); yield return 1; } //~ UseConfigureAwaitFalse
    private (int A, int B) T1() => (1, 2); private (int, int) T2() => (1, 2); private (int A, int B) T3() => (1, 2); private (int A, int B, int C) T4() => (1, 2, 3); internal (int A, int B) T5() => (1, 2); private (int A, int B) T6() => (1, 2); private (int A, int B)? T7() => (1, 2); private Task<(int A, int B)> T8() => Task.FromResult((1, 2)); private (int A, int B) T9() => (1, 2); private (int A, int B) T10() => (1, 2); private (int A, int B) T11 => (1, 2); //~ UnusedTupleComponentInReturnValue
    public async Task Tu()
    {
        Console.WriteLine(T1().A); var (a, _) = T2(); Console.WriteLine(a); var x = T3(); Console.WriteLine(x.B); var (_, b, _) = T4(); Console.WriteLine(b); var (c, _) = T5(); Console.WriteLine(c); var y = T6(); Console.WriteLine(y); Console.WriteLine(T7()!.Value.A); var (d, _) = await T8(); Console.WriteLine(d); var (e, _) = T9(); var (_, f) = T9(); Console.WriteLine(e + f); T10(); Console.WriteLine(T11.A); //~ UseConfigureAwaitFalse
        (int Q, int W) L() => (1, 2); var (g, _) = L(); Console.WriteLine(g); (int, int) L2() { return (1, 2); } Console.WriteLine(L2().Item2); (var h, _) = L2(); Console.WriteLine(h);
    }
    public void Ce([ConstantExpected(Max = 1, Min = 2)] long a, [ConstantExpected(Max = 'a')] char b, [ConstantExpected(Max = 1.5)] int c, [ConstantExpected] object d, [ConstantExpected] DayOfWeek e, [ConstantExpected] int[] f, [ConstantExpected] bool g, [ConstantExpected(Min = true)] bool h, [ConstantExpected(Min = "x")] string i, [ConstantExpected(Min = null)] int j, [ConstantExpected(Min = -1)] uint k, [ConstantExpected(Min = 1, Max = 300)] byte l, [ConstantExpected(Min = 300, Max = 400)] byte m, [ConstantExpected] nint n, [ConstantExpected] decimal o, [ConstantExpected] int? p) { } //~ IncorrectConstantExpectedAnnotation
    public void Cg<TX>([ConstantExpected] TX a, [ConstantExpected(Min = 1)] TX b) { } //~ IncorrectConstantExpectedAnnotation
}
public class Aw1 { public System.Runtime.CompilerServices.TaskAwaiter GetAwaiter() => Task.CompletedTask.GetAwaiter(); }
