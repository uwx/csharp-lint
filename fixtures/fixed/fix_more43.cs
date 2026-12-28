// rules: ImmutableArrayWithCollectionInitializer
using System.Collections.Immutable;

namespace More43;

public static class Arrays
{
    public static void Run()
    {
        var a = System.Collections.Immutable.ImmutableArray.Create(1);
        ImmutableArray<int> b = System.Collections.Immutable.ImmutableArray.Create(2, 3);
        ImmutableArray<int> c = new();
        System.Console.WriteLine($"{a}{b}{c}");
    }
}
