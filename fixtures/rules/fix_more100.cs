// rules: VirtualMemberCallInConstructor
namespace More100;

public class VBase
{
    public VBase()
    {
        V(); //~ VirtualMemberCallInConstructor
        System.Console.WriteLine(P); //~ VirtualMemberCallInConstructor
    }

    public virtual void V() { }
    public virtual int P { get; set; }
}
