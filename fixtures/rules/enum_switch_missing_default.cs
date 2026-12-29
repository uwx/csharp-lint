// rules: SwitchStatementForEnumMissesDefaultSection
using System;

namespace More
{
    public enum Kind { A, B, C }

    public class Switches
    {
        public int M(Kind kind)
        {
            switch (kind) //~ SwitchStatementForEnumMissesDefaultSection
            {
                case Kind.A: return 1;
                case Kind.B: return 2;
                case Kind.C: return 3;
            }
            switch (kind)
            {
                case Kind.A: return 1;
                default: return 0;
            }
            return 0;
        }
    }
}
