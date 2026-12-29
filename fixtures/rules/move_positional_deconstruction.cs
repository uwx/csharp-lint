// rules: MoveToExistingPositionalDeconstructionPattern
using System;

namespace More
{
    public class Patterns
    {
        public bool A()
        {
            var t = (width: 0, height: 1, "aa");
            return t is { width: 0, height: 1 }; //~ MoveToExistingPositionalDeconstructionPattern
        }

        public bool B((int x, int y) point)
        {
            return point is (_, _) { x: 0 }; //~ MoveToExistingPositionalDeconstructionPattern
        }
    }
}
