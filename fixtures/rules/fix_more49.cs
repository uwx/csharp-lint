// rules: RedundantFixedPointerDeclaration UsingStatementResourceInitializationExpression
using System;

namespace More49;

public unsafe struct Buf
{
    public fixed byte Buffer[4];

    public void G()
    {
        fixed (byte* ptr = Buffer) //~ RedundantFixedPointerDeclaration
        {
            Console.WriteLine(ptr[0] + ptr[1] + ptr[2] + ptr[3]);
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
        using (var x = new Res { Prop = CalculateValue() }) //~ UsingStatementResourceInitializationExpression
        {
            Console.WriteLine(x);
        }
    }
}
