// rules: CanReplaceCastWithLambdaReturnType
#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace More12;

public interface IBase { }
public class Derived : IBase { }

public static class Lambdas
{
    public static void Run(List<Derived> items)
    {
        var a = items.Select(x => (IBase)x).ToList(); //~ CanReplaceCastWithLambdaReturnType
        var b = items.Select((x) => (IBase)x).ToList(); //~ CanReplaceCastWithLambdaReturnType
        var c = items.Select((Derived x) => (IBase)x).ToList(); //~ CanReplaceCastWithLambdaReturnType
        var d = items.Where(x => (IBase)x != null).ToList();
        Func<Derived, Task<IBase>> e = async x => { await Task.Yield(); return (IBase)x; };
        Func<Derived, Task<IBase>> f = async x => { await Task.Yield(); return x; };
        Console.WriteLine($"{a.Count}{b.Count}{c.Count}{d.Count}{e}{f}");
    }
}
