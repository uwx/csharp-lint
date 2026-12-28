// rules: Unity.RedundantAttributeOnTarget
using System;
using UnityEngine;
using UnityEditor;

namespace UnityEngine
{
    public class SerializeField : Attribute { }
    public class HideInInspector : Attribute { }
    public class RangeAttribute : Attribute { public RangeAttribute(float min, float max) { } }
    public class ContextMenu : Attribute { public ContextMenu(string name) { } }
    public class ExecuteInEditMode : Attribute { }
}

namespace UnityEditor
{
    public class CustomEditor : Attribute { public CustomEditor(Type type) { } }
}

namespace More
{
    [ExecuteInEditMode]
    public class A
    {
        [SerializeField]
        private int _ok;

        public int Bad { get; set; }

        public void BadMethod() { }

        [ContextMenu("Run")]
        public void Run() { }

        public int BadRange { get; set { } }
    }
}
