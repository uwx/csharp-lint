// rules: IDE0251
#nullable enable
public class Box
{
    public object? Data;
}

public struct Handle
{
    private Box? _box;
    private int _n;
    public readonly object? OneMarked { get => _box?.Data; set { _box!.Data = value; } }
    public readonly object? NoneMarked { get => _box?.Data; set { _box!.Data = value; } }
    public int Writes { readonly get => _n; set => _n = value; }
    public void Set(Box b) => _box = b;
}
