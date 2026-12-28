// rules: SpecifyACultureInStringConversionExplicitly ReferenceEqualsWithValueType CA2244 UnassignedReadonlyField
using System;
using System.Collections.Generic;

namespace Misc;

public class Texts
{
    public string A(double d) => d.ToString(System.Globalization.CultureInfo.CurrentCulture);
    public string B(DateTime t) => t.ToString(System.Globalization.CultureInfo.CurrentCulture);
    public string C(decimal m) => Convert.ToString(m, System.Globalization.CultureInfo.CurrentCulture);
    public string D(int i) => i.ToString();
    public string E(double d) => d.ToString("F");
    public string F(double d) => Convert.ToString(d, null!);
}

public class Refs
{
    public bool A() => false;
    public bool B(int x, int y) => false;
    public bool C(object o) => false;
    public bool D(int x, int y) => object.ReferenceEquals(x + 1, y * 2);
    public bool E(int x) => object.ReferenceEquals(Get(x), x);
    private static object Get(int x) => x;
}

public class Inits
{
    private static int Make() => 1;
    public Dictionary<int, int> A() => new() { [1] = 2 };
    public Dictionary<int, int> B() => new() { [2] = 4, [1] = 5 };
    public Dictionary<int, int> C() => new() { [1] = Make(), [1] = 2 };
    public Dictionary<int, int> D() => new() { [1] = 3, [2] = 4 };
}

public class Fields
{
    public readonly int Value = default;
    public readonly string Name = "";
    private static int Get(int x) => x;
}

public struct SFields
{
    public readonly int Value;
}
