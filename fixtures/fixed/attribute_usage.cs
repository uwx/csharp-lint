// rules: RedundantAttributeUsageProperty
using System;
namespace F;
[AttributeUsage(AttributeTargets.Field | AttributeTargets.Property)] public sealed class A : Attribute;
[AttributeUsage(AttributeTargets.Class | AttributeTargets.Field, Inherited = false)] public sealed class B : Attribute;
[AttributeUsage(AttributeTargets.Method)] public sealed class C : Attribute;
[AttributeUsage(AttributeTargets.Class)] public sealed class D : Attribute;
