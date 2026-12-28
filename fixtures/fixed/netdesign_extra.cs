// rules: CA2214 CA2217
using System;

namespace P
{
    [Flags]
    public enum BadFlags : uint
    {
        None = 0,
        A = 1,
        B = 2,
        All = 2147483647,
    }

    [Flags]
    public enum LongSign : long { None = 0, High = long.MinValue }

    [Flags]
    public enum IntSign { None = 0, High = int.MinValue }

    public class Base
    {
        public virtual void Initialize() { }
    }

    public class Derived : Base
    {
        public Derived()
        {
            Initialize();
        }
    }
}
