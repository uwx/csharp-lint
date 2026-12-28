// rules: ConvertIfToOrExpression HeuristicUnreachableCode LoopVariableIsNeverChangedInsideLoop
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus4;

public class Unr
{
    private static bool Cond(int i) => i > 1;
    public void U(string[] n, bool p)
    {
        var a = true; foreach (var x in n) { Console.WriteLine(x); }
        var b = false; 
        var c = false;  c = true; Console.WriteLine(c);
        var d = true; Console.WriteLine(1);
        var e = false || Cond(1); if (e) { Console.WriteLine(1); }
        var f = false; 
        var g = false; 
        var h = 1; if (h == 2) { Console.WriteLine(1); }
        var i = true;  Console.WriteLine(1);
        var j = false; 
        var k = false; Console.WriteLine(k ? 1 : 2);
        var l = false; foreach (var x in n) { if (l) { Console.WriteLine(x); } l = true; }
        var m = false; Action z = () => m = true; z(); if (m) { Console.WriteLine(1); }
        var o = false; 
        var q = true; if (Cond(2)) { Console.WriteLine(3); }
    }
}
