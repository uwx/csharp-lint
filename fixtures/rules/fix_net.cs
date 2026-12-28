// rules: CA1835 CA1850 CS8618
using System;
using System.IO;
using System.Security.Cryptography;
using System.Threading.Tasks;

namespace Net;

public class Service
{
    private string name;
    private string other = "";
    private static int count;

    public Service()
    {
        Console.WriteLine();
    }

    public string Name { get; set; }
    public string Fixed { get; } = "";
    public int Number { get; set; }

    public async Task<int> ReadAsync(Stream s, byte[] buffer, int offset, int count, System.Threading.CancellationToken ct)
    {
        await s.WriteAsync(buffer, offset, count, ct); //~ CA1835
        return await s.ReadAsync(buffer, offset, count); //~ CA1835
    }

    public byte[] Hash(byte[] data)
    {
        using var sha = SHA256.Create();
        return sha.ComputeHash(data); //~ CA1850
    }

    public byte[] HashInline(byte[] data) => SHA256.Create().ComputeHash(data);
}
