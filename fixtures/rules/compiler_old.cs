// rules: CS9269
using System;
using System.Diagnostics.CodeAnalysis;
namespace System.Diagnostics.CodeAnalysis
{
    [AttributeUsage(AttributeTargets.Method)]
    public sealed class UnscopedRefAttribute : Attribute { }
}
public struct UnscopedOld
{
    [UnscopedRef] //~ CS9269
    public ref int Get() { return ref _x; }
    private int _x;
}
