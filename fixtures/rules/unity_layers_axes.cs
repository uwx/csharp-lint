// rules: Unity.UnknownLayer Unity.UnknownInputAxes
using System;
using UnityEngine;

namespace UnityEngine
{
    public static class LayerMask
    {
        public static int NameToLayer(string name) => 0;
    }
    public static class Input
    {
        public static float GetAxis(string axis) => 0;
        public static bool GetButtonDown(string axis) => false;
    }
}

namespace More
{
    public class Use
    {
        public void F()
        {
            LayerMask.NameToLayer("Boss"); //~ Unity.UnknownLayer
            LayerMask.NameToLayer("MissingLayer"); //~ Unity.UnknownLayer
            Input.GetAxis("Fire1");
            Input.GetAxis("MissingAxis"); //~ Unity.UnknownInputAxes
            Input.GetButtonDown("Jump");
        }
    }
}
