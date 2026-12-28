// rules: CollectionNeverUpdated.Global EventNeverSubscribedTo.Global FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBeMadeStatic.Global MemberCanBeMadeStatic.Local MemberCanBePrivate.Global MemberCanBeProtected.Global NotAccessedField.Global NotAccessedPositionalProperty.Global UnusedAutoPropertyAccessor.Global UnusedMember.Global UnusedMember.Local UnusedType.Global UnusedType.Local VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus6;
public class CCls
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public class N { public int Q1; } //~ UnusedMember.Global UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DCls : CCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CEnm
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public enum N { A, B } //~ UnusedMember.Global UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DEnm : CEnm { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CDlg
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public delegate void N(); //~ UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DDlg : CDlg { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CStr
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public struct N { public int Q1; } //~ UnusedMember.Global UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DStr : CStr { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CIfc
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public interface N { void Q(); } //~ UnusedMember.Global UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DIfc : CIfc { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CRec
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public record N(int Q1); //~ NotAccessedPositionalProperty.Global UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DRec : CRec { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CPrvCls
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    private class N { public int Q1; } //~ UnusedMember.Local UnusedType.Local

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DPrvCls : CPrvCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CEmptyCls
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    public class N; //~ UnusedType.Global

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Local
    public int PB { get; set; }
    public void UnusedB() { }
    public void InnerB() { Console.WriteLine(FB + _gB + PB); }
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { }
    public event Action? EvB;
    public int RetB() => PrivB(1);
    public List<int> ColB = new(); public int ColUseB() => ColB.Count;
    public void ParamB(int always) { Console.WriteLine(always); }
    public int NeverReadB;
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DEmptyCls : CEmptyCls { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public class CNone
{
    public int FA = 1; private int _gA = 2; private int _uA; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PA { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedA() { } //~ UnusedMember.Global
    public void InnerA() { Console.WriteLine(FA + _gA + PA); } //~ MemberCanBeProtected.Global
    private void UnusedPrivA() { } //~ UnusedMember.Local
    private int PrivA(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtA() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvA; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetA() => PrivA(1); //~ MemberCanBeProtected.Global
    public List<int> ColA = new(); public int ColUseA() => ColA.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamA(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadA; //~ NotAccessedField.Global
    

    public int FB = 1; private int _gB = 2; private int _uB; //~ FieldCanBeMadeReadOnly.Global FieldCanBeMadeReadOnly.Local MemberCanBePrivate.Global
    public int PB { get; set; } //~ UnusedAutoPropertyAccessor.Global
    public void UnusedB() { } //~ UnusedMember.Global
    public void InnerB() { Console.WriteLine(FB + _gB + PB); } //~ MemberCanBeProtected.Global
    private void UnusedPrivB() { } //~ UnusedMember.Local
    private int PrivB(int unusedP) => 1; //~ MemberCanBeMadeStatic.Local
    public virtual void VirtB() { } //~ MemberCanBeProtected.Global VirtualMemberNeverOverridden.Global
    public event Action? EvB; //~ EventNeverSubscribedTo.Global UnusedMember.Global
    public int RetB() => PrivB(1); //~ MemberCanBeProtected.Global
    public List<int> ColB = new(); public int ColUseB() => ColB.Count; //~ CollectionNeverUpdated.Global FieldCanBeMadeReadOnly.Global MemberCanBePrivate.Global MemberCanBeProtected.Global
    public void ParamB(int always) { Console.WriteLine(always); } //~ MemberCanBeMadeStatic.Global MemberCanBeProtected.Global
    public int NeverReadB; //~ NotAccessedField.Global
    public class AfterB { public int Zz; } //~ UnusedMember.Global UnusedType.Global
}
public class DNone : CNone { public void Use() { InnerA(); InnerB(); RetA(); RetB(); ParamA(1); ParamB(1); ColUseA(); ColUseB(); NeverReadA = 1; NeverReadB = 1; VirtA(); VirtB(); EvUse(); } private void EvUse() { } } //~ MemberCanBeMadeStatic.Local
public partial class Pt { public enum N { A } } //~ UnusedMember.Global UnusedType.Global
public partial class Pt { public void UnusedPt() { } } //~ UnusedMember.Global
public class Deep { public class In { public enum N { A } public void AfterInner() { } } public void AfterDeep() { } } //~ UnusedMember.Global UnusedType.Global
public class Deep2 { public void BeforeDeep() { } public class In { public void InNoNested() { } } } //~ UnusedMember.Global
public interface IAfter { public enum N { A } void InIfc(); } //~ UnusedMember.Global UnusedType.Global
public struct Sa { public enum N { A } public void InStruct() { } } //~ UnusedMember.Global UnusedType.Global
public class Next { public void PlainAfterOthers() { } } //~ UnusedMember.Global
public static class Prog { public static void Main() { new DCls().Use(); new DEnm().Use(); new DDlg().Use(); new DStr().Use(); new DIfc().Use(); new DRec().Use(); new DPrvCls().Use(); new DEmptyCls().Use(); new DNone().Use(); new Pt(); new Deep(); new Deep.In(); new Deep2(); new Deep2.In(); new Next(); Console.WriteLine(typeof(IAfter)); Console.WriteLine(new Sa()); } } //~ UnusedMember.Global UnusedType.Global
