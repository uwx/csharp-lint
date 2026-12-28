// rules: CheckForReferenceEqualityInstead.1 CheckForReferenceEqualityInstead.2 CheckForReferenceEqualityInstead.3 CheckForReferenceEqualityInstead.4
#nullable disable
using System;
using System.Reflection;
namespace M1;
public class T
{
    public void F(Type s, Type t, object o, MethodInfo m, MethodInfo n, Assembly a, Assembly b, TypeInfo ti, Module mo, Module mp, MemberInfo mi)
    {
        _ = s == t; _ = s != t; _ = s == t; _ = s != t; _ = object.Equals(s, t); _ = s.Equals(o); _ = s.Equals((object)t); _ = o.Equals(s); _ = Equals(s, o); _ = Equals(o, s);
        _ = s.GetType() == typeof(int); _ = typeof(int) == s; _ = !(s == t); _ = s?.Equals(t); _ = s == null; _ = Type.Equals(s, t); _ = !object.Equals(s, t); _ = !Type.Equals(s, t);
        _ = m.Equals(n); _ = Equals(m, n); _ = a.Equals(b); _ = ti == s; _ = s.Equals(ti); _ = mo.Equals(mp); _ = mi.Equals(m); if (s != t) { } if ((s == t) == false) { } _ = ti.Equals(ti); _ = s == s;
    }
    public void G(Type s, Type t, Type u) { _ = s.IsClass && s == t || t.BaseType == u; Func<bool> f = () => s == u; f(); _ = s == (t ?? u); _ = (s ?? t) == u; _ = s == t; }
}
