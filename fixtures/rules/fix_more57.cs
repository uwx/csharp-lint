// rules: Unity.Entities.NotUpdatedComponentLookup
using System;

namespace Unity.Entities
{
    public interface IComponentData { }
    public interface ISystem { }
    public struct SystemState
    {
        public ComponentLookup<T> GetComponentLookup<T>() where T : struct => default;
    }
    public struct ComponentLookup<T> where T : struct
    {
        public void Update(ref SystemState state) { }
    }
}

namespace More57
{
    using Unity.Entities;

    public struct Comp : IComponentData { public int V; }

    public struct Sys2 : ISystem
    {
        private ComponentLookup<Comp> _l; //~ Unity.Entities.NotUpdatedComponentLookup
        public void OnUpdate(ref SystemState s)
        {
            Console.WriteLine(_l);
        }
    }
}
