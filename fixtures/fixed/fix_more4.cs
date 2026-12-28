// rules: BitwiseOperatorOnEnumWithoutFlags SYSLIB1097 AsyncVoidMethodWithoutAwait ShiftExpressionResultEqualsZero SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault PossibleUnintendedQueryableAsEnumerable
using System;
using System.Linq;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;

namespace More4;

[Flags]
public enum Bits { A = 1, B = 2, C = 4 }

public class UseBits
{
    public Bits Both(Bits x) => x | Bits.A;
    public Bits And(Bits x) => x & Bits.B;
}

[GeneratedComInterface]
[Guid("00000000-0000-0000-0000-000000000001")]
public partial interface IFoo
{
    void Bar();
}

[GeneratedComClass]
public partial class FooImpl : IFoo
{
    public void Bar() { }
}

public class Asyncs
{
    public void Run() { Console.WriteLine(); }
    public void Other() { Console.WriteLine(); }
}

public class Shifts
{
    public int A() => 1 << 32;
    public int B(int x) => x << 32;
    public int C() => 0 << 32;
}

public enum Day { Mon, Tue, Wed }

public static class Days
{
    public static int Name(Day d) => d switch
    {
        Day.Mon => 1,
        Day.Tue => throw new ArgumentOutOfRangeException(nameof(d)),
        Day.Wed => throw new ArgumentOutOfRangeException(nameof(d)),
        _ => throw new ArgumentOutOfRangeException(nameof(d))
    };

    public static int Inline(Day d) => d switch { Day.Mon => 1, Day.Tue => throw new Exception(), Day.Wed => throw new Exception(), _ => throw new Exception() };

    public static int Covered(Day d) => d switch
    {
        Day.Mon => 1,
        Day.Tue => 2,
        Day.Wed => 3,
        _ => throw new Exception()
    };
}

public static class Queries
{
    public static int Count(IQueryable<int> q) => System.Linq.Enumerable.AsEnumerable(q).ToList().Count;
    public static int Count2(IQueryable<int> q) => q.Where(x => x > 0).Count();
}
