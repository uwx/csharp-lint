// rules: AsyncIteratorInvocationWithoutAwaitForeach
using System;
using System.Collections.Generic;
using System.Threading.Tasks;

namespace More79;

public class AsyncIt
{
    public void Print() { ProduceAsync(); } //~ AsyncIteratorInvocationWithoutAwaitForeach
    public async IAsyncEnumerable<int> ProduceAsync()
    {
        await Task.Yield();
        yield return 42;
    }
}
