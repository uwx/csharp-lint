// rules: AsyncIteratorInvocationWithoutAwaitForeach
using System;
using System.Collections.Generic;
using System.Threading.Tasks;

namespace More79;

public class AsyncIt
{
    public async System.Threading.Tasks.Task Print() { await foreach (var _ in ProduceAsync()) { } }
    public async IAsyncEnumerable<int> ProduceAsync()
    {
        await Task.Yield();
        yield return 42;
    }
}
