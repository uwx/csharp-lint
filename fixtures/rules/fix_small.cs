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
    private Bad bad = new(); //~ CA2235
    private int fine;
    private int hash = 1;
    private int changing;

    public int Changing { get => changing; set { changing = value; } }

    public override int GetHashCode() => hash + changing; //~ NonReadonlyMemberInGetHashCode
}

public class Bad { }

public static class Guard
{
    public static void Check(int value)
    {
        ArgumentNullException.ThrowIfNull(value); //~ CA2264
        Console.WriteLine(value);
    }
}

public struct Writable //~ IDE0064
{
    private readonly int a;
    private int b;
    public Writable(int a, int b) { this.a = a; this.b = b; }
    public void Reset(Writable other) { this = other; }
}

public struct Annotated
{
    [NotNull] public int Value { get; set; } //~ AnnotationRedundancyAtValueType
    [AllowNull] public int Other;
}

public static class Texts
{
    public static string Simple() => """abc"""; //~ RawStringCanBeSimplified
    public static string Complex() => """
        a "b"
        """;
}

public static class Native2
{
    [LibraryImport("lib")]
    public static void Take(int[] values, int[] outs) { } //~ SYSLIB1092
}

public class Base
{
    public virtual void Run(int a = 1, string s = "x", bool b = true) { }
}

public class Derived : Base
{
    public override void Run(int a = 2, string s = "y", bool b = false) { } //~ OptionalParameterHierarchyMismatch
    [Obsolete]
    public virtual void Old() { }
}

public class Child : Derived
{
    public override void Old() { } //~ CS0672
}

public class Primary(int alpha, int beta)
{
    public int Alpha => alpha;
    public int Beta => beta;
    public void One(int alpha) => Console.WriteLine(alpha); //~ ParameterHidesPrimaryConstructorParameter
    public void Two()
    {
        int beta = 1; //~ LocalVariableHidesPrimaryConstructorParameter
        Console.WriteLine(beta);
    }
}

public class LocalHider
{
    private int Count() => 1;
    public int Run()
    {
        int Count() => 2; //~ LocalFunctionHidesMethod
        return Count();
    }
}

[ServiceContract]
public interface IFirst
{
    [OperationContract]
    int Get();
}

public interface ISecond
{
    [OperationContract]
    int Put(); //~ OperationContractWithoutServiceContract
}

public static class NullableVar
{
    public static int Length()
    {
        string? s = "abc"; //~ VariableCanBeNotNullable
        return s.Length;
    }
}
}
