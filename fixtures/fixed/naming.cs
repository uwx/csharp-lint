// rules: InconsistentNaming
using System;
using System.Linq;
namespace lowerNs.Inner_Ns
{
    public class lowerType<item, TOk, Tbad> { }
    public class Under_Score { }
    public class IOThing { }
    public class XMLReader { }
    public class HTTPServer { }
    public class Has2D { }
    public class Trail_ { }
    public class _Lead { }
    public class ABC { }
    public class AB { }
    public class A { }
    public interface Thing { }
    public interface IThing { }
    public interface Ithing { }
    public interface iThing { }
    public struct S1b { }
    public record rec(int lower, int Upper);
    public delegate void del(int Arg);
    public enum E1 { lower, UPPER, Mixed_Case, Ok, X, XY, V1_0 }
    public class Fields
    {
        public int pubField; public int PubField; public int _pubField; protected int protField; internal int intField; internal int _intern;
        private int privField; private int _privField; private int PrivField; private int _mField; private int _PrivField; private int _two; private int _id2; private int _iD; private int _xY; private int _aBCd;
        public static int pubStat; public static int PubStat; private static int privStat; private static int _privStat; private static int _sStat; private static int PrivStat; internal static int intStat;
        public const int pubConst = 1; public const int PUB_CONST = 1; public const int PUBCONST = 1; private const int privConst = 1; private const int PRIV_CONST = 1; private const int PrivConst = 1; private const int C = 1;
        public static readonly int pubSro; public static readonly int PUB_SRO; private static readonly int privSro; private static readonly int _privSro; private static readonly int PrivSro; private static readonly int PRIV_SRO; private static readonly int SSro;
        private readonly int _roField; public readonly int pubRo; public readonly int PubRo;
        public int prop { get; set; } public int Prop { get; set; } public int PROP { get; set; } public int PropID { get; set; } public int IDProp { get; set; } public int _prop { get; set; } public int GetXYZ { get; set; }
        private int PrivProp { get; set; }
        public event EventHandler evt; public event EventHandler Evt; private event EventHandler _evt; private event EventHandler pevt; private event EventHandler Pevt;
        public void method() { } public void Method_One() { } public void METHOD() { } private void PrivMethod() { } public void DoIO() { } public void DoABC() { } public void on_Click() { } public void Get2d() { } public void Get2D3() { } public void Get2DX() { }
        public void Generic<t, TKey, Tkey, K, T1>() { }
        public void Params(int Param, int _param, int param_two, int pARAM, int xY, int ID, int id2, int @class, int _, int __) { }
        public void Locals()
        {
            int Local = 1; int local = 2; int _local = 3; int loCal = 4; int myId = 5; int X = 6; int x = 7; int xy = 8; int aB = 9; int x_ = 10; int localIo = 11;
            const int LOCAL_CONST = 1; const int LocalConst = 2; const int localConst = 3;
            void localFunc() { } void LocalFunc() { } void _localFunc() { }
            foreach (var Item in new[] { 1 }) { }
            if (int.TryParse("", out var Out)) { }
            var (first, second) = (1, 2);
            try { } catch (Exception ex) { }
            var q = from Q in new[] { 1 } let L = Q where L > 1 select Q;
            Func<int, int> f = arg => arg; Func<int, int> g = (int arg2) => arg2;
            object o = 1; if (o is int pat) { }
            using var us = new System.IO.MemoryStream();
            for (int I = 0; I < 1; I++) { }
            var t = (Named: 1, other: 2); var an = new { lower = 1, Upper = 2 };
        Label_one: goto Label_one;
        }
        public int this[int Idx] => 1;
    }
    public class PrimaryClass(int Ctor, int ctor2, int _ctor3) { }
    public abstract class Base { public abstract void over_ride(); public virtual int virt { get; } }
    public class Derived : Base, IExp { public override void over_ride() { } public override int virt { get; } void IExp.exp_licit() { } int IExp.prop => 1; }
    public interface IExp { void exp_licit(); int prop { get; } }
    public class Impl : IExp { public void exp_licit() { } public int prop => 1; }
    public class ÉcoleType { public int café; }
    public static class Native { [System.Runtime.InteropServices.DllImport("x")] public static extern int native_call(int some_arg); }
}
