// rules: IDE0320
using System;

class StaticAnonymousFunction
{
    public void F()
    {
        int captured = 1;
        var plain = x => x + 1;
        var typed = int (int x) => x + 1; //~ IDE0320
        var attributed = [Obsolete] (int x) => x + 1; //~ IDE0320
        var captures = int (int x) => x + captured;
        Console.WriteLine(plain(1) + typed(2) + attributed(3) + captures(4));
    }
}
