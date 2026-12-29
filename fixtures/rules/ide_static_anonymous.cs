// rules: IDE0320
using System;

class StaticAnon
{
    void M(Func<int, int> f) { }

    void F()
    {
        M(x => x + 1); //~ IDE0320
        M(static x => x + 1);
        int y = 1;
        M(x => x + y);
        Action a = delegate { }; //~ IDE0320
        Action b = () => { }; //~ IDE0320
        M(delegate (int x) { return x + 1; }); //~ IDE0320
        a();
        b();
    }
}
