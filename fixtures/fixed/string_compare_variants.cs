// rules: StringCompareIsCultureSpecific.4 StringCompareIsCultureSpecific.5 StringCompareIsCultureSpecific.6
using System;

namespace More
{
    public class A
    {
        public bool F(string a, string b)
        {
            return string.Compare(a, 0, b, 0, 1, StringComparison.Ordinal) == 0
                || string.Compare(a, 0, b, 0, 1, StringComparison.Ordinal) == 0
                || string.Compare(a, 0, b, 0, 1, StringComparison.OrdinalIgnoreCase) == 0;
        }
    }
}
