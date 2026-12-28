// rules: PassStringInterpolation
using System;
using System.Text;

namespace More42;

public static class Formats
{
    public static void Run(StringBuilder sb, int n, int m, double x)
    {
        sb.AppendFormat("{0}", n); //~ PassStringInterpolation
        sb.AppendFormat("{1}-{0}", n, m);
        sb.AppendFormat("{0,5:N2}", x); //~ PassStringInterpolation
        sb.AppendFormat("a{{b}}{0}", n); //~ PassStringInterpolation
        sb.AppendFormat("a\\b\"c{0}", n); //~ PassStringInterpolation
    }
}
