// rules: UnusedParameterInPartialMethod
using System;
using System.Collections.Generic;

namespace More17;

public partial class Partial
{
    partial void A(int used, string unused);
    partial void A(int used, string unused) //~ UnusedParameterInPartialMethod
    {
        Console.WriteLine(used);
    }

    partial void B(string first, int second, string third);
    partial void B(string first, int second, string third) //~ UnusedParameterInPartialMethod
    {
        Console.WriteLine(first + third);
    }

    partial void C(string only);
    partial void C(string only) //~ UnusedParameterInPartialMethod
    {
    }

}
