// rules: SpecifyACultureInStringConversionExplicitly ReferenceEqualsWithValueType CA2244 UnassignedReadonlyField
using System;
using System.Collections.Generic;

namespace Misc;

public class Texts
{
    public string A(double d) => d.ToString(); //~ SpecifyACultureInStringConversionExplicitly
    public string B(DateTime t) => t.ToString(); //~ SpecifyACultureInStringConversionExplicitly
    public string C(decimal m) => Convert.ToString(m); //~ SpecifyACultureInStringConversionExplicitly
    public string D(int i) => i.ToString();
    public string E(double d) => d.ToString("F");
    public string F(double d) => Convert.ToString(d, null!);
}

public class Refs
{
    public bool A() => object.ReferenceEquals(1, 2); //~ ReferenceEqualsWithValueType
    public bool B(int x, int y) => object.ReferenceEquals(x, y); //~ ReferenceEqualsWithValueType
    public bool C(object o) => object.ReferenceEquals(o, 1); //~ ReferenceEqualsWithValueType
    public bool D(int x, int y) => object.ReferenceEquals(x + 1, y * 2); //~ ReferenceEqualsWithValueType
    public bool E(int x) => object.ReferenceEquals(Get(x), x); //~ ReferenceEqualsWithValueType
    private static object Get(int x) => x;
}

public class Inits
{
    private static int Make() => 1;
    public Dictionary<int, int> A() => new() { [1] = 3, [1] = 2 }; //~ CA2244
    public Dictionary<int, int> B() => new() { [1] = 3, [2] = 4, [1] = 5 }; //~ CA2244
    public Dictionary<int, int> C() => new() { [1] = Make(), [1] = 2 }; //~ CA2244
    public Dictionary<int, int> D() => new() { [1] = 3, [2] = 4 };
}

public class Fields
{
    public readonly int Value; //~ UnassignedReadonlyField
    public readonly string Name = "";
    private static int Get(int x) => x;
}

public struct SFields
{
    public readonly int Value; //~ UnassignedReadonlyField
}
