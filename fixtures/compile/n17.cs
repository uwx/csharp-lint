#nullable enable
using System;
using System.Collections.Generic;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class NotNullAttribute : Attribute { }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class CanBeNullAttribute : Attribute { }
}

class Useless17
{
    public bool F(byte value) => value == 1000;
    public bool G(byte value) => value != 1000;
}

class Tuple17
{
    public override int GetHashCode()
    {
        return (1, 2, 3, 4, 5, 6, 7, 8, 9).GetHashCode();
    }
}

[Flags]
enum Box17 { Long = 1, High = 2, Colorful = 4 }
class Mask17
{
    public bool HasColor(Box17 box) => (box & Box17.High) == Box17.Colorful;
    public bool HasHigh(Box17 box) => (box & Box17.High) == Box17.High;
}

class Base17
{
    [JetBrains.Annotations.CanBeNull]
    public virtual string GetText() => null!;
    [JetBrains.Annotations.NotNull]
    public virtual string GetName() => "";
}

class Der17 : Base17
{
    public override string GetText() => "";
    [JetBrains.Annotations.CanBeNull]
    public override string GetName() => null!;
}

class Der17b : Base17
{
    [JetBrains.Annotations.NotNull]
    public override string GetName() => "";
}

class Suppress17
{
    public bool F(object? value)
    {
        if (value! is string) return true;
        return false;
    }
}

class Cast17
{
    public double F(double? x) => (double)x;
}
