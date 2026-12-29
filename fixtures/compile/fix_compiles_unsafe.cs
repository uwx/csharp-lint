// rules: CS9192 IDE0004 IDE0016 IDE0029 IDE0074 IDE0270 IDE0300 ConvertIfStatementToNullCoalescingAssignment ConvertIfStatementToNullCoalescingExpression JoinNullCheckWithUsage MergeConditionalExpression RedundantCast UseCollectionExpression
using System;
using System.Collections.Generic;
using System.Numerics;

namespace FixCompilesUnsafe;

// Pointers have neither `??` nor `??=`.
public sealed unsafe class Views
{
    private int* _view;
    private int* _back;
    private string? _name;

    public int* Color => _view is null ? _back : _view;
    public int* Other => _view is not null ? _view : _back;
    public int* Third => _view == null ? _back : _view;
    public string Name => _name is null ? "" : _name; //~ IDE0029 MergeConditionalExpression

    static int* Create() => null;

    public int* Get()
    {
        if (_view is null)
            _view = Create();
        int* back = _back;
        if (back == null)
            back = Create();
        _back = back;
        return _view;
    }

    public void Set(int* view)
    {
        if (view == null) throw new ArgumentNullException(nameof(view));
        _view = view;
    }
}

// The receiver of a static extension is its first parameter.
public static class VectorExtensions
{
    extension(Vector3)
    {
        public static void Transform(Vector3[] source, ref readonly Matrix4x4 transform, Vector4[] destination)
        {
            for (var i = 0; i < source.Length; i++) destination[i] = Vector4.Transform(source[i], transform);
        }

        public static float Total(ref readonly Vector3 vector) => vector.X + vector.Y;
    }

    public static float Sum(this float start, ref readonly Vector3 vector) => start + vector.X;
}

public static unsafe class Calls
{
    static void Write(void* data, nuint size) { }
    static void Write<T>(ref readonly T data, nuint size) where T : unmanaged { }

    public static void Run(Vector3[] source, Vector4[] destination, byte[] bytes)
    {
        var transform = Matrix4x4.Identity;
        Vector3.Transform(source, ref transform, destination);
        var vector = Vector3.One;
        Vector3.Total(vector); //~ CS9192
        1f.Sum(vector); //~ CS9192
        VectorExtensions.Sum(1f, vector); //~ CS9192
        fixed (byte* pointer = bytes)
            Write(pointer, (nuint)bytes.Length);
        Write(vector, 1); //~ CS9192
    }
}

public static class Cases
{
    // The elements of `object[]` do not say which array is meant.
    public static IEnumerable<object> All()
    {
        yield return (object[])
        [
            (Vector3[])
            [
                new Vector3(1, 2, 3)
            ],
            1
        ];
    }

    public static object Boxed() => (int[])[1, 2];
    public static int[] Typed() => (int[])[1, 2]; //~ IDE0004 RedundantCast
    public static int Count()
    {
        var a = (int[])[1, 2];
        return a.Length;
    }
}
