// rules: AsyncVoidEventHandlerMethod AsyncVoidLambda AsyncVoidMethod AsyncVoidMethodWithoutAwait EventNeverSubscribedTo.Global EventNeverSubscribedTo.Local ExtractCommonBranchingCode LocalVariableHidesPrimaryConstructorParameter ParameterHidesPrimaryConstructorParameter RedundantOverriddenMember SuggestVarOrType_BuiltInTypes SuggestVarOrType_Elsewhere UseNullableAnnotationInsteadOfAttribute
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Diagnostics.CodeAnalysis;

namespace sus5;

public class Arr
{
    private int[] _f = { 1 };
    public int A1() { int[] q = { 1 }; return q[0]; }
    public int A2() { var q = new int[] { 1 }; return q[0]; }
    public int A3() { var q = new[] { 1 }; return q[0]; }
    public int A4() { string[] q = { "a" }; return q[0].Length; }
    public int A5() { object[] q = { "a" }; return q.Length; }
    public int A6() { int[] q = { }; return q.Length; }
    public int A7() { int[,] q = { { 1 } }; return q[0, 0]; }
}

public class Av
{
    public event Action? E1;
    public async Task V1() { await Task.Delay(1); }
    private async Task V2() { await Task.Delay(1); }
    private async Task V3(object? s, EventArgs e) { await Task.Delay(1); }
    public async Task V4(int i) { await Task.Delay(i); }
    public virtual async void V5() { await Task.Delay(1); }
    public async void V6() { try { await Task.Delay(1); } catch (Exception) { } }
    private async void V7() { await Task.Delay(1); }
    private void V8() { Console.WriteLine(); }
    public void U()
    {
        V2(); V3(null, EventArgs.Empty); E1 += V7; E1?.Invoke(); V8();
        async void L() { await Task.Delay(1); }
        L();
        var a = async () => await Task.Delay(1);
        System.Func<System.Threading.Tasks.Task> b = async delegate { await Task.Delay(1); };
        var c = async () => await Task.Delay(1);
        Take(async () => await Task.Delay(1)); TakeT(async () => await Task.Delay(1));
        a(); b(); c();
        Task.Run(async () => await Task.Delay(1));
        new List<int>().ForEach(async x => await Task.Delay(x));
        E1 += async () => await Task.Delay(1);
    }
    private static void Take(Action a) => a();
    private static void TakeT(Func<Task> a) => a();
}
public class Av2 : Av { public override async void V5() { await Task.Delay(2); } }
public interface IAv { void Go(); } public class Av3 : IAv { public async void Go() { await Task.Delay(1); } }

public class Ph(int alpha, string beta)
{
    public int Q => alpha + beta.Length;
    public int H1(int alpha) => alpha;
    public int H2() { var alpha2 = 1; return alpha2; }
    public int H3() { Func<int, int> f = alpha2 => alpha2; return f(1); }
    public int H4() { int L(int alpha2) => alpha2; return L(1); }
    public static int H5(int alpha) => alpha;
    public Ph(int alpha) : this(alpha, "") { }
    public int H6(string Beta) => Beta.Length;
    public class In { public int M(int alpha) => alpha; }
    public int this[string beta] => beta.Length;
    public void H7() { foreach (var beta2 in "a") { Console.WriteLine(beta2); } }
    public static Ph operator +(Ph alpha, int b) => alpha;
}
public class Ph2(int unused) { public int M(int unused) => unused; }
public class Ph3(int al) { private readonly int _al = al; public int M(int al) => al + _al; }
public record Ph4(int Al) { public int M(int Al) => Al; }

public class Ev
{
    public event Action? P1; public event Action? P2; private event Action? P3; internal event Action? P4; public static event Action? P5; protected event Action? P6;
    public event Action? P7 { add { } remove { } }
    public event Action? P8;
    public void R() { P1?.Invoke(); P2?.Invoke(); P3?.Invoke(); P4?.Invoke(); P5?.Invoke(); P6?.Invoke(); }
    public virtual event Action? P9; public void R9() => P9?.Invoke();
}
public class Ev2 { public Ev2(Ev e) { e.P2 += () => { }; } }
public interface IEv { event Action X; } public class Ev3 : IEv { public event Action? X; public void R() => X?.Invoke(); }

public class Ex
{
    public int C1(bool b) { int r; if (b) { r = 1; Console.WriteLine("x"); } else { r = 2; Console.WriteLine("x"); } return r; }
    public void C2(bool b) { if (b) { Console.WriteLine("x"); Console.WriteLine(1); } else { Console.WriteLine("x"); Console.WriteLine(2); } }
    public void C3(bool b) { if (b) { Console.WriteLine("x"); } else { Console.WriteLine("x"); } }
    public int C4(bool b) { if (b) { Console.WriteLine(1); return 1; } else { Console.WriteLine(2); return 1; } }
    public int C5(bool b) { if (b) { Console.WriteLine(1); return 1; } Console.WriteLine(2); return 1; }
    public void C6(int b) { if (b > 1) { Console.WriteLine(1); Console.Write(""); } else if (b > 2) { Console.WriteLine(2); Console.Write(""); } else { Console.WriteLine(3); Console.Write(""); } }
    public void C7(int b) { if (b > 1) { Console.WriteLine(1); Console.Write(""); } else if (b > 2) { Console.WriteLine(2); Console.Write(""); } }
    public void C8(int b) { switch (b) { case 1: Console.WriteLine(1); Console.Write(""); break; default: Console.WriteLine(2); Console.Write(""); break; } }
    public void C9(bool b) { if (b) { var x = 1; Console.WriteLine(x); } else { var x = 2; Console.WriteLine(x); } }
    public void C10(bool b) { if (b) { var x = 1; Console.WriteLine(x); } else { var x = 1; Console.Write(x); } }
    public void C11(bool b) { if (b) Console.WriteLine("x"); else { Console.WriteLine(1); Console.WriteLine("x"); } }
    public void C12(bool b) { if (b) { Console.WriteLine(1); /* a */ Console.WriteLine("x"); } else { Console.WriteLine(2); Console.WriteLine("x"); } }
    public void C13(bool b) { while (true) { if (b) { Console.WriteLine(1); break; } else { Console.WriteLine(2); break; } } }
    public void C14(bool b) { if (b) { Console.WriteLine("x"); Console.WriteLine(1); Console.WriteLine("y"); } else { Console.WriteLine("x"); Console.WriteLine(2); Console.WriteLine("y"); } }
    public void C15(ref bool b) { if (b) { b = false; Console.WriteLine(1); } else { b = false; Console.WriteLine(2); } }
    public void C16(bool b) { if (b) { throw new Exception("a"); } else { Console.WriteLine(1); throw new Exception("a"); } }
    public void C17(bool b) { if (b) { Console.WriteLine(1); return; } else { Console.WriteLine(2); return; } }
}

public class Ob { public virtual int M(int a) => a; public virtual int P { get; set; } public virtual void V(int a = 1) { } protected virtual void Q() { } public virtual int N(int a, int b) => a; public virtual async Task T() => await Task.Delay(1); public virtual int G<T>(T a) => 1; public virtual int I { get => 1; } }
public class Oc : Ob
{
    public override int N(int a, int b) => base.N(b, a);
    }
public class Od : Ob
{
    public sealed override int M(int a) => base.M(a);
    public override void V(int a = 2) { base.V(a); }
    [Obsolete] protected override void Q() { base.Q(); }
    /// <summary>x</summary>
    public override int N(int a, int b) => base.N(a, b);
    public override int I { get { /* c */ return base.I; } }
}
public class Oe : Ob { public override void V(int a = 1) { base.V(); } protected override void Q() { base.Q(); return; } public override int M(int a) { var r = base.M(a); return r; } public override int N(int x, int y) => base.N(x, y); }
public class Of : Ob { protected override void Q() { this.Hashy(); base.Q(); } private void Hashy() { } public override int M(int a) { return (base.M(a)); } }
public abstract class Og : Ob { public abstract override int M(int a); }

public class Na
{
    [AllowNull] public string A1 { get; set; } = "";
    [MaybeNull] public string A2 { get; set; } = "";
    [CanBeNullX] public string A3 { get; set; } = "";
    public string? M1() => null;
    public T? M2<T>() => default;
    public void M3(string? s, out string? t, [AllowNull] ref string u, [MaybeNull] ref string v) { t = null; Console.WriteLine(s); }
    [AllowNull, MaybeNull] public string A4 { get; set; }
    [MaybeNull] private string _f; [AllowNull] private string _g = "";
    [MaybeNull, AllowNull] private string _h;
    public string U() => _f + _g + _h;
    [DisallowNull] public string? A5 { get; set; }
    [NotNull] public string? A6 { get; set; } = "";
    public string? A7 => null;
    public string? A8 { set { } }
    public bool M4([MaybeNullWhen(false)] out string s) { s = null; return false; }
}
public class CanBeNullXAttribute : Attribute;
public static class Prog { public static void Main() { new Av().U(); new Ev().R(); _ = new Ev2(new Ev()); new Ev().R9(); } }
