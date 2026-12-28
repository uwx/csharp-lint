// rules: StreamReadReturnValueIgnored MustUseReturnValue
using System;
using System.IO;

namespace More70;

public static class Reads
{
    public static void F(Stream stream, byte[] buffer)
    {
        stream.Read(buffer, 0, buffer.Length); //~ MustUseReturnValue StreamReadReturnValueIgnored
    }
}
