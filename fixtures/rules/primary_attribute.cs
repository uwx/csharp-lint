// rules: ConvertToPrimaryConstructor
using System;
namespace F;
[AttributeUsage(AttributeTargets.Class)]
public sealed class A : Attribute
{
    public int X { get; }
    public int Y { get; }
    public A(int x) { X = x; Y = 0; }
    public A(int x, int y) { X = x; Y = y; } //~ ConvertToPrimaryConstructor
}
