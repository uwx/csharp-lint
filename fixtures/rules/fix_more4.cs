// rules: BitwiseOperatorOnEnumWithoutFlags SYSLIB1097 AsyncVoidMethodWithoutAwait ShiftExpressionResultEqualsZero SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault PossibleUnintendedQueryableAsEnumerable
using System;
using System.Linq;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;

namespace More4;

public enum Bits { A = 1, B = 2, C = 4 }

public class UseBits
{
    public Bits Both(Bits x) => x | Bits.A; //~ BitwiseOperatorOnEnumWithoutFlags
    public Bits And(Bits x) => x & Bits.B; //~ BitwiseOperatorOnEnumWithoutFlags
}

[GeneratedComInterface]
[Guid("00000000-0000-0000-0000-000000000001")]
public partial interface IFoo
{
    void Bar();
}

public class FooImpl : IFoo //~ SYSLIB1097
{
    public void Bar() { }
}

public class Asyncs
{
    public async void Run() { Console.WriteLine(); } //~ AsyncVoidMethodWithoutAwait
    public async void Other() { Console.WriteLine(); } //~ AsyncVoidMethodWithoutAwait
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
    public static int Name(Day d) => d switch //~ SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault
    {
        Day.Mon => 1,
        _ => throw new ArgumentOutOfRangeException(nameof(d))
    };

    public static int Inline(Day d) => d switch { Day.Mon => 1, _ => throw new Exception() }; //~ SwitchExpressionHandlesSomeKnownEnumValuesWithExceptionInDefault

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
    public static int Count(IQueryable<int> q) => q.ToList().Count; //~ PossibleUnintendedQueryableAsEnumerable
    public static int Count2(IQueryable<int> q) => q.Where(x => x > 0).Count();
}
