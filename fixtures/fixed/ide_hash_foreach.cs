// rules: IDE0070 IDE0220
using System.Collections.Generic;

namespace P
{
    public class Base { }
    public class Derived : Base { }

    public class C
    {
        private readonly int _field;
        private readonly int _writtenOnce;

        public override int GetHashCode()
        {
            return System.HashCode.Combine(_field, _writtenOnce);
        }

        public void Walk(List<Base> items)
        {
            foreach (Derived item in items)
            {
                _ = item;
            }
        }
    }
}
