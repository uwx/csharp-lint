// rules: CS8609 CS8610 CS8613 CS8614 CS8616 CS8617 CS8619 CS8620 CS8621 CS8622 CS8631 CS8634 CS8645 CS8667 CS8714 CS8762 CS8763 CS8764 CS8765 CS8766 CS8767 CS8768 CS8769 CS8774 CS8775 CS8776 CS8777 CS8826 CS9264
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;
using System.Threading.Tasks;
namespace c3;
public static class Prog { public static void Main() { } }
public class Box<T> { public T V = default!; } public interface IIn<in T> { } public interface IOut<out T> { }
public class Nn<T> where T : notnull { } public class Cl<T> where T : class { } public class Bs<T> where T : Prog2 { } public class Prog2 { } public interface IFoo { } public class If<T> where T : IFoo { }
public class N1
{
    public void Conv(List<string> a, List<string?> b, Box<string?> c, string?[] d, IIn<string> i, IOut<string?> o, Task<string?> t, Dictionary<string, string?> e, (string, string?) tu, IEnumerable<string?> en)
    {
        List<string?> x = a; List<string> y = b; Box<string> z = c; string[] w = d; IIn<string?> j = i; IOut<string> p = o; Task<string> u = t; Dictionary<string, string> f = e; (string, string) tv = tu; IEnumerable<string> q = en; string?[] ww = new string[1]; //~ CS8619
        y = b; Take(b); Take(new List<string?>()); TakeA(d); var l = (List<string>)b; Console.WriteLine($"{x}{y}{z}{w}{j}{p}{u}{f}{tv}{q}{ww}{l}"); //~ CS8619 CS8620
    }
    public void Take(List<string> a) { } public void TakeA(string[] a) { }
    public List<string> Ret(List<string?> a) => a; public Task<string> RetT(Task<string?> t) { return t; } public async Task<List<string>> RetA(List<string?> a) { await Task.Yield(); return a; } //~ CS8619
    public void Del() { Func<string, string> f = Mn; Func<string?, string> g = Ms; Func<string> h = () => null; Func<string?, int> k = (string s) => 1; Action<string> m = (string? s) => { }; f = Mn; Action<string?> n = Ms2; Take2(Mn); Func<string?> r = Mr; Console.WriteLine($"{f}{g}{h}{k}{m}{n}{r}"); } //~ CS8621 CS8622
    static string? Mn(string s) => s; static string Ms(string s) => s; static void Ms2(string s) { } static string Mr() => ""; void Take2(Func<string, string> f) { }
    public void Gen() { var a = new Nn<string?>(); var b = new Cl<string?>(); Mnn<string?>(null); Mcl<string?>(); var c = new Bs<Prog2?>(); var d = new Nn<int?>(); Mnn((string?)null); var e = new Dictionary<string?, int>(); Mi<Fi?>(); Console.WriteLine($"{a}{b}{c}{d}{e}"); Nn<string?>? z = null; Console.WriteLine(z); } //~ CS8631 CS8634 CS8714
    static void Mnn<T>(T t) where T : notnull { } static void Mcl<T>() where T : class { } static void Mi<T>() where T : IFoo { } public class Fi : IFoo { }
    [return: NotNull] public string? Rn(string? a) => a; public void Np([NotNull] string? a) { } public void Np2([NotNull] string? a) { a = ""; } public bool Nw([NotNullWhen(true)] string? a) { return true; } public bool Nw2([NotNullWhen(true)] out string? a) { a = null; return true; } public bool Nw3([NotNullWhen(true)] out string? a) { a = null; return false; } public bool Nw4([NotNullWhen(false)] string? a) { return a == null; } public bool Nw5([MaybeNullWhen(false)] out string a) { a = null; return true; } //~ CS8762 CS8777
    [return: NotNullIfNotNull("a")] public string? Ni(string? a) { return null; } [return: NotNullIfNotNull(nameof(a))] public string? Ni2(string? a) => null;
    [DoesNotReturn] public void Dr() { } [DoesNotReturn] public void Dr2() { throw new Exception(); } [DoesNotReturn] public void Dr3(bool b) { if (b) throw new Exception(); return; } [DoesNotReturn] public void Dr4() => Console.WriteLine(); //~ CS8763
    string? _m; [MemberNotNull(nameof(_m))] public void Mm() { } [MemberNotNullWhen(true, nameof(_m))] public bool Mw() { return true; } [MemberNotNull("nope")] public void Mz() { } [MemberNotNull(nameof(_m))] public void Mok() { _m = ""; } [MemberNotNullWhen(true, nameof(_m))] public bool Mp => _m != null; [MemberNotNullWhen(true, nameof(_m))] public bool Mq => true; //~ CS8774 CS8775 CS8776
    public void Thr(Exception? e) { if (e == null) throw e; throw null; } public void Lk(object? o) { lock (o) { } } public void Sw(string? s) { switch (s) { case null: break; } } public void Fe(List<string?>? l) { foreach (string s in l) { } } public void Sup() { string s = null!; s!.ToString(); }
    public void Arr() { var a = new[] { "a", null }; var b = a; var c = new List<string> { null }; string?[] d = ["x", null]; Console.WriteLine($"{b}{c}{d}"); } public void Cmp(string? s) { if (s is null) s.ToString(); }
}
public abstract class Ba { public abstract string? A(string? a); public abstract List<string?> B(List<string?> b); public abstract string? P { get; set; } public abstract string this[string? i] { get; } public virtual event Action<string?>? E { add { } remove { } } public abstract void G<T>(T t) where T : class; public abstract void O(out string o); public abstract void Q(ref string? r); public abstract List<string?> Pl { get; } }
public class De : Ba { public override string A(string a) => ""; public override List<string> B(List<string> b) => b; public override string P { get; set; } = ""; public override string? this[string i] => null; public override event Action<string>? E { add { } remove { } } public override void G<T>(T t) where T : class { } public override void O(out string? o) => o = null; public override void Q(ref string r) { } public override List<string> Pl => []; } //~ CS8609 CS8764 CS8765
public interface II { string A(string? a); List<string?> B(List<string?> b); string? P { get; set; } event Action<string?>? E; List<string?> Pl { get; } }
public class Im : II { public string? A(string a) => null; public List<string> B(List<string> b) => b; public string P { get; set; } = ""; public event Action<string>? E { add { } remove { } } public List<string> Pl => []; } //~ CS8613 CS8766 CS8767
public class Ie : II { string? II.A(string a) => null; List<string> II.B(List<string> b) => b; string II.P { get; set; } = ""; event Action<string>? II.E { add { } remove { } } List<string> II.Pl => []; } //~ CS8616 CS8768 CS8769
public class B0<T> where T : class? { public virtual void M<U>() where U : class { } } public class D0 : B0<string?>, IEnumerable<string?> { public IEnumerator<string?> GetEnumerator() => null!; System.Collections.IEnumerator System.Collections.IEnumerable.GetEnumerator() => null!; }
public class Dup : IOut<string>, IOut<string?> { } public class Dup2 : Dup0, IOut<string?> { } public class Dup0 : IOut<string> { } public class Bc : Cl2<string?> { } public class Cl2<T> where T : class { } public class Bi : Cl2<string>, IEq<string?> { } public interface IEq<T> where T : notnull { } //~ CS8634 CS8645 CS8714
public partial class Pa { public partial string? A(string a); public partial string? A(string? a) => ""; partial void B<T>() where T : class; partial void B<T>() where T : class? { } } public partial class Pc<T> where T : class { } public partial class Pc<T> where T : class { } //~ CS8667 CS8826
public class Ct { public string A; public string B { get; set; } public static string C; public event Action D; public Ct() { } public Ct(int a) { A = ""; B = ""; D = () => { }; } } public struct Cs { public string A; public Cs() { } }
public class Kw { public string P { get => field; set; } public string? Q { get => field ??= ""; set; } public string R { get => field ?? ""; } public string S { get { return field; } } } //~ CS9264
