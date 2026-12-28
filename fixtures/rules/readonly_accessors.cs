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
    public object? OneMarked { readonly get => _box?.Data; set { _box!.Data = value; } } //~ IDE0251
    public object? NoneMarked { get => _box?.Data; set { _box!.Data = value; } } //~ IDE0251
    public int Writes { get => _n; set => _n = value; } //~ IDE0251
    public void Set(Box b) => _box = b;
}
