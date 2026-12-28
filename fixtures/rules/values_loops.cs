// rules: PossibleNullReferenceException ConditionIsAlwaysTrueOrFalse
// Values that take several rounds of a loop to settle.
class Loops
{
    static bool Next() => false;

    static int Shift()
    {
        string a = "", b = "", c = "", d = "", e = "";
        while (Next())
        {
            a = b;
            b = c;
            c = d;
            d = e;
            e = null;
        }
        return a.Length + e.Length; //~ PossibleNullReferenceException
    }

    static void Grow()
    {
        int a = 0, b = 0, c = 0, d = 0;
        for (var i = 0; Next(); i++)
        {
            a = b + 1;
            b = c + 1;
            c = d + 1;
            d = a + i;
        }
        if (a > 0) System.Console.WriteLine(b + c + d);
    }
}
