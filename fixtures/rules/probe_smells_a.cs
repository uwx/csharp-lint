// rules: AsyncMethodWithoutAwait AsyncVoidMethodWithoutAwait ConvertToUsingDeclaration PossibleInvalidCastExceptionInForeachLoop PublicConstructorInAbstractClass RedundantNullableFlowAttribute ReplaceSubstringWithRangeIndexer UseNameOfInsteadOfToString UseVerbatimString
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Collections;
using System.Diagnostics.CodeAnalysis;

namespace sus2;

public abstract class Abs { public Abs() { } public Abs(int i) { } internal Abs(string s) { } protected Abs(long l) { } } //~ PublicConstructorInAbstractClass
internal abstract class AbsInt { public AbsInt() { } } //~ PublicConstructorInAbstractClass
public class Bs { }
public class Dr : Bs { }
public enum En { A, B = A, C }
[Flags] public enum Fl { X = 1, Y = 2 }

public class P1(int used, int unused, int baseOnly, int inInit) : Pb(baseOnly) { private readonly int _x = inInit; public int M() => used + _x; }
public class Pb(int b) { public int B => b; }
public struct Ps(int unusedS) { public int Z; }

public class Asy
{
    public async Task A1() { } //~ AsyncMethodWithoutAwait
    public async Task<int> A2() { return 1; } //~ AsyncMethodWithoutAwait
    public async Task A3() => Console.WriteLine(); //~ AsyncMethodWithoutAwait
    public async Task A4() { throw new NotImplementedException(); } //~ AsyncMethodWithoutAwait
    public async Task A5() { await using var s = new MemoryStream(); }
    public async Task A6(IAsyncEnumerable<int> e) { await foreach (var x in e) Console.WriteLine(x); }
    public async void A7() { } //~ AsyncVoidMethodWithoutAwait
    public async Task A8() { Func<Task> f = async () => await Task.Delay(1); f(); } //~ AsyncMethodWithoutAwait
    public void A9() { Func<Task> f = async () => { }; f(); } //~ AsyncMethodWithoutAwait
    public async IAsyncEnumerable<int> A10() { yield return 1; } //~ AsyncMethodWithoutAwait
    public async Task A11() { async Task L() { } await L(); } //~ AsyncMethodWithoutAwait
    public virtual async Task A12() { } //~ AsyncMethodWithoutAwait
    public async Task A13() { using (var s = new MemoryStream()) { } } //~ AsyncMethodWithoutAwait
}

public class Usi
{
    public void U1() { using (var s = new MemoryStream()) { s.Flush(); } } //~ ConvertToUsingDeclaration
    public void U2() { using (var s = new MemoryStream()) { s.Flush(); } Console.WriteLine(); }
    public void U3() { using (new MemoryStream()) { Console.WriteLine(); } }
    public void U4() { using (var s = new MemoryStream()) s.Flush(); } //~ ConvertToUsingDeclaration
    public void U5(bool b) { if (b) { using (var s = new MemoryStream()) { s.Flush(); } } } //~ ConvertToUsingDeclaration
    public void U6() { using (var s = new MemoryStream()) using (var t = new MemoryStream()) { s.Flush(); t.Flush(); } } //~ ConvertToUsingDeclaration
    public int U7() { using (var s = new MemoryStream()) { return s.ReadByte(); } } //~ ConvertToUsingDeclaration
    public void U8() { try { using (var s = new MemoryStream()) { s.Flush(); } } finally { Console.WriteLine(); } } //~ ConvertToUsingDeclaration
    public void U9(int i) { switch (i) { case 1: using (var s = new MemoryStream()) { s.Flush(); } break; } }
    public void U10() { for (;;) { using (var s = new MemoryStream()) { s.Flush(); } } } //~ ConvertToUsingDeclaration
}

public class Fe
{
    public void F(List<Bs> l, IEnumerable<object> o, ArrayList a, IEnumerable<Dr> d, long[] n, List<ICloneable> i)
    {
        foreach (Dr x1 in l) Console.WriteLine(x1); //~ PossibleInvalidCastExceptionInForeachLoop
        foreach (string x2 in o) Console.WriteLine(x2);
        foreach (string x3 in a) Console.WriteLine(x3);
        foreach (Bs x4 in d) Console.WriteLine(x4);
        foreach (int x5 in n) Console.WriteLine(x5);
        foreach (Dr x6 in i) Console.WriteLine(x6);
    }
}

public class Str
{
    public void S(string s, int n)
    {
        Console.WriteLine(s.Substring(2)); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine(s.Substring(n)); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine(s.Substring(2, 3));
        Console.WriteLine(s.Substring(0, 3)); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine(s.Substring(0, s.Length - 1)); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine(s.Substring(n, 3));
        Console.WriteLine(s.Substring(s.Length - 2)); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine(s.Substring(n + 1).Length); //~ ReplaceSubstringWithRangeIndexer
        Console.WriteLine("\\");
        Console.WriteLine("\\\\"); //~ UseVerbatimString
        Console.WriteLine("a\\b");
        Console.WriteLine("a\\b\\c"); //~ UseVerbatimString
        Console.WriteLine("\"a\"");
        Console.WriteLine("\"\\\\\"");
        Console.WriteLine("a\\b\\c\n");
        Console.WriteLine("a\\b\\c\t");
        Console.WriteLine("C:\\dir\\file.txt"); //~ UseVerbatimString
        Console.WriteLine($"a\\b\\{n}"); //~ UseVerbatimString
    }
}

public class Nfa
{
    public static bool N1([NotNullWhen(true)] out string? r) { r = null; return false; }
    public static bool N2([NotNullWhen(true)] out string r) { r = ""; return false; } //~ RedundantNullableFlowAttribute
    public static bool N3([NotNullWhen(true)] out int r) { r = 1; return false; } //~ RedundantNullableFlowAttribute
    public static bool N4([NotNullWhen(true)] out int? r) { r = 1; return false; }
    public static bool N5<T>([NotNullWhen(true)] out T r) { r = default!; return false; }
    public static bool N6([MaybeNullWhen(false)] out string r) { r = null; return false; }
    public static bool N7([MaybeNullWhen(false)] out int r) { r = 1; return false; } //~ RedundantNullableFlowAttribute
    public static void N8([NotNull] string s) { } //~ RedundantNullableFlowAttribute
    public static void N9([NotNull] int s) { } //~ RedundantNullableFlowAttribute
    public static void N10([AllowNull] string s) { }
    public static void N11([MaybeNull] out string? s) { s = null; } //~ RedundantNullableFlowAttribute
    public static bool N12([NotNullWhen(true)] string s) => false; //~ RedundantNullableFlowAttribute
    [return: NotNull] public static string N13() => ""; //~ RedundantNullableFlowAttribute
    [return: MaybeNull] public static string N14() => null;
}

public class Cas
{
    public void C(object o, Bs b)
    {
        if (o is Dr) { var c1 = o as Dr; Console.WriteLine(c1); }
        if (o is Dr && b != null) { var c2 = o as Dr; Console.WriteLine(c2); }
        if (o is Dr) Console.WriteLine(o as Dr);
        if (!(o is Dr)) return;
        var c4 = o as Dr; Console.WriteLine(c4);
    }
    public void D(Dr d, object o) { var c5 = d as Bs; Console.WriteLine(c5); if (o is Dr) { o = new Bs(); var c6 = o as Dr; Console.WriteLine(c6); } }
    public void E(object o) { var c7 = o is Dr ? o as Dr : null; Console.WriteLine(c7); }
}

public class Nam
{
    public void N(En e)
    {
        Console.WriteLine(En.A.ToString()); //~ UseNameOfInsteadOfToString
        Console.WriteLine(En.C.ToString()); //~ UseNameOfInsteadOfToString
        Console.WriteLine(Fl.X.ToString()); //~ UseNameOfInsteadOfToString
        Console.WriteLine(e.ToString());
        Console.WriteLine(DayOfWeek.Friday.ToString()); //~ UseNameOfInsteadOfToString
        Console.WriteLine(En.C.ToString("G"));
        Console.WriteLine($"{En.C.ToString()}"); //~ UseNameOfInsteadOfToString
        Console.WriteLine($"{En.C}");
    }
}
