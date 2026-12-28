// rules: StructCanBeMadeReadOnly InvokeAsExtensionMemberFromSameClass UseWithExpressionToCopyRecord UseWithExpressionToCopyStruct CA1820 ObjectCreationAsStatement RedundantExplicitParamsArrayCreation ExtractCommonBranchingCode CS0219 MethodHasAsyncOverload MethodHasAsyncOverloadWithCancellation MergeIntoPattern MergeIntoNegatedPattern MergeSequentialChecks MergeCastWithTypeCheck CanSimplifyDictionaryLookupWithTryGetValue CA1861
using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Threading.Tasks;

namespace FixMerges;

public record Rec(int A, string B);
public record Extra(int A, string B) { public int C { get; set; } }
public struct Pt { public int X; public int Y; }
public struct Fixed { private readonly int _v; public Fixed(int v) { _v = v; } public int Get() => _v; } //~ StructCanBeMadeReadOnly
public class Node2 { public Node2? Next; public int Value; public string? Name; public bool Flag; public int? Maybe; public Animal? Pet; }
public class Animal { public int Age; }
public class Dog : Animal { public void Bark() { } }

public static class Merges
{
    public static int Twice(this int value) => value * 2;
    public static int Plus(this int value, int other) => value + other;
    public static int Calls(int a) => Plus(Twice(a), 3) + Plus(a + 1, Twice(4)); //~ InvokeAsExtensionMemberFromSameClass

    public static bool P1(Node2? n) => n != null && n.Value == 1; //~ MergeIntoPattern
    public static bool P2(Node2? n) => n != null && !n.Flag; //~ MergeIntoPattern
    public static bool P3(Node2? n) => n != null && n.Pet!.Age > 3;
    public static bool P4(Node2? n) => n == null || n.Value != 1; //~ MergeIntoNegatedPattern
    public static bool P5(Node2? n) => n != null && n.Maybe == 1; //~ MergeIntoPattern
    public static bool P6(Node2? n) => n != null && 3 < n.Value; //~ MergeIntoPattern
    public static bool S1(Node2? n) => n != null && n.Next != null; //~ MergeIntoPattern MergeSequentialChecks
    public static bool S2(Node2? n) => n == null || n.Next == null; //~ MergeSequentialChecks
    public static bool S3(bool b, Node2? n) => b && n != null && n.Next != null; //~ MergeIntoPattern MergeSequentialChecks
    public static bool S4(Node2? n) => n != null && n.Next != null && n.Next.Next != null; //~ MergeIntoPattern MergeSequentialChecks

    public static void Cast(object o, object q)
    {
        if (o is Dog) //~ MergeCastWithTypeCheck
        {
            ((Dog)o).Bark();
        }
        if (q is Dog && ((Dog)q).Age > 1) //~ MergeCastWithTypeCheck
        {
            ((Dog)q).Bark();
        }
        if (o is Dog) //~ MergeCastWithTypeCheck
        {
            o = q;
            ((Dog)o).Bark();
        }
    }

    public static void Args()
    {
        One(new[] { 1, 2 }); //~ CA1861 RedundantExplicitParamsArrayCreation
        One(new int[0]); //~ RedundantExplicitParamsArrayCreation
        Many(new object[] { "a", 1 }); //~ CA1861 RedundantExplicitParamsArrayCreation
        Many(new object[] { new object[] { 1 } }); //~ RedundantExplicitParamsArrayCreation
        Many(new object[] { null! }); //~ CA1861 RedundantExplicitParamsArrayCreation
    }

    private static void One(params int[] a) => Console.WriteLine(a.Length);
    private static void Many(params object[] a) => Console.WriteLine(a.Length);

    public static int Common(bool a)
    {
        var sum = 0;
        if (a)
        {
            sum += 2;
            Console.WriteLine(sum); //~ ExtractCommonBranchingCode
        }
        else
        {
            sum += 3;
            Console.WriteLine(sum);
        }
        return sum;
    }

    public static void Unread(bool a)
    {
        int code = 0; //~ CS0219
        if (a)
        {
            code = 1;
        }
        Console.WriteLine();
    }

    public static Rec With1(Rec r) => new Rec(r.A, "x"); //~ UseWithExpressionToCopyRecord
    public static Extra With2(Extra r) => new Extra(r.A, "x"); //~ UseWithExpressionToCopyRecord
    public static Pt With3(Pt p) => new Pt { X = p.X, Y = 4 }; //~ UseWithExpressionToCopyStruct

    public static void Create() { new List<int>(); } //~ ObjectCreationAsStatement

    public static int Look(Dictionary<string, int> m, string a, string b)
    {
        var sum = 0;
        if (m.ContainsKey(a)) { sum += m[a]; } //~ CanSimplifyDictionaryLookupWithTryGetValue
        if (m.ContainsKey(b)) { sum += m[b]; } //~ CanSimplifyDictionaryLookupWithTryGetValue
        return sum;
    }

    public static bool Empty(string s) => s == "" || s.Length != 1 && s != ""; //~ CA1820

    public static async Task<int> Overload(Stream s, byte[] b, TextWriter w, StreamReader r, CancellationToken token)
    {
        s.Flush(); //~ MethodHasAsyncOverloadWithCancellation
        w.Write("x"); //~ MethodHasAsyncOverloadWithCancellation
        var length = r.ReadToEnd().Length; //~ MethodHasAsyncOverloadWithCancellation
        await Task.Delay(1, token);
        return length + s.Read(b, 0, 1); //~ MethodHasAsyncOverloadWithCancellation
    }

    public static bool Has1(string s) => s.IndexOfAny(new char[] { 'a', 'b' }) >= 0; //~ CA1861
    public static bool Has2(string s) => s.IndexOfAny(new char[] { 'c', 'd' }) >= 0; //~ CA1861
}
