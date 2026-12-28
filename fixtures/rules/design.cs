// rules: CA1000 CA1002 CA1008 CA1012 CA1018 CA1021 CA1028 CA1031 CA1032 CA1034 CA1040 CA1041 CA1044 CA1045 CA1050 CA1051 CA1052 CA1062 CA1064 CA1068 CA1069 CA1070 CA1307 CA1310 CA1401 CA1510 CA1707 CA1710 CA1711 CA1715 CA1813 CA1814 CA1819 CA1822 CA1827 CA1834 CA1841 CA1847 CA1852 CA1858 CA1860 CA2007 CA2201 CA2211 CA2219 CA2227 CA2242 CA2245 CA5350 CA5351 CA5394 CS0628
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

public class Loose { public int Id { get; set; } } //~ CA1050

namespace Garden
{
    public abstract class Plant { public Plant() { } public abstract int Grow(); } //~ CA1012
    public class Label : Attribute { } //~ CA1018 CA1710 CA1813
    public interface Marker { } //~ CA1040 CA1715
    public class Tools { public static int Dig() => 1; } //~ CA1052
    internal class HiddenFailure : Exception { } //~ CA1032 CA1064 CA1852
    public class Trouble : Exception { } //~ CA1032 CA1710
    public class SoilAttribute { public int Depth { get; set; } } //~ CA1711
    public enum Season : byte { Spring = 1, Summer = 2, Warm = 2 } //~ CA1008 CA1028 CA1069
    [Flags] public enum Traits { Empty = 0, Tall = 1, Green = 2 } //~ CA1008
    public delegate void WaterDelegate(); //~ CA1711
    public class Outer { public class Inner { public int A { get; set; } } } //~ CA1034 CA1052
    public sealed class Pot { protected int Size() => 3; protected int Depth { get; set; } } //~ CA1822 CS0628
    public class Box<Item> { public static int Count() => 0; public static int Total { get; set; } } //~ CA1000 CA1052 CA1715

    public class Bed
    {
        public int width; //~ CA1051
        public static int Shared; //~ CA2211
        public virtual event EventHandler? Watered; //~ CA1070
        public int[] Rows { get; set; } = Array.Empty<int>(); //~ CA1819
        public List<int> Seeds { get; set; } = new(); //~ CA1002 CA2227
        public int Secret { set { width = value; } } //~ CA1044
        [Obsolete] public void Old() { } //~ CA1041
        public void Snake_Case() { } //~ CA1707 CA1822
        public void Split(int a, out int b, ref int c) { b = a + c; } //~ CA1021 CA1045 CA1822
        public bool TryFind(int a, out int b) { b = a; return true; } //~ CA1822
        public Task Run(CancellationToken token, int count) => Task.Delay(count, token); //~ CA1068 CA1822
        [DllImport("garden")] public static extern int plant_seed(); //~ CA1401 CA1707

        public async Task<int> Work(List<int> items, Dictionary<int, string> map, IEnumerable<int> stream, string text, object tag) //~ CA1002
        {
            if (tag == null) throw new ArgumentNullException(nameof(tag)); //~ CA1510
            var builder = new StringBuilder();
            builder.Append("x").Append("xy"); //~ CA1834
            var hits = 0;
            if (map.Keys.Contains(3)) hits++; //~ CA1062 CA1841
            if (text.Contains("z")) hits++; //~ CA1062 CA1307 CA1847
            if (items.Any()) hits++; //~ CA1860
            if (!items.Any()) hits++; //~ CA1860
            if (stream.Count() > 0) hits++; //~ CA1827
            if (stream.Count(i => i > 2) == 0) hits++; //~ CA1827
            if (text.IndexOf("ab") == 0) hits++; //~ CA1310 CA1858
            double ratio = hits;
            if (ratio == double.NaN) hits++; //~ CA2242
            await Task.Delay(1); //~ CA2007
            try { hits++; } catch (Exception) { hits--; } finally { if (hits > 99) throw new InvalidOperationException(); } //~ CA1031 CA2219
            try { hits++; } catch (Exception) { throw; }
            using var weak = SHA1.Create(); //~ CA5350
            using var broken = MD5.Create(); //~ CA5351
            var random = new Random();
            hits += random.Next(4); //~ CA5394
            var grid = new int[2, 3]; //~ CA1814
            Rows = Rows; //~ CA2245
            ReadOnlySpan<char> span = text;
            if (span.Length == 0) hits++;
            if (hits > 100) throw new Exception("bad"); //~ CA2201
            return hits + grid.Length;
        }
    }
}
