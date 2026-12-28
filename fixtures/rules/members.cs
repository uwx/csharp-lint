// rules: ConvertToAutoProperty ConvertToAutoPropertyWhenPossible ConvertToAutoPropertyWithPrivateSetter UseObjectOrCollectionInitializer ArrangeTrailingCommaInMultilineLists BuiltInTypeReferenceStyleForMemberAccess InvalidXmlDocComment RedundantAssignment SuggestVarOrType_BuiltInTypes
using System;

/// <summary>Colors.</summary>
enum Shade
{
    Dark,
    Light, //~ ArrangeTrailingCommaInMultilineLists
}

class Wraps
{
    private int _plain;
    private int _shared = 3;
    private readonly int _fixed;
    private int _late;
    private int _checked;

    public Wraps(int start) { _fixed = start; }

    public int Plain { get { return _plain; } set { _plain = value; } } //~ ConvertToAutoProperty
    public int Shared { get => _shared; set => _shared = value; } //~ ConvertToAutoPropertyWhenPossible
    public int Fixed => _fixed; //~ ConvertToAutoProperty
    public int Late => _late; //~ ConvertToAutoPropertyWithPrivateSetter
    public int Checked { get => _checked; set { if (value > 0) _checked = value; } }

    public int Sum() => _shared + 1;
    public void Bump() { _late = 4; }
}

class Doc
{
    /// <summary>Adds.</summary>
    /// <param name="a">One.</param>
    /// <param name="c">Nobody.</param> //~ InvalidXmlDocComment
    public int Add(int a, int b) => a + b; //~ InvalidXmlDocComment

    /// <summary>See <see cref="Add"/> and <see cref="Missing"/>.</summary> //~ InvalidXmlDocComment
    public int Max() => Int32.MaxValue; //~ BuiltInTypeReferenceStyleForMemberAccess

    /// <summary>Fine.</summary>
    /// <remarks><para>Nested</para><br/></remarks>
    public int Limit() => int.MaxValue;
}

class Point
{
    public int X, Y;

    static Point Make()
    {
        var p = new Point(); //~ UseObjectOrCollectionInitializer
        p.X = 1;
        p.Y = 2;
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
        bool r = false; //~ RedundantAssignment SuggestVarOrType_BuiltInTypes
        if (c) r = true; else r = c;
        return r;
    }
}
