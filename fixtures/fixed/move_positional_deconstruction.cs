// rules: MoveToExistingPositionalDeconstructionPattern
using System;

namespace More
{
    public class Patterns
    {
        public bool A()
        {
            var t = (width: 0, height: 1, "aa");
            return t is (0, 1, _);
        }

        public bool B((int x, int y) point)
        {
            return point is (0, _);
        }
    }
}
