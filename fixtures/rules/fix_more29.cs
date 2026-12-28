// rules: CSharp14OverloadResolutionWithSpanBreakingChange
using System;
using System.Linq;
using System.Linq.Expressions;

namespace More29;

public static class Spans
{
    public static void Run(string[] a, IQueryable<string> q)
    {
        Console.WriteLine(q.Where(x => a.Contains(x)).Count()); //~ CSharp14OverloadResolutionWithSpanBreakingChange
        Expression<Func<string, bool>> e = x => a.Contains(x); //~ CSharp14OverloadResolutionWithSpanBreakingChange
        var b = a.Contains("x");
        Console.WriteLine(e);
        Console.WriteLine(b);
    }
}
