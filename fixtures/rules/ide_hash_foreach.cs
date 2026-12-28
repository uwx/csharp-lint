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

        public override int GetHashCode() //~ IDE0070
        {
            var hashCode = 339610899;
            hashCode = hashCode * -1521134295 + _field.GetHashCode();
            hashCode = hashCode * -1521134295 + _writtenOnce.GetHashCode();
            return hashCode;
        }

        public void Walk(List<Base> items)
        {
            foreach (Derived item in items) //~ IDE0220
            {
                _ = item;
            }
        }
    }
}
