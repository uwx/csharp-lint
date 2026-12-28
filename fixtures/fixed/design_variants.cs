// rules: CA1021 CA1034 CA1045 CA1051 CA1052 CA1062 CA1822 CA1836 CS0628
using System;
using System.Collections.Concurrent;

namespace Garden.Variants
{
    public class Refs
    {
        public void OnlyOut(out int b) { b = 1; }
        public void OnlyRef(ref int c) { c++; }
        public static void StaticOut(int a, out string b) { b = a.ToString(System.Globalization.CultureInfo.InvariantCulture); }
        public int Sizes(ReadOnlySpan<char> span, ConcurrentQueue<int> queue, ReadOnlyMemory<char> memory)
        {
            var hits = 0;
            if (span.Length == 0) hits++;
            if (queue.IsEmpty) hits++;
            if (!queue.IsEmpty) hits++;
            if (memory.Length != 0) hits++;
            return hits;
        }
    }
    public sealed class Closed { protected int Field; protected void Method() { Field++; } protected int Property { get; set; } }
    public class OnlyNested { public class Inside { public int A { get; set; } } }
    public class OnlyConst { public const int A = 1; }
    public class Nothing { }
}
