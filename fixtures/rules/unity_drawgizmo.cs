// rules: Unity.ParameterNotDerivedFromComponent
using System;
using UnityEngine;
using UnityEditor;

namespace UnityEngine
{
    public class Component { }
    public class Transform : Component { }
    public class GameObject { }
}

namespace UnityEditor
{
    public class DrawGizmoAttribute : Attribute { }
}

namespace More
{
    public class Gizmos
    {
        [DrawGizmo]
        public static void DrawForObject(GameObject target, int type) { } //~ Unity.ParameterNotDerivedFromComponent

        [DrawGizmo]
        public static void DrawForTransform(Transform target, int type) { }
    }
}
