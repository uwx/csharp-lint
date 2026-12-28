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
        static void OnEnable() //~ Unity.IncorrectMethodSignature
        {
            Console.WriteLine();
        }

        void OnDisable(int a) //~ Unity.IncorrectMethodSignature
        {
            Console.WriteLine(a);
        }
    }
}
