// rules: Unity.UnknownTag
using System;
using UnityEngine;

namespace UnityEngine
{
    public class Component
    {
        public string tag { get; set; } = "";
        public bool CompareTag(string tag) => true;
    }
    public class GameObject
    {
        public static GameObject FindWithTag(string tag) => new GameObject();
    }
}

namespace More
{
    public class UseTag : Component
    {
        public void F()
        {
            if (CompareTag("Boss")) { }
            if (CompareTag("Missing")) { } //~ Unity.UnknownTag
            if (tag == "Boss") { }
            if (tag == "Nope") { } //~ Unity.UnknownTag
            GameObject.FindWithTag("Other"); //~ Unity.UnknownTag
        }
    }
}
