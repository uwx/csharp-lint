// rules: Unity.ExplicitTagComparison
using System;

namespace UnityEngine
{
    public class Object { }
    public class Component : Object
    {
        public string tag { get; set; } = "";
        public bool CompareTag(string t) => tag == t;
    }
    public class GameObject : Object
    {
        public string tag { get; set; } = "";
        public bool CompareTag(string t) => tag == t;
    }
}

namespace More106
{
    using UnityEngine;

    public static class Tags
    {
        public static void F(GameObject gameObject)
        {
            if (gameObject.CompareTag("Player")) Console.WriteLine(1);
            if (!gameObject.CompareTag("Enemy")) Console.WriteLine(2);
        }
    }
}
