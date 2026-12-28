// rules: AutoPropertyCanBeMadeGetOnly.Global AutoPropertyCanBeMadeGetOnly.Local EventNeverSubscribedTo.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global NotAccessedPositionalProperty.Global PropertyCanBeMadeInitOnly.Global UnusedAutoPropertyAccessor.Global UnusedMember.Global UnusedMember.Local UnusedMemberInSuper.Global UnusedType.Global VirtualMemberCallInConstructor VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus7;

// setters only written in constructors / initializers / own type / elsewhere
public class Cc
{
    public Cc() { P1 = 1; P3 = 1; P5 = 1; P8 = 1; }
    public Cc(int i) { P1 = i; }
    public int P1 { get; set; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P2 { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public int P3 { get; set; } //~ MemberCanBePrivate.Global
    public int P4 { get; set; } //~ MemberCanBePrivate.Global
    public int P5 { get; private set; } //~ AutoPropertyCanBeMadeGetOnly.Local MemberCanBePrivate.Global
    public int P6 { get; set; } = 1; //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P7 { get; set; } = 1; //~ MemberCanBePrivate.Global
    public int P8 { get; internal set; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P9 { get; init; } = 1; //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int R() => P1 + P3 + P4 + P5 + P6 + P7 + P8 + P9;
    public void W() { P3 = 2; P7 = 2; P4 = 2; }
}
public struct Cs
{
    public Cs() { P1 = 1; P3 = 1; P5 = 1; P8 = 1; }
    public Cs(int i) { P1 = i; }
    public int P1 { get; set; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P2 { get; set; } //~ UnusedMember.Global
    public int P3 { get; set; } //~ MemberCanBePrivate.Global
    public int P4 { get; set; } //~ MemberCanBePrivate.Global
    public int P5 { get; private set; } //~ AutoPropertyCanBeMadeGetOnly.Local MemberCanBePrivate.Global
    public int P6 { get; set; } = 1; //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P7 { get; set; } = 1; //~ MemberCanBePrivate.Global
    public int P8 { get; internal set; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int P9 { get; init; } = 1; //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
    public int R() => P1 + P3 + P4 + P5 + P6 + P7 + P8 + P9;
    public void W() { P3 = 2; P7 = 2; P4 = 2; }
}
// read from outside
public class Oc { public Oc() { P1 = 1; } public int P1 { get; set; } public int P2 { get; set; } = 1; public int P3 { get; set; } public int P4 { get; set; } public int P5 { get; set; } public void W() { P3 = 1; P5 = 1; } } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global PropertyCanBeMadeInitOnly.Global
public struct Os { public Os() { P1 = 1; } public int P1 { get; set; } public int P2 { get; set; } = 1; public int P3 { get; set; } public int P4 { get; set; } public int P5 { get; set; } public void W() { P3 = 1; P5 = 1; } } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global PropertyCanBeMadeInitOnly.Global
public struct Pc(int a, int b) { public int A { get; set; } = a; public int B { get; set; } = b; public override string ToString() => A.ToString(); public static bool operator ==(Pc l, Pc r) => l.B == r.B; public static bool operator !=(Pc l, Pc r) => l.B != r.B; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
public class Pd(int a, int b) { public int A { get; set; } = a; public int B { get; set; } = b; public override string ToString() => A.ToString() + B; } //~ AutoPropertyCanBeMadeGetOnly.Global MemberCanBePrivate.Global
// constructors
public class K1 { public K1(int a) { } public K1(string s) { } } //~ MemberCanBeProtected.Global
public class K2 : K1 { public K2(int a) : base(a) { } }
public class K3 { public K3() { } public K3(int a) { } } //~ UnusedMember.Global
public struct K4 { public int W; public int H; public K4(int w, int h) { W = w; H = h; } } //~ FieldCanBeMadeReadOnly.Global UnusedMember.Global
public class K5 { public K5(int a) : this(a, 1) { } public K5(int a, int b) { } } //~ MemberCanBePrivate.Global
public class K6 { public K6() { } }
public class K7 { protected K7(int a) { } public K7(string b) { } } //~ UnusedMember.Global
public abstract class K8 { public K8(int a) { } protected int Pf = 1; public int Pp { get; protected set; } public int Pq { get; protected set; } public void M() { Pp = 1; Console.WriteLine(Pp + Pf); } } //~ FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global UnusedAutoPropertyAccessor.Global
public class K9 : K8 { public K9() : base(1) { Console.WriteLine(Pq + Pf); } }
public class K10 : K1 { public K10(int a) : base(a) { } public K10(string a) : base(a) { } } //~ UnusedMember.Global
// interfaces: implementations used directly, or not at all
public interface I1 { int A { get; } int B { get; set; } int C { get; set; } void D(); void E(); int F { get; } int G { get; set; } event Action H; } //~ EventNeverSubscribedTo.Global UnusedMember.Global UnusedMemberInSuper.Global
public class M1 : I1 { public int A => 1; public int B { get; set; } public int C { get; set; } public void D() { } public void E() { } public int F => 1; public int G { get; set; } public event Action? H; public void Raise() => H?.Invoke(); }
public class M2 : I1 { public int A => 2; public int B { get; set; } public int C { get; set; } public void D() { } public void E() { } public int F => 1; public int G { get; set; } public event Action? H; }
// abstract class
public abstract class Ab { public int Pa { get; protected set; } public int Pb { get; set; } public int Pc { get; protected set; } protected int Pd { get; set; } public abstract int Pe { get; } public virtual int Pf { get; protected set; } public void S() { Pa = 1; Pb = 2; } public Ab() { } internal Ab(int a) { } } //~ MemberCanBePrivate.Global PropertyCanBeMadeInitOnly.Global UnusedAutoPropertyAccessor.Global UnusedMemberInSuper.Global VirtualMemberNeverOverridden.Global
public class Ac : Ab { public override int Pe => Pa; public Ac() { Pc = 1; Pd = 1; Pf = 1; } public Ac(int a) : base(a) { } } //~ VirtualMemberCallInConstructor
// property with bodies
public class Bd { private int _f; private string _n = ""; public string N { get { return _n; } set { _n = value; } } public int X { get => _f; set => _f = value; } public int Y { get => _f; private set { } } public int Z { get => _f; private set => _f = value; } public int Q() { X = 1; return Y + Z + N.Length; } } //~ UnusedMember.Global UnusedMember.Local
public enum En { A = 1, B = 2, C, D } public enum Eo { A = 1, B } [Flags] public enum Ep { A = 1, B = 2 } public enum Eq { A, B } //~ UnusedMember.Global
public static class Consts { public const int A = 1; public const int B = 2; internal const int C = 3; public static readonly int D = 1; } //~ UnusedMember.Global
public record Pr(int A, int B, int C, int D); public record struct Ps(int A, int B); internal record Pt(int A, int B); public sealed record Pu(int A, int B) { public int S => A; } //~ NotAccessedPositionalProperty.Global

public static class Prog //~ UnusedType.Global
{
    public static void Main() //~ UnusedMember.Global
    {
        new Cc().R(); new Cc(1).W(); new Cs().R(); new Cs(1).W(); new Cc { P2 = 1 }.R();
        var a = new Oc { P4 = 1 }; var b = new Os { P4 = 1 }; Console.WriteLine(a.P1 + a.P2 + a.P3 + a.P4 + a.P5 + b.P1 + b.P2 + b.P3 + b.P4 + b.P5); a.P5 = 1; b.P5 = 1; a.W(); b.W();
        Console.WriteLine(new Pc(1, 2) == new Pc(1, 2)); Console.WriteLine(new Pd(1, 2));
        _ = new K2(1); _ = new K3(); Console.WriteLine(default(K4).W + default(K4).H); _ = new K5(1); _ = new K6(); _ = new K7("a"); new K9().M(); _ = new K10(1);
        I1 i = new M1(); i.D(); Console.WriteLine(i.A + i.B); var m = new M1(); m.E(); m.C = 1; Console.WriteLine(m.C + m.F); m.Raise(); i = new M2(); Console.WriteLine(i);
        var c = new Ac(); c.S(); Console.WriteLine(c.Pa + c.Pb + c.Pc + c.Pe + c.Pf); _ = new Ac(1);
        new Bd().Q(); Console.WriteLine(En.A); Console.WriteLine(Eo.A); Console.WriteLine(Ep.A); Console.WriteLine((int)Eq.A);
        Console.WriteLine(Consts.A); var p = new Pr(1, 2, 3, 4); Console.WriteLine(p.A); var q = p with { B = 2 }; Console.WriteLine(q); var r = new Ps(1, 2); Console.WriteLine(r.A); var (x, y) = r; Console.WriteLine(x + y);
        Console.WriteLine(new Pt(1, 2) == new Pt(1, 2)); Console.WriteLine(new Pu(1, 2).S);
    }
}
