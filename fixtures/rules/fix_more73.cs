// rules: CA2022
using System;
using System.IO;

namespace More73;

public static class Reads
{
    public static void F(Stream stream, byte[] buffer)
    {
        stream.Read(buffer, 0, buffer.Length); //~ CA2022
    }
}
