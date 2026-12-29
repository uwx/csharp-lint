// rules: AddressOfMarshalByRefObject
using System;

namespace More
{
    public class Holder : MarshalByRefObject
    {
        public int Value;
    }

    public class Use
    {
        private static void Update(ref int x) { x++; }
        private static void Read(in int x) { }
        private static void Set(out int x) { x = 0; }

        public void Test(Holder holder)
        {
            Update(ref holder.Value); //~ AddressOfMarshalByRefObject
            Read(in holder.Value); //~ AddressOfMarshalByRefObject
            Set(out holder.Value); //~ AddressOfMarshalByRefObject
            var value = holder.Value;
            Update(ref value);
        }
    }
}
