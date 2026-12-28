// rules: UnusedParameterInPartialMethod
using System;
using System.Collections.Generic;

namespace More17;

public partial class Partial
{
    partial void A(int used);
    partial void A(int used)
    {
        Console.WriteLine(used);
    }

    partial void B(string first, string third);
    partial void B(string first, string third)
    {
        Console.WriteLine(first + third);
    }

    partial void C();
    partial void C()
    {
    }

}
