// rules: CS0279 CS1062 CS1064 CS8778 CS8848 CS8909 CS8973 CS9042 CS9082 CS9084 CS9085 CS9087 CS9125
using System;
using System.Collections;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;

public class Hidden : IEnumerable<int>
{
    internal IEnumerator<int> GetEnumerator() => null!;
    IEnumerator<int> IEnumerable<int>.GetEnumerator() => null!;
    IEnumerator IEnumerable.GetEnumerator() => null!;
}

public class Old : IEnumerable
{
    [Obsolete] public void Add(int a) { }
    [Obsolete("Use the other one")] public void Add(string a) { }
    public void Add(char a) { }
    public IEnumerator GetEnumerator() => null!;
}

public class Partial { [Obsolete] public required int Value { get; set; } } //~ CS9042

public struct Native
{
    [MarshalAs(UnmanagedType.ByValArray)] public int[] Open; //~ CS9125
    [MarshalAs(UnmanagedType.ByValArray, SizeConst = 4)] public int[] Fixed;
}

public unsafe struct Pointers
{
    private int value;

    public ref int Own() { return ref value; } //~ CS9084

    public ref int Copy(int a)
    {
        ref int alias = ref a;
        if (a > 1)
            return ref a; //~ CS9087
        return ref alias; //~ CS9082
    }

    public ref int Fine(ref int a, int[] b)
    {
        ref int alias = ref a;
        if (a > 1)
            return ref b[0];
        return ref alias;
    }

    public void Assign(ref int a, ref int b)
    {
        int inner = 1;
        ref int alias = ref b;
        alias = ref a;
        alias = ref inner; //~ CS9085
    }
}

public unsafe class Operators
{
    public void M(Hidden hidden, delegate*<void> a, delegate*<void> b, IEnumerable<int>? c, int[] d)
    {
        foreach (var x in hidden) { } //~ CS0279
        _ = new Old { 1, "a", 'c' }; //~ CS1062 CS1064
        _ = a == b; //~ CS8909
        _ = a == null;
        _ = (nint)0xFFFFFFFFFF; //~ CS8778
        _ = unchecked((nint)0xFFFFFFFFFF);
        const nint one = 1;
        _ = one + int.MaxValue; //~ CS8973
        _ = one + 1;
        _ = c ?? from x in d select x; //~ CS8848
        _ = c ?? (from x in d select x);
    }
}
