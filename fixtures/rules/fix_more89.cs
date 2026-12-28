// rules: Unity.PerformanceCriticalCodeCameraMain
using System;

namespace UnityEngine
{
    public class Object { }
    public class Component : Object { }
    public class Behaviour : Component { }
    public class MonoBehaviour : Behaviour { }
    public class Camera : Behaviour
    {
        public static Camera main { get; } = new Camera();
    }
}

namespace More89
{
    using UnityEngine;

    public class Player : MonoBehaviour
    {
        public void Update()
        {
            Console.WriteLine(Camera.main); //~ Unity.PerformanceCriticalCodeCameraMain
            Console.WriteLine(Camera.main); //~ Unity.PerformanceCriticalCodeCameraMain
        }
    }
}
