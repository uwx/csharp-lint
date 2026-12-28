// rules: Unity.IncorrectMethodSignature
using System;

namespace UnityEngine
{
    public class Object { }
    public class Component : Object { }
    public class Behaviour : Component { }
    public class MonoBehaviour : Behaviour { }
}

namespace More52
{
    using UnityEngine;

    public class Ev : MonoBehaviour
    {
        void OnEnable()
        {
            Console.WriteLine();
        }

        void OnDisable(int a)
        {
            Console.WriteLine(a);
        }
    }
}
