// rules: CapturedPrimaryConstructorParameterIsMutable
using System;

namespace More83;

public class U7(int a)
{
    public int G() => _a;
    public int H => _a++;
    public void F() { _a = 2; Console.WriteLine(_a); }

    private int _a = a;
}
