// rules: SYSLIB1056 SYSLIB1060 SYSLIB1061 SYSLIB1098
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.Marshalling;
namespace K3;

public class BadClass { }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadClass))] public static class C1 { } //~ SYSLIB1060

public interface BadIface { }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadIface))] public static class C2 { } //~ SYSLIB1060

public struct BadElement { public static int ConvertToUnmanaged(int a) => a; }
[CustomMarshaller(typeof(int), MarshalMode.ElementIn, typeof(BadElement))] public static class C3 { } //~ SYSLIB1060

public static class Good1 { public static int ConvertToUnmanaged(int a) => a; public static int ConvertToManaged(int a) => a; }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(Good1))] public static class C4 { }

public static class BadNative1 { public static string ConvertToUnmanaged(int a) => ""; public static int ConvertToManaged(string a) => 0; }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadNative1))] public static class C5 { } //~ SYSLIB1056

public static class BadSig1 { public static int ConvertToUnmanaged(int a) => a; public static int ConvertToManaged(long a) => 0; }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadSig1))] public static class C6 { } //~ SYSLIB1061

public static class BadSig2 { public static int ConvertToUnmanaged(int a) => a; public static long ConvertToUnmanaged(int a, Span<byte> b) => a; public static int ConvertToManaged(int a) => a; }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadSig2))] public static class C7 { } //~ SYSLIB1061

public struct BadNative2 { public string ToUnmanaged() => ""; public static BadNative2 FromUnmanaged(string a) => default; public int ToManaged(string a) => 0; public void Free() { } }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadNative2))] public static class C8 { } //~ SYSLIB1056

public struct BadSig3 { public int ToUnmanaged() => 0; public static BadSig3 FromUnmanaged(long a) => default; public int ToManaged(int a) => 0; public void Free() { } }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadSig3))] public static class C9 { } //~ SYSLIB1061

public struct HasRef { public string A; }
public static class BadNative3 { public static HasRef ConvertToUnmanaged(int a) => default; public static int ConvertToManaged(HasRef a) => 0; }
[CustomMarshaller(typeof(int), MarshalMode.Default, typeof(BadNative3))] public static class C10 { } //~ SYSLIB1056

public static class BadNative4 { public static int ConvertToManaged(string a) => 0; }
[CustomMarshaller(typeof(int), MarshalMode.UnmanagedToManagedIn, typeof(BadNative4))] public static class C11 { } //~ SYSLIB1056

[GeneratedComInterface] public partial interface IGen { void M(); }
[ComVisible(true), GeneratedComClass] public partial class Host1 : IGen { public void M() { } } //~ SYSLIB1098
[ComVisible(true)] public class Host2 : IGen { public void M() { } } //~ SYSLIB1098
[ComVisible(false)] public class Host3 : IGen { public void M() { } }
[ComVisible(true)] public class Host4 { }
