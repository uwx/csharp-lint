// rules: IDE0390 IDE0391
using System.Threading.Tasks;

interface I
{
    void M();
    Task T();
}

class Base
{
    public virtual void N() { }
}

class Impl : Base, I
{
    public void M() { }
    public Task T()
    {
        return Task.CompletedTask;
    }
    public override void N() { }
    public void Plain() { }
    public Task PlainT()
    {
        return Task.CompletedTask;
    }
}
