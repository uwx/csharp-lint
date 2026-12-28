// rules: EventNeverInvoked.Global IntVariableOverflow MemberHidesInterfaceMemberWithDefaultImplementation PolymorphicFieldLikeEventInvocation RegExpErrors RegExpInspections RemoveToList.1 RemoveToList.2 UnusedTupleComponentInReturnValue
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;

namespace J4;

public abstract class V1 { public abstract event Action? A; public abstract event Action? B; public virtual event Action? C; public virtual event Action? D; internal abstract event Action? E; } //~ EventNeverInvoked.Global
public class V2 : V1 { public override event Action? A; public override event Action? B; public override event Action? C; public override event Action? D; internal override event Action? E; public void X() { A?.Invoke(); C?.Invoke(); if (E != null) E(); } } //~ PolymorphicFieldLikeEventInvocation
public interface IV { event Action? P; event Action? Q; } public class V3 : IV { public event Action? P; public event Action? Q; public void X() { P?.Invoke(); } } //~ EventNeverInvoked.Global
public class V4 { public virtual event Action? A; private protected virtual event Action? B; public event Action? C; public virtual event Action? D = delegate { }; public void S() { var x = A; x?.Invoke(); } } //~ EventNeverInvoked.Global
internal class V5 { public virtual event Action? A; } public abstract class V6 { protected abstract event Action? A; } //~ EventNeverInvoked.Global
public interface IG<T> { void M(T a) { } T K() => default!; int Z { get => 1; } } public class G1 : IG<int> { private void M(int a) { } private int K() => 1; private int Z { get; set; } public void U() { M(K()); Z = Z + 1; } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public class G2 : IG<string> { private void M(int a) { } private int K() => 1; private static int Z => 1; public void U() { M(K()); Console.WriteLine(Z); } } public class G3 : List<int>, IDisposable { private int Count1; void IDisposable.Dispose() { Count1++; Console.WriteLine(Count1); } }
public interface IG2 : IG<int> { } public class G4 : IG2 { private void M(int a) { } public void U() { M(1); } } public class G5 : G4 { private void M(int a) { } public void U2() { M(1); } } public class G6 : G4, IG2 { private void M(int a) { } public void U3() { M(1); } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public record G7 : IG<int> { private void M(int a) { } public void U() { M(1); } } //~ MemberHidesInterfaceMemberWithDefaultImplementation
public class L
{
    private readonly IEnumerable<string> _q = ["a"]; private readonly IQueryable<string> _iq = new[] { "" }.AsQueryable();
    public void A(string[] arr, List<string> ls)
    {
        var a = _q.ToArray().ToList(); var b = _q.ToArray().ToArray(); var c = _q.ToList().ToList(); var d = _iq.ToList().Count(x => x == ""); var e = _iq.ToList().ToArray(); var f = _q.ToArray().Count(x => x == ""); var g = arr.ToList().Count(x => x == ""); var h = ls.ToList().Count(x => x == ""); var i = _q.ToList().Count(string.IsNullOrEmpty); var j = Enumerable.ToList(_q).Count(x => x == ""); var k = _q.ToList().LongCount(x => x == ""); var l = _q.Where(x => x != "").ToList().ToArray(); var m = _q?.ToList().Count(x => x == ""); var n = _q!.ToList().ToHashSet(); var o = ls.ToList().ToArray(); //~ RemoveToList.1 RemoveToList.2
        Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k}{l}{m}{n}{o}");
    }
    private (int A, int B) T1() => (1, 2); private (int A, int B) T2() => (1, 2); private (int A, int B) T3() => (1, 2); private static (int A, (int X, int Y) B) T4() => (1, (2, 3)); protected (int A, int B) T5() => (1, 2); public (int A, int B) T6() => (1, 2); private (int A, int B) T7() => (1, 2); private protected (int A, int B) T8() => (1, 2); private (int A, int B) T9() => (1, 2); private ValueTuple<int, int> T10() => (1, 2); private (int A, int B) T11(int n) => n > 1 ? T11(n - 1) : (1, 2); private (int A, int B) T12() => (1, 2); //~ UnusedTupleComponentInReturnValue
    public void Tu()
    {
        var (a, _) = T1(); T1(); (int b, _) = T2(); int c; (c, _) = T3(); var (d, (e, _)) = T4(); var (f, _) = T5(); var (g, _) = T6(); var (h, i) = T7(); Console.WriteLine(h); var (j, _) = T8(); var (k, _) = T9(); Func<(int, int)> q = T9; var (l, _) = T10(); var (m, _) = T11(1); var (_, _) = T12(); foreach (var (n, _) in new[] { T1() }) Console.WriteLine(n); Console.WriteLine($"{a}{b}{c}{d}{e}{f}{g}{j}{k}{q}{l}{m}");
    }
    public void Ab(int n, sbyte s) { var a = int.MinValue; a = n; Console.WriteLine(Math.Abs(a)); const int b = int.MinValue; Console.WriteLine(Math.Abs(b)); Console.WriteLine(Math.Abs(-2147483648)); Console.WriteLine(Math.Abs(sbyte.MinValue)); long c = long.MinValue; Console.WriteLine(c / -1); Console.WriteLine(c % -1); Console.WriteLine(Math.Abs(double.MinValue)); Console.WriteLine(Math.Abs(decimal.MinValue)); Console.WriteLine(Math.Abs(s)); int d = -1; int e = int.MinValue; Console.WriteLine(e / d); e /= -1; Console.WriteLine(e); Console.WriteLine(Math.Abs(-5)); Console.WriteLine(-int.MaxValue); } //~ IntVariableOverflow
    public void Rx(string a)
    {
        _ = new Regex("(?i)+"); _ = new Regex("|*"); _ = new Regex("(*a)"); _ = new Regex("^*"); _ = new Regex("a|+b"); _ = new Regex("(?:+a)"); _ = new Regex("[^b-a]"); _ = new Regex("[]a-Z]"); _ = new Regex("[a-z-[z-a]]"); _ = new Regex("\\*+"); _ = new Regex("\\d{5,2}?"); _ = new Regex("[\\x41-\\x40]"); _ = new Regex("[\\]-\\[]"); _ = new Regex("{1}"); _ = new Regex("{a}"); _ = new Regex("a{1}+"); _ = new Regex("a {1,2}* b # [z-a]", RegexOptions.IgnorePatternWhitespace); _ = new Regex("(?x) # (\n a"); _ = new Regex("(?<n>+)"); _ = new Regex("(?=*)"); _ = new Regex("a\t[\tb-\ta]"); _ = new Regex("\\b+"); _ = new Regex("(a)(b"); _ = new Regex("((a)"); _ = new Regex("a(b(c"); _ = new Regex("(a))"); _ = new Regex("a))"); _ = new Regex("[a-"); _ = new Regex("x[a"); _ = new Regex("a\\"); _ = new Regex("\\y\\i"); _ = new Regex("[\\q]"); _ = new Regex("\\_"); _ = new Regex("\\é"); _ = new Regex("é[z-a]"); _ = new Regex(@"\q"); _ = new Regex("(?<n"); _ = new Regex("(?<n>"); _ = new Regex("(?'n'a"); _ = new Regex("\\xZZ"); _ = new Regex("[\\x4-a]"); _ = new Regex("\\g\\j\\l\\m\\o\\u\\y\\C\\E\\F\\H\\I\\J\\K\\L\\M\\N\\O\\Q\\R\\T\\U\\V\\X\\Y\\a\\e"); //~ RegExpErrors RegExpInspections
        F1("[z-a]"); _ = Regex.Replace("(a", "a", "(b"); _ = Regex.IsMatch(input: "(a", pattern: "[z-a]"); _ = Regex.Escape("(a"); _ = Regex.Count(a, "(a"); _ = Regex.EnumerateMatches(a, "(a"); Regex z = new("(a"); Console.WriteLine(z); //~ RegExpErrors RegExpInspections
    }
    private static void F1([System.Diagnostics.CodeAnalysis.StringSyntax("Regex")] string p) { Console.WriteLine(p); }
}
