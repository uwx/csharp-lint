// rules: UselessComparisonToIntegralConstant
using System;

namespace More
{
    public class Comparisons
    {
        public bool Match(byte value, uint count, long total, char c)
        {
            bool a = value == 1000;
            bool b = value != 1000;
            bool c2 = value < 1000;
            bool d = value >= -1;
            bool e = count == -1;
            bool f = total > 9223372036854775807;
            bool g = 1000 == value;
            bool h = c == 70000;
            bool ok = value == 200;
            return a && b && c2 && d && e && f && g && h && ok;
        }
    }
}
