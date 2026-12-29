// rules: IDE0320
using System;

class StaticAnon
{
    void M(Func<int, int> f) { }

    void F()
    {
        M(static x => x + 1);
        M(static x => x + 1);
        int y = 1;
        M(x => x + y);
        Action a = static delegate { };
        Action b = static () => { };
        M(static delegate (int x) { return x + 1; });
        a();
        b();
    }
}
