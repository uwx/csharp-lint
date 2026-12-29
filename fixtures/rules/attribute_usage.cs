// rules: RedundantAttributeUsageProperty
using System;
namespace F;
[AttributeUsage(AttributeTargets.Field | AttributeTargets.Property, Inherited = false)] public sealed class A : Attribute; //~ RedundantAttributeUsageProperty
[AttributeUsage(AttributeTargets.Class | AttributeTargets.Field, Inherited = false)] public sealed class B : Attribute;
[AttributeUsage(AttributeTargets.Method, AllowMultiple = false)] public sealed class C : Attribute; //~ RedundantAttributeUsageProperty
[AttributeUsage(AttributeTargets.Class, Inherited = true)] public sealed class D : Attribute; //~ RedundantAttributeUsageProperty
