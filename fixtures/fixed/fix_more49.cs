// rules: RedundantFixedPointerDeclaration UsingStatementResourceInitializationExpression
using System;

namespace More49;

public unsafe struct Buf
{
    public fixed byte Buffer[4];

    public void G()
    {
        {
            Console.WriteLine(Buffer[0] + Buffer[1] + Buffer[2] + Buffer[3]);
        }
    }
}

public sealed class Res : IDisposable
{
    public int Prop { get; set; }
    public void Dispose() { }
    private static int CalculateValue()
    {
        if (DateTime.Now.Ticks > 0)
        {
            throw new Exception();
        }
        return 1;
    }
    public static void F()
    {
        var value = CalculateValue();
        using (var x = new Res { Prop = value })
        {
            Console.WriteLine(x);
        }
    }
}
