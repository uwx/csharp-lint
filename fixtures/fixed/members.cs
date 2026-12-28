// rules: ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToAutoPropertyWithPrivateSetter UseObjectOrCollectionInitializer ArrangeTrailingCommaInMultilineLists BuiltInTypeReferenceStyleForMemberAccess InvalidXmlDocComment RedundantAssignment SuggestVarOrType_BuiltInTypes
using System;

/// <summary>Colors.</summary>
enum Shade
{
    Dark,
    Light
}

class Wraps
{
    private int _checked;

    public Wraps(int start) { Fixed = start; }

    public int Plain { get; set; }
    public int Shared { get; set; } = 3;
    public int Fixed { get; }
    public int Late { get; private set; }
    public int Checked { get => _checked; set { if (value > 0) _checked = value; } }

    public int Sum() => Shared + 1;
    public void Bump() { Late = 4; }
}

class Doc
{
    /// <summary>Adds.</summary>
    /// <param name="a">One.</param>
    /// <param name="c">Nobody.</param>
    public int Add(int a, int b) => a + b;

    /// <summary>See <see cref="Add"/> and <see cref="Missing"/>.</summary>
    public int Max() => int.MaxValue;

    /// <summary>Fine.</summary>
    /// <remarks><para>Nested</para><br/></remarks>
    public int Limit() => int.MaxValue;
}

class Point
{
    public int X, Y;

    static Point Make()
    {
        var p = new Point()
        {
            X = 1,
            Y = 2
        };
        return p;
    }

    static Point MakeDependent()
    {
        var p = new Point();
        p.X = p.Y + 1;
        return p;
    }

    static bool Both(bool c)
    {
        bool r;
        if (c) r = true; else r = c;
        return r;
    }
}
