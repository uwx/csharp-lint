// rules: Unity.NoNullCoalescing
using System;

namespace UnityEngine
{
    public class Object { }
    public class Rigidbody : Object { }
}

namespace More51
{
    using UnityEngine;

    public class Coalesce
    {
        private Rigidbody? rb;
        private Rigidbody GetComponent<T>() => new Rigidbody();

        public void A()
        {
            var x = rb ?? GetComponent<Rigidbody>(); //~ Unity.NoNullCoalescing
            Console.WriteLine(x);
        }
    }
}
