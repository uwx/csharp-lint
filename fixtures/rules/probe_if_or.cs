// rules: ConvertIfToOrExpression
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus;

public class Ors
{
    private bool _f;
    private bool Prop { get; set; }
    private static bool Cond(int x) => x > 1;

    public bool Run(bool p, int x)
    {
        bool a01 = Cond(x); if (Cond(x + 1)) a01 = true; //~ ConvertIfToOrExpression
        bool a02 = false; if (Cond(x)) a02 = true; //~ ConvertIfToOrExpression
        bool a03 = Cond(x); if (Cond(x + 1)) { a03 = true; } //~ ConvertIfToOrExpression
        bool a04 = Cond(x); if (Cond(x + 1)) a04 = false;
        bool a05 = Cond(x); Console.WriteLine(); if (Cond(x + 1)) a05 = true;
        bool a06 = Cond(x); if (Cond(x + 1)) a06 = true; else Console.WriteLine();
        bool a07 = Cond(x); if (a07) a07 = true;
        bool a08 = Cond(x); if (!a08) a08 = Cond(x + 1);
        bool a09; a09 = Cond(x); if (Cond(x + 1)) a09 = true; //~ ConvertIfToOrExpression
        if (Cond(x)) p = true;
        if (Cond(x)) _f = true;
        if (Cond(x)) this._f = true;
        if (Cond(x)) Prop = true;
        bool a10 = Cond(x); if (x > 1 && x < 5) a10 = true; //~ ConvertIfToOrExpression
        bool a11 = Cond(x); if (x > 1 || x < 5) a11 = true; //~ ConvertIfToOrExpression
        bool a12 = Cond(x); foreach (var i in new[] { 1, 2 }) if (Cond(i)) a12 = true;
        bool a13 = Cond(x); foreach (var i in new[] { 1, 2 }) { if (Cond(i)) a13 = true; }
        return a01 | a02 | a03 | a04 | a05 | a06 | a07 | a08 | a09 | a10 | a11 | a12 | a13 | p | _f | Prop;
    }
}
