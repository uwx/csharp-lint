// rules: CS0626 CS0809
using System;
using System.Runtime.InteropServices;

namespace P
{
    public class Base
    {
        public virtual void Old() { }
    }

    public class Derived : Base
    {
        [Obsolete]
        public override void Old() { } //~ CS0809
    }

    public static class Extern
    {
        [DllImport("x")]
        public static extern void Good();

        public static extern void Bad(); //~ CS0626
    }
}
