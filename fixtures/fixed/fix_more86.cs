// rules: EmptyGeneralCatchClause
using System;

namespace More86;

public static class Catches
{
    public static void F()
    {
        { Console.WriteLine(1); }
        try { Console.WriteLine(2); } catch (InvalidOperationException) { Console.WriteLine(3); } 
        try { Console.WriteLine(4); }  finally { Console.WriteLine(5); }
    }
}
