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
            LayerMask.NameToLayer("Boss");
            LayerMask.NameToLayer("MissingLayer");
            Input.GetAxis("Fire1");
            Input.GetAxis("MissingAxis");
            Input.GetButtonDown("Jump");
        }
    }
}
