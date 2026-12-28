// rules: CA2265 IDE0230
using System;

namespace More35;

public static class Spans
{
    public static bool A(Span<int> sp) => sp == default; //~ CA2265
    public static bool B(ReadOnlySpan<int> sp) => sp != default; //~ CA2265
    public static bool C(Span<int> sp) => default == sp; //~ CA2265

    public static byte[] Bytes() => new byte[] { 65, 66, 67 }; //~ IDE0230
    public static byte[] Quoted() => new byte[] { 65, 34, 92, 66 }; //~ IDE0230
}
