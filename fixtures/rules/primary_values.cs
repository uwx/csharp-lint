// rules: ConvertToPrimaryConstructor
using System;
using System.Runtime.CompilerServices;
namespace F;
public class Arrow
{
    private readonly int _a;
    public Arrow() : this(1) { }
    public Arrow(int a) => _a = a; //~ ConvertToPrimaryConstructor
    public int G() => _a;
}
public class Forwards : Arrow
{
    public Forwards(int a) : base(a) { } //~ ConvertToPrimaryConstructor
}
public class Failure : Exception
{
    public Failure(string message) : base(message) { } //~ ConvertToPrimaryConstructor
}
public ref struct Reader
{
    private readonly ReadOnlySpan<byte> _buffer;
    private int _position;
    private object? _state;
    public Reader(ReadOnlySpan<byte> buffer, object? state = null) //~ ConvertToPrimaryConstructor
    {
        _buffer = buffer;
        _position = 0;
        _state = state;
    }
    public int Next() { _state ??= new object(); return _buffer[_position++]; }
}
public class Hinted
{
    private readonly int _a;
    [MethodImpl(MethodImplOptions.AggressiveInlining)]
    public Hinted(int a) { _a = a; } //~ ConvertToPrimaryConstructor
    public int G() => _a;
}
public class Marked
{
    private readonly int _a;
    [Obsolete]
    public Marked(int a) { _a = a; }
    public int G() => _a;
}
public class Unused
{
    private readonly int _a;
    public Unused(int a, int b) { _a = a; }
    public int G() => _a;
}
public class OnlyName
{
    private readonly string _a;
    public OnlyName(int a) { _a = nameof(a); }
    public string G() => _a;
}
public class Initialized
{
    private int _a = 3;
    public Initialized(int a) { _a = a; }
    public int G() => _a++;
}
public class Twice
{
    private int _a;
    public Twice(int a, int b) { _a = a; _a = b; }
    public int G() => _a++;
}
public class Both
{
    public int X { get; }
    public int Y { get; }
    public Both(int x) { X = x; Y = 0; }
    public Both(int x, int y) { X = x; Y = y; } //~ ConvertToPrimaryConstructor
}
public class Computed
{
    public int X { get; }
    public int Y { get; }
    public Computed(int x) { X = x; Y = 0; }
    public Computed(int x, int y) { X = x; Y = y + 1; }
}
public class WithEmpty
{
    public int X { get; }
    public WithEmpty() { }
    public WithEmpty(int x) { X = x; }
}
