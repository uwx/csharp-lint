// rules: Unity.PreferAddressByIdToGraphicsParams Unity.UnknownAnimatorStateName
namespace UnityEngine
{
    public class Object { }
    public class Animator : Object
    {
        public void SetFloat(string name, float v) { }
        public void SetFloat(int id, float v) { }
        public void SetTrigger(string name) { }
        public void SetTrigger(int id) { }
        public void Play(string stateName) { }
        public void Play(int stateNameHash) { }
        public static int StringToHash(string name) => 0;
    }
    public class Shader : Object
    {
        public static void SetGlobalFloat(string name, float v) { }
        public static void SetGlobalFloat(int nameID, float v) { }
        public static int PropertyToID(string name) => 0;
    }
    public class Material : Object
    {
        public void SetColor(string name, Color v) { }
        public void SetColor(int nameID, Color v) { }
        public float GetFloat(string name) => 0;
        public float GetFloat(int nameID) => 0;
        public void SetOverrideTag(string tag, string value) { }
    }
    public struct Color { }
}
namespace Graphics
{
    using UnityEngine;

    public class T
    {
        void F(Animator a, Material m)
        {
            a.SetFloat("x", 1);
            a.SetFloat(Animator.StringToHash("x"), 1);
            a.SetTrigger("t");
            a.SetTrigger(0);
            m.SetColor("_X", default);
            m.SetOverrideTag("a", "b");
            Shader.SetGlobalFloat("_Y", 1);
            Shader.PropertyToID("_Y");
            var f = m.GetFloat("_X");
            a.SetFloat(nameof(T), 1);
            a.Play("Nope");
            a.Play(0);
        }
    }
}
