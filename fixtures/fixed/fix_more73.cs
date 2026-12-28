// rules: CA2022
using System;
using System.IO;

namespace More73;

public static class Reads
{
    public static void F(Stream stream, byte[] buffer)
    {
        stream.ReadExactly(buffer, 0, buffer.Length);
    }
}
