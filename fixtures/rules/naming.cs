// rules: InconsistentNaming
using System;
using System.Linq;
namespace lowerNs.Inner_Ns
{
    public class lowerType<item, TOk, Tbad> { } //~ InconsistentNaming
    public class Under_Score { } //~ InconsistentNaming
    public class IOThing { } //~ InconsistentNaming
    public class XMLReader { } //~ InconsistentNaming
    public class HTTPServer { } //~ InconsistentNaming
    public class Has2D { }
    public class Trail_ { } //~ InconsistentNaming
    public class _Lead { } //~ InconsistentNaming
    public class ABC { } //~ InconsistentNaming
    public class AB { } //~ InconsistentNaming
    public class A { }
    public interface Thing { } //~ InconsistentNaming
    public interface IThing { }
    public interface Ithing { } //~ InconsistentNaming
    public interface iThing { } //~ InconsistentNaming
    public struct S1b { } //~ InconsistentNaming
    public record rec(int lower, int Upper); //~ InconsistentNaming
    public delegate void del(int Arg); //~ InconsistentNaming
    public enum E1 { lower, UPPER, Mixed_Case, Ok, X, XY, V1_0 } //~ InconsistentNaming
    public class Fields
    {
        public int pubField; public int PubField; public int _pubField; protected int protField; internal int intField; internal int _intern; //~ InconsistentNaming
        private int privField; private int _privField; private int PrivField; private int m_field; private int _PrivField; private int __two; private int _id2; private int _iD; private int _xY; private int _aBCd; //~ InconsistentNaming
        public static int pubStat; public static int PubStat; private static int privStat; private static int _privStat; private static int s_stat; private static int PrivStat; internal static int intStat; //~ InconsistentNaming
        public const int pubConst = 1; public const int PUB_CONST = 1; public const int PUBCONST = 1; private const int privConst = 1; private const int PRIV_CONST = 1; private const int PrivConst = 1; private const int _c = 1; //~ InconsistentNaming
        public static readonly int pubSro; public static readonly int PUB_SRO; private static readonly int privSro; private static readonly int _privSro; private static readonly int PrivSro; private static readonly int PRIV_SRO; private static readonly int s_sro; //~ InconsistentNaming
        private readonly int roField; public readonly int pubRo; public readonly int PubRo; //~ InconsistentNaming
        public int prop { get; set; } public int Prop { get; set; } public int PROP { get; set; } public int PropID { get; set; } public int IDProp { get; set; } public int _prop { get; set; } public int GetXYZ { get; set; } //~ InconsistentNaming
        private int privProp { get; set; } //~ InconsistentNaming
        public event EventHandler evt; public event EventHandler Evt; private event EventHandler _evt; private event EventHandler pevt; private event EventHandler Pevt; //~ InconsistentNaming
        public void method() { } public void Method_One() { } public void METHOD() { } private void privMethod() { } public void DoIO() { } public void DoABC() { } public void on_Click() { } public void Get2d() { } public void Get2D3() { } public void Get2DX() { } //~ InconsistentNaming
        public void Generic<t, TKey, Tkey, K, T1>() { } //~ InconsistentNaming
        public void Params(int Param, int _param, int param_two, int pARAM, int xY, int ID, int id2, int @class, int _, int __) { } //~ InconsistentNaming
        public void Locals()
        {
            int Local = 1; int local = 2; int _local = 3; int lo_cal = 4; int myID = 5; int X = 6; int x = 7; int XY = 8; int aB = 9; int x_ = 10; int localIO = 11; //~ InconsistentNaming
            const int LOCAL_CONST = 1; const int LocalConst = 2; const int localConst = 3; //~ InconsistentNaming
            void localFunc() { } void LocalFunc() { } void _localFunc() { } //~ InconsistentNaming
            foreach (var Item in new[] { 1 }) { } //~ InconsistentNaming
            if (int.TryParse("", out var Out)) { } //~ InconsistentNaming
            var (First, second) = (1, 2); //~ InconsistentNaming
            try { } catch (Exception Ex) { } //~ InconsistentNaming
            var q = from Q in new[] { 1 } let L = Q where L > 1 select Q;
            Func<int, int> f = Arg => Arg; Func<int, int> g = (int Arg2) => Arg2; //~ InconsistentNaming
            object o = 1; if (o is int Pat) { } //~ InconsistentNaming
            using var Us = new System.IO.MemoryStream(); //~ InconsistentNaming
            for (int I = 0; I < 1; I++) { }
            var t = (Named: 1, other: 2); var an = new { lower = 1, Upper = 2 };
        Label_one: goto Label_one;
        }
        public int this[int Idx] => 1; //~ InconsistentNaming
    }
    public class PrimaryClass(int Ctor, int ctor2, int _ctor3) { } //~ InconsistentNaming
    public abstract class Base { public abstract void over_ride(); public virtual int virt { get; } } //~ InconsistentNaming
    public class Derived : Base, IExp { public override void over_ride() { } public override int virt { get; } void IExp.exp_licit() { } int IExp.prop => 1; }
    public interface IExp { void exp_licit(); int prop { get; } } //~ InconsistentNaming
    public class Impl : IExp { public void exp_licit() { } public int prop => 1; }
    public class ÉcoleType { public int café; } //~ InconsistentNaming
    public static class Native { [System.Runtime.InteropServices.DllImport("x")] public static extern int native_call(int some_arg); } //~ InconsistentNaming
}
