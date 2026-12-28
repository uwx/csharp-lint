// rules: RedundantCatchClause
using System;

namespace More60;

public static class Catches
{
    public static void F()
    {
        try { Console.WriteLine(1); } catch (Exception) { throw; } //~ RedundantCatchClause
    }
}
