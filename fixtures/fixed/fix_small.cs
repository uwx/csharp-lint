// rules: CA2235 CA2264 IDE0064 AnnotationRedundancyAtValueType RawStringCanBeSimplified SYSLIB1092 OptionalParameterHierarchyMismatch CS0672 ParameterHidesPrimaryConstructorParameter LocalVariableHidesPrimaryConstructorParameter LocalFunctionHidesMethod OperationContractWithoutServiceContract VariableCanBeNotNullable NonReadonlyMemberInGetHashCode
using System;
using System.Runtime.InteropServices;
using System.ServiceModel;
using System.Diagnostics.CodeAnalysis;

namespace System.ServiceModel
{
    public class ServiceContractAttribute : Attribute { }
    public class OperationContractAttribute : Attribute { }
}
namespace System.Runtime.InteropServices
{
    public class LibraryImportAttribute : Attribute { public LibraryImportAttribute(string s) { } }
}

namespace Small
{

[Serializable]
public class Holder
{
    [NonSerialized]
    private Bad bad = new();
    private int fine;
    private readonly int hash = 1;
    private int changing;

    public int Changing { get => changing; set { changing = value; } }

    public override int GetHashCode() => hash + changing;
}

public class Bad { }

public static class Guard
{
    public static void Check(int value)
    {
        Console.WriteLine(value);
    }
}

public struct Writable
{
    private int a;
    private int b;
    public Writable(int a, int b) { this.a = a; this.b = b; }
    public void Reset(Writable other) { this = other; }
}

public struct Annotated
{
    public int Value { get; set; }
    [AllowNull] public int Other;
}

public static class Texts
{
    public static string Simple() => "abc";
    public static string Complex() => """
        a "b"
        """;
}

public static class Native2
{
    [LibraryImport("lib")]
    public static void Take([In] int[] values, [In] int[] outs) { }
}

public class Base
{
    public virtual void Run(int a = 1, string s = "x", bool b = true) { }
}

public class Derived : Base
{
    public override void Run(int a = 1, string s = "x", bool b = true) { }
    [Obsolete]
    public virtual void Old() { }
}

public class Child : Derived
{
    [Obsolete]
    public override void Old() { }
}

public class Primary(int alpha, int beta)
{
    public int Alpha => alpha;
    public int Beta => beta;
    public void One(int alpha) => Console.WriteLine(alpha);
    public void Two()
    {
        int beta2 = 1;
        Console.WriteLine(beta2);
    }
}

public class LocalHider
{
    private int Count() => 1;
    public int Run()
    {
        int Count2() => 2;
        return Count2();
    }
}

[ServiceContract]
public interface IFirst
{
    [OperationContract]
    int Get();
}

[ServiceContract]
public interface ISecond
{
    [OperationContract]
    int Put();
}

public static class NullableVar
{
    public static int Length()
    {
        string s = "abc";
        return s.Length;
    }
}
}
