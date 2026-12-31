// rules: UnusedMember.Global CS8601
#nullable enable
using System;
public static class Receivers
{
    public static int Pick<T>(this ReadOnlySpan<T> span) => 0; //~ UnusedMember.Global
    public static int Pick<T>(this Span<T> span) => 1;
    public static int Invoke<T>(Span<T> span) => span.Pick(); //~ UnusedMember.Global
}
public class Store<T>
{
    public T? Optional;
    public T Required = default!;
    public static void Reset<U>(Store<U> store) //~ UnusedMember.Global
    {
        store.Optional = default;
        store.Required = default; //~ CS8601
    }
}
