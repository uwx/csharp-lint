// rules: Unity.PerformanceCriticalCodeNullComparison
using System;

namespace UnityEngine
{
    public class Object
    {
        public static implicit operator bool(Object o) => o != null;
        public static bool operator ==(Object a, Object b) => ReferenceEquals(a, b);
        public static bool operator !=(Object a, Object b) => !ReferenceEquals(a, b);
        public override bool Equals(object o) => base.Equals(o);
        public override int GetHashCode() => base.GetHashCode();
    }
    public class MonoBehaviour : Object { }
}

namespace More97
{
    using UnityEngine;

    public class Player : MonoBehaviour
    {
        public void Update()
        {
            UnityEngine.Object go = new UnityEngine.Object();
            if (go == null) Console.WriteLine(1); //~ Unity.PerformanceCriticalCodeNullComparison
            if (go != null) Console.WriteLine(2); //~ Unity.PerformanceCriticalCodeNullComparison
        }
    }
}
