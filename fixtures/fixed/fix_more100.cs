// rules: VirtualMemberCallInConstructor
namespace More100;

public class VBase
{
    public VBase()
    {
        V();
        System.Console.WriteLine(P);
    }

    public void V() { }
    public int P { get; set; }
}
