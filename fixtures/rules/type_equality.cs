// rules: CheckForReferenceEqualityInstead.1 CheckForReferenceEqualityInstead.2 CheckForReferenceEqualityInstead.3 CheckForReferenceEqualityInstead.4
#nullable disable
using System;
using System.Reflection;
namespace M1;
public class T
{
    public void F(Type s, Type t, object o, MethodInfo m, MethodInfo n, Assembly a, Assembly b, TypeInfo ti, Module mo, Module mp, MemberInfo mi)
    {
        _ = s.Equals(t); _ = !s.Equals(t); _ = Equals(s, t); _ = !Equals(s, t); _ = object.Equals(s, t); _ = s.Equals(o); _ = s.Equals((object)t); _ = o.Equals(s); _ = Equals(s, o); _ = Equals(o, s); //~ CheckForReferenceEqualityInstead.1 CheckForReferenceEqualityInstead.2 CheckForReferenceEqualityInstead.3 CheckForReferenceEqualityInstead.4
        _ = s.GetType().Equals(typeof(int)); _ = typeof(int).Equals(s); _ = !(s.Equals(t)); _ = s?.Equals(t); _ = s.Equals(null); _ = Type.Equals(s, t); _ = !object.Equals(s, t); _ = !Type.Equals(s, t); //~ CheckForReferenceEqualityInstead.1
        _ = m.Equals(n); _ = Equals(m, n); _ = a.Equals(b); _ = ti.Equals(s); _ = s.Equals(ti); _ = mo.Equals(mp); _ = mi.Equals(m); if (!s.Equals(t)) { } if (s.Equals(t) == false) { } _ = ti.Equals(ti); _ = s.Equals(s); //~ CheckForReferenceEqualityInstead.1 CheckForReferenceEqualityInstead.3
    }
    public void G(Type s, Type t, Type u) { _ = s.IsClass && s.Equals(t) || t.BaseType.Equals(u); Func<bool> f = () => s.Equals(u); f(); _ = s.Equals(t ?? u); _ = (s ?? t).Equals(u); _ = s.Equals(o: t); } //~ CheckForReferenceEqualityInstead.1
}
