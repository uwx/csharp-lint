// rules: CS8018
public class C<T>
{
    public class Inner { }
    public void M(Inner i) { }
    public void M2(Inner[] i) { }
    public void M4(int i) { }
    /// <see cref="C{T}.M(Inner)"/> //~ CS8018
    public void N1() { }
    /// <see cref="C{T}.M(C{T}.Inner)"/>
    public void N2() { }
    /// <see cref="M4(Inner)"/> //~ CS8018
    public void N3() { }
    /// <see cref="M(Inner)"/>
    public void N4() { }
    /// <see cref="C{T}.Missing(Inner)"/>
    public void N5() { }
    /// <see cref="C{T}.M2(Inner[])"/> //~ CS8018
    public void N6() { }
}
