// rules: ClassWithVirtualMembersNeverInherited.Global UnusedMemberHierarchy.Global VirtualMemberNeverOverridden.Global
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Collections;

namespace sus;

public class V1
{
    public virtual int Never() => 1; //~ VirtualMemberNeverOverridden.Global
    public virtual int Overridden() => 1;
    protected virtual int ProtectedNever() => 1; //~ VirtualMemberNeverOverridden.Global
    internal virtual int InternalNever() => 1; //~ VirtualMemberNeverOverridden.Global
    public virtual int Prop { get; set; } //~ VirtualMemberNeverOverridden.Global
    public virtual event Action? Ev; //~ VirtualMemberNeverOverridden.Global
    public int Use() { Ev?.Invoke(); return Never() + Overridden() + ProtectedNever() + InternalNever() + Prop + Unused2(); }
    public virtual int Unused() => 1;
    public virtual int Unused2() => 1; //~ VirtualMemberNeverOverridden.Global
}
public class V2 : V1 { public override int Overridden() => 2; }
public class V3 : V2 { public override int Unused() => 2; }

public interface IThing { int Impl(); int ImplUsed(); }
public class Thing : IThing //~ ClassWithVirtualMembersNeverInherited.Global
{
    public virtual int Impl() => 1;
    public virtual int ImplUsed() => 1;
    public virtual int NotImpl() => 1;
}

public class Coll : ICollection<int> //~ ClassWithVirtualMembersNeverInherited.Global
{
    private readonly List<int> _l = [];
    public virtual int Count => _l.Count;
    public virtual bool IsReadOnly => false;
    public virtual void Add(int item) => _l.Add(item);
    public virtual void Clear() => _l.Clear();
    public virtual bool Contains(int item) => _l.Contains(item);
    public virtual void CopyTo(int[] array, int arrayIndex) => _l.CopyTo(array, arrayIndex);
    public virtual bool Remove(int item) => _l.Remove(item);
    public IEnumerator<int> GetEnumerator() => _l.GetEnumerator();
    IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    public virtual void Extra() { }
    public virtual void ExtraUnused() { }
}

public class H1
{
    public virtual void OnlyBase() { } //~ UnusedMemberHierarchy.Global
    public virtual void CalledOnBase() { }
    public virtual void CalledOnDerived() { }
    public virtual void NoOneCalls() { }
    public virtual void CalledInOwnType() { }
    public void Run() => CalledInOwnType();
    public virtual int SetBase { get; set; } //~ UnusedMemberHierarchy.Global
    public virtual int NeverUsedProp { get; set; }
}
public class H2 : H1
{
    public override void OnlyBase() => base.OnlyBase();
    public override void CalledOnBase() => base.CalledOnBase();
    public override void CalledOnDerived() => base.CalledOnDerived();
    public override void NoOneCalls() { }
    public override void CalledInOwnType() => base.CalledInOwnType();
    public override int SetBase { get => base.SetBase; set => base.SetBase = value; }
    public override int NeverUsedProp { get => 1; set { } }
}

public static class Program
{
    public static void Main()
    {
        var v = new V1(); v.Use(); new V2().Use(); new V3().Use();
        IThing t = new Thing(); t.ImplUsed(); ((Thing)t).NotImpl();
        var c = new Coll(); c.Extra(); c.Add(1); Console.WriteLine(c.Count);
        H1 h = new H2(); h.CalledOnBase(); new H2().CalledOnDerived(); h.Run(); Console.WriteLine(h.SetBase);
        new Cols().Run(); new Ors().Run(true, 1); new Cult().Run(1, 1, 1, 1, default, default);
    }
}
