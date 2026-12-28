// rules: Unity.ExpectedComponent Unity.ExpectedScriptableObject
using UnityEngine;

namespace UnityEngine
{
    public class Component { }
    public class MonoBehaviour : Component { }
    public class ScriptableObject
    {
        public static object CreateInstance(string name) => new object();
    }
    public class GameObject
    {
        public T AddComponent<T>() where T : Component => default!;
        public Component AddComponent(string name) => new Component();
    }
}

namespace More
{
    public class Plain { }
    public class MyScript : MonoBehaviour { }
    public class MyData : ScriptableObject { }

    public class Use
    {
        public void Start(GameObject go)
        {
            go.AddComponent("Plain"); //~ Unity.ExpectedComponent
            go.AddComponent("MyScript");
            ScriptableObject.CreateInstance("Plain"); //~ Unity.ExpectedScriptableObject
            ScriptableObject.CreateInstance("MyData");
        }
    }
}
