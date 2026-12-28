// rules: CA2265 IDE0230
using System;

namespace More35;

public static class Spans
{
    public static bool A(Span<int> sp) => sp.IsEmpty;
    public static bool B(ReadOnlySpan<int> sp) => !sp.IsEmpty;
    public static bool C(Span<int> sp) => sp.IsEmpty;

    public static byte[] Bytes() => "ABC"u8.ToArray();
    public static byte[] Quoted() => "A\"\\B"u8.ToArray();
}
