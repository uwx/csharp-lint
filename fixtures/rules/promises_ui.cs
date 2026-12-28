// rules: RedundantConfigureAwait
using System; using System.Collections.Generic; using System.Threading.Tasks;
namespace J5;
public class T
{
    public async Task F(Task t, Task<int> u, ValueTask v, IAsyncEnumerable<int> e, IAsyncDisposable d, bool b)
    {
        await t; await t.ConfigureAwait(false); await t.ConfigureAwait(true); await u.ConfigureAwait(true); await v.ConfigureAwait(true); await foreach (var x in e.ConfigureAwait(true)) { Console.WriteLine(x); } await foreach (var x in e.ConfigureAwait(false)) { Console.WriteLine(x); } //~ RedundantConfigureAwait
        await using (d.ConfigureAwait(true)) { } await using (d.ConfigureAwait(false)) { } await t.ConfigureAwait(b); await t.ConfigureAwait(ConfigureAwaitOptions.ContinueOnCapturedContext); await t.ConfigureAwait(ConfigureAwaitOptions.None); var c = t.ConfigureAwait(true); await c; await using var z = d.ConfigureAwait(true); await t.ConfigureAwait(continueOnCapturedContext: true); //~ RedundantConfigureAwait
    }
}
