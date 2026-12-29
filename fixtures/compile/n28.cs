#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using JetBrains.Annotations;

interface IBase28 { }
class Derived28 : IBase28 { }
class CastArg28
{
    public void F()
    {
        var derivedInstance = new Derived28();
        Task<IBase28> task = Task.FromResult((IBase28)derivedInstance);
        Console.WriteLine(task);
    }
}
interface IDerived28 : IBase28 { }
class DerivedB28 : IDerived28 { }
class CastLambda28
{
    public void F()
    {
        var derivedInstance = new DerivedB28();
        IEnumerable<IDerived28> derivedItems = [derivedInstance, derivedInstance];
        var baseItems = derivedItems.Select(x => (IBase28)x).ToList();
        Console.WriteLine(baseItems);
    }
}
class BaseNull28
{
    [CanBeNull] public virtual string GetText() => null!;
}
class DerivedNull28 : BaseNull28
{
    public override string GetText() => "";
}
interface IFirst28 { void M(); }
interface ISecond28 { void M(); }
class Inherit28 : IFirst28, ISecond28
{
    /// <inheritdoc />
    public void M() { }
}
class Arr28
{
    private readonly string[,] _items = new string[,] { { "" }, { "" } };
    public void F() { Console.WriteLine(_items); }
}
class C28 { };
record Person28(string Name, int Age) { public string Name { get; init; } }
class InvalidOp28
{
    public void Method(double? x) { var y = (double)x; Console.WriteLine(y); }
}
class InvalidCast28
{
    public void Handle(object value) { if (value is Action<string>) { var action = (Action<int>)value; Console.WriteLine(action); } }
}
class TupleUse28
{
    public void F() { (int first, int second, int third) GetValues28() => (1, 2, 3); var (first, _, third) = GetValues28(); Console.WriteLine(first + third); }
}
#nullable enable
#nullable enable
class DupNullable28 { }

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
}
