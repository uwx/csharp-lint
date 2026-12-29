// rules: UselessComparisonToIntegralConstant
using System;

namespace More
{
    public class Comparisons
    {
        public bool Match(byte value, uint count, long total, char c)
        {
            bool a = value == 1000; //~ UselessComparisonToIntegralConstant
            bool b = value != 1000; //~ UselessComparisonToIntegralConstant
            bool c2 = value < 1000; //~ UselessComparisonToIntegralConstant
            bool d = value >= -1; //~ UselessComparisonToIntegralConstant
            bool e = count == -1; //~ UselessComparisonToIntegralConstant
            bool f = total > 9223372036854775807; //~ UselessComparisonToIntegralConstant
            bool g = 1000 == value; //~ UselessComparisonToIntegralConstant
            bool h = c == 70000; //~ UselessComparisonToIntegralConstant
            bool ok = value == 200;
            return a && b && c2 && d && e && f && g && h && ok;
        }
    }
}
