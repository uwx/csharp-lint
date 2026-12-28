// rules: SpecifyACultureInStringConversionExplicitly
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
using System.Globalization;
using System.Text;

namespace sus;

public class Cult
{
    public void Run(int i, double d, float f, decimal m, DateTime t, TimeSpan s)
    {
        Console.WriteLine(i.ToString());
        Console.WriteLine(d.ToString()); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(f.ToString()); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(m.ToString()); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(t.ToString()); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(s.ToString());
        Console.WriteLine(d.ToString("F2"));
        Console.WriteLine(i.ToString("D2"));
        Console.WriteLine(t.ToString("yyyy"));
        Console.WriteLine(t.ToShortDateString());
        Console.WriteLine(d.ToString(CultureInfo.InvariantCulture));
        Console.WriteLine("a" + d);
        Console.WriteLine("b" + t);
        Console.WriteLine($"c{d}");
        Console.WriteLine(double.Parse("1"));
        Console.WriteLine(int.Parse("1"));
        Console.WriteLine(DateTime.Parse("1"));
        Console.WriteLine(Convert.ToString(d)); //~ SpecifyACultureInStringConversionExplicitly
        Console.WriteLine(string.Format("{0}", d));
        Console.WriteLine(new StringBuilder().Append(d));
        double? n = d; Console.WriteLine(n.ToString());
        DateTimeOffset o = t; Console.WriteLine(o.ToString());
        long l = i; Console.WriteLine(l.ToString());
        Half h = (Half)1; Console.WriteLine(h.ToString());
        DateOnly dt = default; Console.WriteLine(dt.ToString());
        object b = d; Console.WriteLine(b.ToString());
    }
}
