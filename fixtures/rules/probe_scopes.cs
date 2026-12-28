// rules: AsyncMethodWithoutAwait AsyncVoidMethodWithoutAwait ClassWithVirtualMembersNeverInherited.Global ConvertToUsingDeclaration HeuristicUnreachableCode LoopVariableIsNeverChangedInsideLoop SeparateLocalFunctionsWithJumpStatement TryCastAlwaysSucceeds UnusedMemberHierarchy.Global VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Collections;
namespace sus3;

public class Bs { public int Q; }
public class Dr : Bs { }

public class Cas
{
    public void C1(Bs p) { Dr? pt = null; if (p is Dr) { pt = p as Dr; } else { pt = new Dr(); } Console.WriteLine(pt); }
    public void C2(Bs p) { Dr? pt; if (p is Dr) pt = p as Dr; else pt = null; Console.WriteLine(pt); }
    public void C3(Bs p) { if (p is Dr) { var pt = p as Dr; Console.WriteLine(pt); } }
    public void C4(object p) { Dr? pt = null; if (p is Dr) { pt = p as Dr; } Console.WriteLine(pt); }
#nullable disable
    public void N1(Bs p) { Dr pt = null; if (p is Dr) { pt = p as Dr; } else { pt = new Dr(); } Console.WriteLine(pt); } //~ TryCastAlwaysSucceeds
    public void N2(Bs p) { Dr pt; if (p is Dr) pt = p as Dr; else pt = null; Console.WriteLine(pt); } //~ TryCastAlwaysSucceeds
    public void N3(Bs p) { if (p is Dr) { var pt = p as Dr; Console.WriteLine(pt); } } //~ TryCastAlwaysSucceeds
    public void N4(object p) { Dr pt = null; if (p is Dr) { pt = p as Dr; } Console.WriteLine(pt); } //~ TryCastAlwaysSucceeds
    public void N5(Bs p) { if (p is Dr) Console.WriteLine(p as Dr); } //~ TryCastAlwaysSucceeds
    public void N6(Bs p, bool b) { if (b && p is Dr) { var pt = p as Dr; Console.WriteLine(pt); } } //~ TryCastAlwaysSucceeds
    public void N8(Bs p) { if (p is Dr) { Console.WriteLine((p as Dr).Q); } } //~ TryCastAlwaysSucceeds
#nullable restore
}

public class L<T> : IList<T>
{
    protected readonly List<T> _l = [];
    public virtual bool IsReadOnly => false;
    public int Count => _l.Count;
    public T this[int i] { get => _l[i]; set => _l[i] = value; }
    public virtual void Add(T item) => _l.Add(item);
    public virtual void Clear() => _l.Clear();
    public bool Contains(T item) => _l.Contains(item);
    public void CopyTo(T[] a, int i) => _l.CopyTo(a, i);
    public virtual bool Remove(T item) => _l.Remove(item);
    public IEnumerator<T> GetEnumerator() => _l.GetEnumerator();
    IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    public int IndexOf(T item) => _l.IndexOf(item);
    public virtual void Insert(int i, T item) => _l.Insert(i, item);
    public virtual void RemoveAt(int i) => _l.RemoveAt(i);
    public virtual void RemoveRange(int i, int n) => _l.RemoveRange(i, n); //~ VirtualMemberNeverOverridden.Global
    public virtual void AddRange(L<T> o) => _l.AddRange(o); //~ VirtualMemberNeverOverridden.Global
    public virtual void AddRange(T[] o) => _l.AddRange(o); //~ UnusedMemberHierarchy.Global
}
public class LD : L<int> { public override void AddRange(int[] o) => base.AddRange(o); }

public interface II { void Im(); void ImOver(); }
public class Vb : II
{
    public virtual void Im() { }
    public virtual void ImOver() { }
    public virtual void Own() { } //~ VirtualMemberNeverOverridden.Global
    public virtual void OnlyThis() { } //~ VirtualMemberNeverOverridden.Global
    public void Go() { Im(); Own(); OnlyThis(); }
}
public class Vd : Vb { public override void ImOver() => Console.WriteLine(); }
public class Lone { public virtual void X() { } } //~ ClassWithVirtualMembersNeverInherited.Global
public class LoneAbs { protected virtual void Dispose(bool b) { } } //~ ClassWithVirtualMembersNeverInherited.Global
internal class LoneInt { internal virtual void X() { } } //~ ClassWithVirtualMembersNeverInherited.Global
public abstract class LoneAb { public virtual void X() { } public abstract void Y(); }
public class LoneTs { public override string ToString() => ""; }
public class LoneUnused { public virtual void X() { } } //~ ClassWithVirtualMembersNeverInherited.Global
public class H1
{
    public virtual void NoOneCalls() { }
    public virtual void OnlyBase() { } //~ UnusedMemberHierarchy.Global
    public virtual int P0 { get; set; }
    public virtual int P1 { get; set; } //~ UnusedMemberHierarchy.Global
    public virtual int P2 => 1; //~ UnusedMemberHierarchy.Global
}
public class H2 : H1
{
    public override void NoOneCalls() { }
    public override void OnlyBase() => base.OnlyBase();
    public override int P0 { get => 1; set { } }
    public override int P1 { get => base.P1; set => base.P1 = value; }
    public override int P2 => base.P2;
}

public class Hid(int prim)
{
    public int Value { get; set { Func<int, int> f = value => value; field = f(1); } }
    public void H(int a)
    {
        Func<int, int> f1 = static a => a; Console.WriteLine(f1(1));
        static int Loc(int a) { return a; } Console.WriteLine(Loc(1));
        Func<int, int> f3 = prim => prim; Console.WriteLine(f3(1));
        try { Console.WriteLine(); } catch (Exception ex) { Func<Exception, int> f4 = ex => 1; Console.WriteLine(f4(ex)); }
        for (var i = 0; i < 3; i++) { Func<int, int> f5 = i => i; Console.WriteLine(f5(i)); }
        if (int.TryParse("", out var o)) { Func<int, int> f6 = o => o; Console.WriteLine(f6(o)); }
        var (d1, d2) = (1, 2); Func<int, int> f7 = d1 => d1; Console.WriteLine(f7(d2 + d1));
        { var inner = 1; Console.WriteLine(inner); } Func<int, int> f8 = inner => inner; Console.WriteLine(f8(1));
        Func<int, int> f9 = x => { foreach (var a in new[] { 1 }) Console.WriteLine(a); return x; }; Console.WriteLine(f9(prim));
        var qs = from z in new[] { 1 } select new[] { 1 }.Select(z => z); Console.WriteLine(qs);
        var _ = 1; Func<int, int> f11 = _ => 1; Console.WriteLine(f11(_));
    }
}

public class Asy
{
    public void A() { Action a = async () => { }; a(); Func<int, Task> b = async delegate { }; b(1); EventHandler h = async (_, _) => { }; h(null, EventArgs.Empty); } //~ AsyncMethodWithoutAwait AsyncVoidMethodWithoutAwait
    public async void L() { async void I() { } I(); await Task.Yield(); } //~ AsyncVoidMethodWithoutAwait
}

public class Usi
{
    public void U1() { using (var s = new MemoryStream()) { } }
    public void U2() { using (var s = new MemoryStream()) { Console.WriteLine(); } void L() { } } //~ ConvertToUsingDeclaration SeparateLocalFunctionsWithJumpStatement
    public void U3() { using (var s = new MemoryStream()) { Console.WriteLine(); } return; } //~ ConvertToUsingDeclaration
    public void U4() { using (MemoryStream s = new(), t = new()) { Console.WriteLine(); } } //~ ConvertToUsingDeclaration
    public void U5(int i) { switch (i) { case 1: { using (var s = new MemoryStream()) { s.Flush(); } break; } } } //~ ConvertToUsingDeclaration
    public void U6() { var s = 1; { using (var t = new MemoryStream()) { t.Flush(); } } Console.WriteLine(s); } //~ ConvertToUsingDeclaration
    public Action U7() => () => { using (var t = new MemoryStream()) { t.Flush(); } }; //~ ConvertToUsingDeclaration
}

public class Unr
{
    public void U(string[] n)
    {
        var a = true; foreach (var x in n) { if (!a) { a = true; Console.WriteLine(1); } else Console.WriteLine(x); } //~ HeuristicUnreachableCode
        var b = false; if (b) { b = false; Console.WriteLine(1); } //~ HeuristicUnreachableCode
        var c = false; if (c) { Console.WriteLine(1); } c = false; Console.WriteLine(c); //~ HeuristicUnreachableCode
        var d = true; if (d) Console.WriteLine(1); else { Console.WriteLine(2); } d = true; Console.WriteLine(d); //~ HeuristicUnreachableCode
        var e = false; if (e) Console.WriteLine(1); e = true; Console.WriteLine(e); //~ HeuristicUnreachableCode
        var f = false; if (f && n.Length > 1) { Console.WriteLine(1); } f = false; Console.WriteLine(f); //~ HeuristicUnreachableCode
        const bool k = false; if (!k) Console.WriteLine(1); else Console.WriteLine(2); //~ HeuristicUnreachableCode
        if (k) Console.WriteLine(3); //~ HeuristicUnreachableCode
        if (false) { Console.WriteLine(4); Console.WriteLine(5); } //~ HeuristicUnreachableCode
        while (k) { Console.WriteLine(6); } //~ HeuristicUnreachableCode
    }
}

public class Loops
{
    public void L(int n, string s, List<int> l, int[] arr)
    {
        var a = n; while (a < s.Length) { Console.WriteLine(); }
        var b = n; while (b < l.Count) { l.Add(1); }
        var c = n; while (c < n || c == 3) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var d = n; while (d < n) { d++; }
        var e = n; while (e < n) { int.TryParse(s, out e); }
        var f = n; while (f < n) { Console.WriteLine(); return; }
        for (var i = 0; i < n; i++) { Console.WriteLine(); }
        for (var i = 0; n < 3; i++) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var g = n; Action act = () => g = 1; while (g < n) { act(); }
        var h = s; while (h != null) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
        var j = n; while (j < 3) { throw new Exception(); }
        for (var i = 0; arr[i] < n;) { Console.WriteLine(); }
        const int kk = 1; while (n < kk) { Console.WriteLine(); }
        var m = n; while (m is 3) { Console.WriteLine(); } //~ LoopVariableIsNeverChangedInsideLoop
    }
}

public static class Program
{
    public static void Main()
    {
        new Vd().Go(); II i = new Vd(); i.Im(); i.ImOver(); new Lone().X(); new LoneInt().X(); new LoneTs().ToString(); new LoneAbs().ToString(); new H2().ToString(); new LoneUnused().ToString();
    }
}
