// rules: CS0278
using System.Collections;
using System.Collections.Generic;
using System.Threading.Tasks;

public class Plain { }
public static class Ext1 { public static IEnumerator GetEnumerator(this Plain p) => null!; }
public static class Ext2 { public static IEnumerator GetEnumerator(this Plain p) => null!; }

public class AsyncOverloads
{
    public IAsyncEnumerator<int> GetAsyncEnumerator(int x = 0) => null!;
    public IAsyncEnumerator<int> GetAsyncEnumerator(long x = 0) => null!;
}

public class Use
{
    public void Sync()
    {
        foreach (var x in new Plain()) { } //~ CS0278
    }

    public async Task Async()
    {
        await foreach (var x in new AsyncOverloads()) { } //~ CS0278
    }
}
