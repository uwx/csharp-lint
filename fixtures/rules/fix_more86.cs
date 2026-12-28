// rules: EmptyGeneralCatchClause
using System;

namespace More86;

public static class Catches
{
    public static void F()
    {
        try { Console.WriteLine(1); } catch { } //~ EmptyGeneralCatchClause
        try { Console.WriteLine(2); } catch (InvalidOperationException) { Console.WriteLine(3); } catch { } //~ EmptyGeneralCatchClause
        try { Console.WriteLine(4); } catch { } finally { Console.WriteLine(5); } //~ EmptyGeneralCatchClause
    }
}
