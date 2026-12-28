// rules: IDE0059 RedundantAssignment
public class C
{
    delegate void ByRef(ref int a);
    delegate void ByOut(out int a);
    delegate void ByValue(int a);

    public void M()
    {
        // The caller sees these assignments.
        Use((ref int a) => { a = 1; });
        Use((out a) => { a = 1; });
        Use((int a) => { a = 1; }); //~ IDE0059 RedundantAssignment
    }

    static void Use(ByRef d) => d.ToString();
    static void Use(ByOut d) => d.ToString();
    static void Use(ByValue d) => d.ToString();
}
