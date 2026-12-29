// rules: LoopCanBeConvertedToQuery
using System.Collections.Concurrent;
namespace F;
public class A
{
    public int M(ConcurrentDictionary<int, int> d)
    {
        int dropped = 0;
        foreach (var entry in d) //~ LoopCanBeConvertedToQuery
        {
            if (entry.Value > 0 && d.TryRemove(entry.Key, out _))
                dropped++;
        }
        return dropped;
    }
}
