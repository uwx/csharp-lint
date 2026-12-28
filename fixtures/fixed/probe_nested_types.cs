// rules: CollectionNeverUpdated.Global EventNeverSubscribedTo.Global FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBeMadeStatic.Global MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MemberCanBeProtected.Global NotAccessedField.Global NotAccessedPositionalProperty.Global UnusedAutoPropertyAccessor.Global UnusedMember.Global UnusedMember.Local UnusedType.Global UnusedType.Local VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus6;
public class CCls
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public class N { public int Q1; }

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DCls : CCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CEnm
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public enum N { A, B }

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DEnm : CEnm { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CDlg
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public delegate void N();

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DDlg : CDlg { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CStr
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public struct N { public int Q1; }

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DStr : CStr { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CIfc
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public interface N { void Q(); }

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DIfc : CIfc { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CRec
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public record N(int Q1);

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DRec : CRec { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CPrvCls
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    private class N { public int Q1; }

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DPrvCls : CPrvCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CEmptyCls
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;
    public class N;

    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DEmptyCls : CEmptyCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public class CNone
{
    public int FA = 1; private readonly int _gA = 2; private int _uA;
    public int PA { get; set; }
    public void UnusedA() { }
    public void InnerA() { Console.WriteLine(FA + _gA + PA); }
    private static int PrivA(int unusedP) => 1;
    public virtual void VirtA() { }
    public event Action? EvA;
    public int RetA() => PrivA(1);
    public List<int> ColA = new(); public int ColUseA() => ColA.Count;
    public void ParamA(int always) { Console.WriteLine(always); }
    public int NeverReadA;


    public int FB = 1; private readonly int _gB = 2; private int _uB;
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private static int PrivB(int unusedP) => 1;
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; }
}
public class DNone : CNone { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private static void EvUse() { } }
public partial class Pt { public enum N { A } }
public partial class Pt { public void UnusedPt() { } }
public class Deep { public class In { public enum N { A } public void AfterInner() { } } public void AfterDeep() { } }
public class Deep2 { public void BeforeDeep() { } public class In { public void InNoNested() { } } }
public interface IAfter { public enum N { A } void InIfc(); }
public struct Sa { public enum N { A } public void InStruct() { } }
public class Next { public void PlainAfterOthers() { } }
public static class Prog { public static void Main() { new DCls().Use(); new DEnm().Use(); new DDlg().Use(); new DStr().Use(); new DIfc().Use(); new DRec().Use(); new DPrvCls().Use(); new DEmptyCls().Use(); new DNone().Use(); new Pt(); new Deep(); new Deep.In(); new Deep2(); new Deep2.In(); new Next(); Console.WriteLine(typeof(IAfter)); Console.WriteLine(new Sa()); } }
