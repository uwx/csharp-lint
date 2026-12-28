// rules: CA1021 CA1034 CA1045 CA1051 CA1052 CA1062 CA1822 CA1836 CS0628
using System;
using System.Collections.Concurrent;

namespace Garden.Variants
{
    public class Refs
    {
        public void OnlyOut(out int b) { b = 1; } //~ CA1021 CA1822
        public void OnlyRef(ref int c) { c++; } //~ CA1045 CA1822
        public static void StaticOut(int a, out string b) { b = a.ToString(System.Globalization.CultureInfo.InvariantCulture); } //~ CA1021
        public int Sizes(ReadOnlySpan<char> span, ConcurrentQueue<int> queue, ReadOnlyMemory<char> memory) //~ CA1822
        {
            var hits = 0;
            if (span.Length == 0) hits++;
            if (queue.Count == 0) hits++; //~ CA1062 CA1836
            if (queue.Count > 0) hits++; //~ CA1836
            if (memory.Length != 0) hits++;
            return hits;
        }
    }
    public sealed class Closed { protected int Field; protected void Method() { Field++; } protected int Property { get; set; } } //~ CA1051 CS0628
    public class OnlyNested { public class Inside { public int A { get; set; } } } //~ CA1034 CA1052
    public class OnlyConst { public const int A = 1; } //~ CA1052
    public class Nothing { }
}
