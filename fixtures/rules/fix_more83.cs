// rules: CapturedPrimaryConstructorParameterIsMutable
using System;

namespace More83;

public class U7(int a) //~ CapturedPrimaryConstructorParameterIsMutable
{
    public int G() => a;
    public int H => a++;
    public void F() { a = 2; Console.WriteLine(a); }
}
