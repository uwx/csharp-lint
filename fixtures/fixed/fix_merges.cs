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
public readonly struct Fixed { private readonly int _v; public Fixed(int v) { _v = v; } public int Get() => _v; }
public class Node2 { public Node2? Next; public int Value; public string? Name; public bool Flag; public int? Maybe; public Animal? Pet; }
public class Animal { public int Age; }
public class Dog : Animal { public void Bark() { } }

public static class Merges
{
    public static int Twice(this int value) => value * 2;
    public static int Plus(this int value, int other) => value + other;
    public static int Calls(int a) => a.Twice().Plus(3) + (a + 1).Plus(Twice(4));

    public static bool P1(Node2? n) => n is { Value: 1 };
    public static bool P2(Node2? n) => n is { Flag: false };
    public static bool P3(Node2? n) => n != null && n.Pet!.Age > 3;
    public static bool P4(Node2? n) => n is not { Value: 1 };
    public static bool P5(Node2? n) => n is { Maybe: 1 };
    public static bool P6(Node2? n) => n is { Value: > 3 };
    public static bool S1(Node2? n) => n is { Next: not null };
    public static bool S2(Node2? n) => n?.Next == null;
    public static bool S3(bool b, Node2? n) => b && n is { Next: not null };
    public static bool S4(Node2? n) => n is { Next: not null } && n.Next.Next != null;

    public static void Cast(object o, object q)
    {
        if (o is Dog dog)
        {
            dog.Bark();
        }
        if (q is Dog dog1 && dog1.Age > 1)
        {
            dog1.Bark();
        }
        if (o is Dog)
        {
            o = q;
            ((Dog)o).Bark();
        }
    }

    public static void Args()
    {
        One(1, 2);
        One();
        Many(values);
        Many(new object[] { new object[] { 1 } });
        Many(values1);
    }

    private static void One(params int[] a) => Console.WriteLine(a.Length);
    private static void Many(params object[] a) => Console.WriteLine(a.Length);

    public static int Common(bool a)
    {
        var sum = 0;
        if (a)
        {
            sum += 2;
        }
        else
        {
            sum += 3;
        }
        Console.WriteLine(sum);
        return sum;
    }

    public static void Unread(bool a)
    {
        if (a)
        {
        }
        Console.WriteLine();
    }

    public static Rec With1(Rec r) => r with { B = "x" };
    public static Extra With2(Extra r) => new Extra(r.A, "x");
    public static Pt With3(Pt p) => p with { Y = 4 };

    public static void Create() { _ = new List<int>(); }

    public static int Look(Dictionary<string, int> m, string a, string b)
    {
        var sum = 0;
        if (m.TryGetValue(a, out var value1)) { sum += value1; }
        if (m.TryGetValue(b, out var value2)) { sum += value2; }
        return sum;
    }

    public static bool Empty(string s) => string.IsNullOrEmpty(s) || s.Length != 1 && !string.IsNullOrEmpty(s);

    public static async Task<int> Overload(Stream s, byte[] b, TextWriter w, StreamReader r, CancellationToken token)
    {
        await s.FlushAsync(token);
        await w.WriteAsync("x", token);
        var length = (await r.ReadToEndAsync(token)).Length;
        await Task.Delay(1, token);
        return length + await s.ReadAsync(b, 0, 1, token);
    }

    public static bool Has1(string s) => s.IndexOfAny(values2) >= 0;
    public static bool Has2(string s) => s.IndexOfAny(values3) >= 0;
    private static readonly object[] values = new object[] { "a", 1 };

    private static readonly object[] values1 = new object[] { null! };

    private static readonly char[] values2 = new char[] { 'a', 'b' };

    private static readonly char[] values3 = new char[] { 'c', 'd' };

}
