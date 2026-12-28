// rules: CannotApplyEqualityOperatorToType ContainerAnnotationRedundancy InParameterWithMustDisposeResourceAttribute OutParameterWithHandlesResourceDisposalAttribute RequiredBaseTypesIsNotInherited UnreachableSwitchArmDueToIntegerAnalysis UnreachableSwitchCaseDueToIntegerAnalysis ValueRangeAttributeViolation VoidMethodWithMustDisposeResourceAttribute VoidMethodWithMustUseReturnValueAttribute
using System;
using System.Collections.Generic;
using System.IO;
using JetBrains.Annotations;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All, AllowMultiple = true)] public sealed class ValueRangeAttribute : Attribute { public ValueRangeAttribute(long from, long to) { } }
    public sealed class NonNegativeValueAttribute : Attribute { }
    public sealed class ItemNotNullAttribute : Attribute { }
    public sealed class MustDisposeResourceAttribute : Attribute { }
    public sealed class HandlesResourceDisposalAttribute : Attribute { }
    public sealed class MustUseReturnValueAttribute : Attribute { }
    public sealed class CannotApplyEqualityOperatorAttribute : Attribute { }
    public sealed class BaseTypeRequiredAttribute : Attribute { public BaseTypeRequiredAttribute(Type type) { } }
}

public class Ranges
{
    [NonNegativeValue] private int _count;

    public void Take([ValueRange(1, 5)] int a, [NonNegativeValue] int b) { }

    public void Pass(int q)
    {
        Take(9, 1); //~ ValueRangeAttributeViolation
        Take(1, -1); //~ ValueRangeAttributeViolation
        Take(5, 0);
        Take(q, q);
        if (q > 10) Take(q, q); //~ ValueRangeAttributeViolation
        _count = -3; //~ ValueRangeAttributeViolation
    }

    [ValueRange(1, 3)] public int Give(bool b)
    {
        if (b) return 5; //~ ValueRangeAttributeViolation
        return 2;
    }

    public static string Arms([ValueRange(1, 2)] int a) => a switch
    {
        1 => "a",
        2 => "b",
        3 => "c", //~ UnreachableSwitchArmDueToIntegerAnalysis
        _ => "d", //~ UnreachableSwitchArmDueToIntegerAnalysis
    };

    public static int Cases([ValueRange(1, 2)] int a)
    {
        switch (a)
        {
            case 1: return 1;
            case 3: return 3; //~ UnreachableSwitchCaseDueToIntegerAnalysis
            default: return 4;
        }
    }
}

public class Meaningless
{
    [ItemNotNull] public int Number; //~ ContainerAnnotationRedundancy
    [ItemNotNull] public List<string> Names;
    [MustDisposeResource] public void Nothing() { } //~ VoidMethodWithMustDisposeResourceAttribute
    [MustUseReturnValue] public void Ignored() { } //~ VoidMethodWithMustUseReturnValueAttribute
    [MustDisposeResource] public Stream Open() => null;
    public void In([MustDisposeResource] Stream s) { } //~ InParameterWithMustDisposeResourceAttribute
    public void Out([HandlesResourceDisposal] out Stream s) { s = null; } //~ OutParameterWithHandlesResourceDisposalAttribute
}

[BaseTypeRequired(typeof(IDisposable))] public class ClosesAttribute : Attribute { }
[Closes] public class Leaks { } //~ RequiredBaseTypesIsNotInherited
[Closes] public class Tidy : MemoryStream { }

[CannotApplyEqualityOperator]
public class Money
{
    public static bool Same(Money a, Money b) => a == b; //~ CannotApplyEqualityOperatorToType
    public static bool None(Money a) => a == null;
}
