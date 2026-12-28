// rules: ImmutableArrayWithCollectionInitializer
using System.Collections.Immutable;

namespace More43;

public static class Arrays
{
    public static void Run()
    {
        var a = new ImmutableArray<int> { 1 }; //~ ImmutableArrayWithCollectionInitializer
        ImmutableArray<int> b = new() { 2, 3 }; //~ ImmutableArrayWithCollectionInitializer
        ImmutableArray<int> c = new();
        System.Console.WriteLine($"{a}{b}{c}");
    }
}
