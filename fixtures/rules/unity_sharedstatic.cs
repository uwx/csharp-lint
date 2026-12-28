// rules: Unity.SharedStaticUnmanagedType
using System;
using Unity.Burst;

namespace Unity.Burst
{
    public class SharedStatic<T>
    {
        public static SharedStatic<T> GetOrCreate<U>() => new SharedStatic<T>();
    }
}

namespace More
{
    public struct Managed
    {
        public int Count;
        public object Tag;
    }

    public struct Unmanaged
    {
        public int Count;
        public double Tag;
    }

    public class Example
    {
        private void Create()
        {
            var a = SharedStatic<Managed>.GetOrCreate<int>(); //~ Unity.SharedStaticUnmanagedType
            var b = SharedStatic<Unmanaged>.GetOrCreate<int>();
        }
    }
}
