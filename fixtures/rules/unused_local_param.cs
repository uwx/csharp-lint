// rules: UnusedLocalFunctionParameter
using System;

namespace More
{
    public class Locals
    {
        public int M(int x)
        {
            int Used(int y, int unused) => y + 1; //~ UnusedLocalFunctionParameter
            int UsedBoth(int y, int z) => y + z;
            return Used(x, 0) + UsedBoth(x, 1);
        }
    }
}
