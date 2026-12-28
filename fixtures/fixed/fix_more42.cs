// rules: PassStringInterpolation
using System;
using System.Text;

namespace More42;

public static class Formats
{
    public static void Run(StringBuilder sb, int n, int m, double x)
    {
        sb.Append($"{(n)}");
        sb.AppendFormat("{1}-{0}", n, m);
        sb.Append($"{(x),5:N2}");
        sb.Append($"a{{b}}{(n)}");
        sb.Append($"a\\b\"c{(n)}");
    }
}
