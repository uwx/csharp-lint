// rules: CA1000 CA1002 CA1008 CA1012 CA1018 CA1021 CA1028 CA1031 CA1032 CA1034 CA1040 CA1041 CA1044 CA1045 CA1050 CA1051 CA1052 CA1062 CA1064 CA1068 CA1069 CA1070 CA1307 CA1310 CA1401 CA1510 CA1707 CA1710 CA1711 CA1715 CA1813 CA1814 CA1819 CA1822 CA1827 CA1834 CA1841 CA1847 CA1852 CA1858 CA1860 CA2007 CA2201 CA2211 CA2219 CA2227 CA2242 CA2245 CA5350 CA5351 CA5394 CS0628
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

public class Loose { public int Id { get; set; } }

namespace Garden
{
    public abstract class Plant { protected Plant() { } public abstract int Grow(); }
    [AttributeUsage(AttributeTargets.All)]
    public sealed class Label : Attribute { }
    public interface Marker { }
    public class Tools { public static int Dig() => 1; }
    internal sealed class HiddenFailure : Exception { }
    public class Trouble : Exception { }
    public class SoilAttribute { public int Depth { get; set; } }
    public enum Season { None = 0, Spring = 1, Summer = 2, Warm = 2 }
    [Flags] public enum Traits { Empty = 0, Tall = 1, Green = 2 }
    public delegate void WaterDelegate();
    public class Outer { public class Inner { public int A { get; set; } } }
    public sealed class Pot { protected int Size() => 3; protected int Depth { get; set; } }
    public class Box<Item> { public static int Count() => 0; public static int Total { get; set; } }

    public class Bed
    {
        public int width;
        public static int Shared;
        public event EventHandler? Watered;
        public int[] Rows { get; set; } = Array.Empty<int>();
        public List<int> Seeds { get; set; } = new();
        public int Secret { set { width = value; } }
        [Obsolete] public void Old() { }
        public void Snake_Case() { }
        public void Split(int a, out int b, ref int c) { b = a + c; }
        public bool TryFind(int a, out int b) { b = a; return true; }
        public Task Run(CancellationToken token, int count) => Task.Delay(count, token);
        [DllImport("garden")] public static extern int plant_seed();

        public async Task<int> Work(List<int> items, Dictionary<int, string> map, IEnumerable<int> stream, string text, object tag)
        {
            ArgumentNullException.ThrowIfNull(tag);
            var builder = new StringBuilder();
            builder.Append('x').Append("xy");
            var hits = 0;
            if (map.ContainsKey(3)) hits++;
            if (text.Contains('z')) hits++;
            if (items.Count != 0) hits++;
            if (items.Count == 0) hits++;
            if (stream.Any()) hits++;
            if (!stream.Any(i => i > 2)) hits++;
            if (text.StartsWith("ab")) hits++;
            double ratio = hits;
            if (double.IsNaN(ratio)) hits++;
            await Task.Delay(1).ConfigureAwait(false);
            try { hits++; } catch (Exception) { hits--; } finally { if (hits > 99) throw new InvalidOperationException(); }
            try { hits++; } catch (Exception) { throw; }
            using var weak = SHA1.Create();
            using var broken = MD5.Create();
            var random = new Random();
            hits += random.Next(4);
            var grid = new int[2, 3];
            Rows = Rows;
            ReadOnlySpan<char> span = text;
            if (span.Length == 0) hits++;
            if (hits > 100) throw new Exception("bad");
            return hits + grid.Length;
        }
    }
}
