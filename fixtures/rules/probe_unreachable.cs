// rules: ConvertIfToOrExpression HeuristicUnreachableCode LoopVariableIsNeverChangedInsideLoop
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus4;

public class Unr
{
    private static bool Cond(int i) => i > 1;
    public void U(string[] n, bool p)
    {
        var a = true; foreach (var x in n) { if (!a) { a = true; Console.WriteLine(1); } else Console.WriteLine(x); } //~ HeuristicUnreachableCode
        var b = false; if (b) { Console.WriteLine(1); } //~ HeuristicUnreachableCode
        var c = false; if (c) { Console.WriteLine(1); } c = true; Console.WriteLine(c); //~ HeuristicUnreachableCode
        var d = true; if (d) Console.WriteLine(1); else { Console.WriteLine(2); } //~ HeuristicUnreachableCode
        var e = false; if (Cond(1)) e = true; if (e) { Console.WriteLine(1); } //~ ConvertIfToOrExpression
        var f = false; if (f && n.Length > 1) { Console.WriteLine(1); } //~ HeuristicUnreachableCode
        var g = false; if (f || g) { Console.WriteLine(1); } //~ HeuristicUnreachableCode
        var h = 1; if (h == 2) { Console.WriteLine(1); }
        var i = true; if (!i) return; Console.WriteLine(1); //~ HeuristicUnreachableCode
        var j = false; while (j) { Console.WriteLine(1); } //~ HeuristicUnreachableCode LoopVariableIsNeverChangedInsideLoop
        var k = false; Console.WriteLine(k ? 1 : 2);
        var l = false; foreach (var x in n) { if (l) { Console.WriteLine(x); } l = true; }
        var m = false; Action z = () => m = true; z(); if (m) { Console.WriteLine(1); }
        var o = false; if (o) { } //~ HeuristicUnreachableCode
        var q = true; if (!q) { Console.WriteLine(1); Console.WriteLine(2); } else if (Cond(2)) { Console.WriteLine(3); } //~ HeuristicUnreachableCode
    }
}
