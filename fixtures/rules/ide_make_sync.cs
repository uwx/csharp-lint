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
    public async void M() { } //~ IDE0391
    public async Task T() //~ IDE0391
    {
    }
    public override async void N() { } //~ IDE0391
    public async void Plain() { } //~ IDE0390
    public async Task PlainT() //~ IDE0390
    {
    }
}
