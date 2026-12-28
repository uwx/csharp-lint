// rules: PrimaryConstructorParameterCaptureDisallowed CA1001 StructuredMessageTemplateProblem ShiftExpressionRightOperandNotEqualRealCount AssignNullToNotNullAttribute
using System;
using System.IO;

namespace More5;

public class Capture(int alpha, int beta, int gamma)
{
    public int Alpha() => _alpha + 1;
    public int Beta() { beta = 2; return beta; }
    public string Gamma() => nameof(gamma);

    public class Inner(int value)
    {
        public int Get() => _value;

        private readonly int _value = value;
    }

    private readonly int _alpha = alpha;
}

public class Owner : IDisposable
{
    private readonly MemoryStream stream = new();
    private readonly MemoryStream other;

    public Owner()
    {
        other = new MemoryStream();
    }

    public void Dispose() { }
}

public class Simple : IDisposable
{
    private readonly MemoryStream stream = new();
    public void Dispose() { }
}

public class Owned : System.IDisposable
{
    private readonly MemoryStream stream = new();
    private readonly MemoryStream late = new();

    public Owned()
    {
        stream = new MemoryStream();
    }

    public void Close() => stream.Dispose();

    public void Dispose() { ((System.IDisposable?)stream)?.Dispose(); ((System.IDisposable?)late)?.Dispose(); }
}

public class OwnedNoDispose : System.IDisposable
{
    private readonly MemoryStream stream = new();

    public void Dispose() { ((System.IDisposable?)stream)?.Dispose(); }
}

public class OwnedStructField : System.IDisposable
{
    private readonly MemoryStream stream = new();

    public void Dispose() { ((System.IDisposable?)stream)?.Dispose(); }
}

public class BaseOwned : Exception
{
    private readonly MemoryStream stream = new();
}

public class BaseOwned2 : IDisposable
{
    private readonly MemoryStream stream = new();
    public void Dispose() { }
}

public static class Logs
{
    private static void Log(string message) { }
    public static void Run()
    {
        Log("ok {name}");
        Log("bad { name");
        Log("bad } name");
        Log("bad {{ok}} }");
    }
}

public static class Shifts
{
    public static int A(int x) => x << 1;
    public static int B(int x) => x >> 8;
    public static long C(long x) => x << 1;
    public static int D(int x) => x << 32;
    public static int E(int x) => x << 3;
}

public static class Nulls
{
    private static void Take(string value) { }
    private static string Get() => "";
    public static void Run(string? maybe, int n)
    {
        Take(null);
        Take(maybe);
        Take(Get());
        Take("x");
        Take(n.ToString());
    }
}
