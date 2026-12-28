#nullable enable
using System;
using System.IO;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;

class AsyncVoid24
{
    async void FaultyMethod()
    {
        try { await Task.Delay(100); }
        catch (Exception e)
        {
            Console.WriteLine(e.Message);
            throw;
        }
    }
}

class TryMerge24
{
    void Recover() { }
    void Log() { }
    void DoWork() { }
    public void F()
    {
        try { try { DoWork(); } catch (InvalidOperationException) { Recover(); } } catch (Exception) { Log(); }
    }
}

class Settings24 { public bool Enabled { get; set; } }
class AlwaysMatch24
{
    void Apply() { }
    public void F(object? obj)
    {
        if (obj is Settings24 { Enabled: { } }) { Apply(); }
    }
}

class Relational24
{
    public void F(int x)
    {
        if (x is (<= 10)) { }
    }
}

class While24
{
    public void F(int count)
    {
        while (true) { if (count > 0) { do { count--; } while (count > 0); } }
    }
}

class LoopVar24
{
    static object? NextObject() => null;
    public void F()
    {
        object? o;
        while ((o = NextObject()) != null) { Console.WriteLine(o); }
    }
}

unsafe struct FixedBuf24
{
    public fixed byte Buffer[4];
    public void G()
    {
        fixed (byte* ptr = Buffer) { Console.WriteLine(ptr[0] + ptr[1] + ptr[2] + ptr[3]); }
    }
}

class CallerArg24
{
    void Write(int num, [CallerArgumentExpression("num")] string str = "") => Console.WriteLine(str);
    void Test(int a, int b) => Write(a + b, "a + b");
}

class Volatile24
{
    private volatile int _value;
    void Update(ref int x) { x++; }
    public void Test() { Update(ref _value); }
}

class Base24
{
    public Base24(int n) : this("") { }
    public Base24(string s) { }
}

class Disposable24 : IDisposable
{
    public void Dispose() { }
    public void Handle(Disposable24 d) { }
    public void Test1()
    {
        using (var d = new Disposable24()) { d.Dispose(); }
    }
    public void Test2()
    {
        using (var d = new Disposable24()) { Handle(d); }
    }
}

class ReturnTask24
{
    async Task<string> ReadAsync(string path)
    {
        using var reader = File.OpenText(path);
        return await reader.ReadToEndAsync();
    }
}

class Useless24
{
    public bool IsMatch(byte value) => value == 1000;
}

class TypePattern24
{
    void Handle(object o) { }
    public void F(object value)
    {
        switch (value)
        {
            case object _: Handle(value); break;
        }
    }
}
