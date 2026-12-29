// rules: Unity.Entities.AspectWrongFieldsType Unity.Entities.InconsistentModifiersForDotsInheritor Unity.Entities.MustBeStructForDotsInheritor
namespace UnityEngine { public class Object { } }
namespace Unity.Entities
{
    public interface IComponentData { }
    public interface IAspect { }
    public interface IJobEntity { }
    public interface ISystem { }
    public struct Entity { }
    public struct RefRW<T> where T : struct, IComponentData { }
    public struct RefRO<T> where T : struct, IComponentData { }
}
namespace Dots
{
    using Unity.Entities;

    public struct Comp : IComponentData { public int V; }
    public class CompClass : IComponentData { }
    public readonly partial struct Asp : IAspect { }
    public readonly partial struct GoodAspect : IAspect { }
    public readonly partial struct BadAspect : IAspect { }
    public partial struct Ent : IJobEntity { }
    public partial struct GoodJob : IJobEntity { }
    public partial struct BadJob : IJobEntity { }
    public partial struct Sys : ISystem { }
    public partial struct GoodSys : ISystem { }
    public partial struct BadSys : ISystem { }
    public readonly partial struct Fields : IAspect
    {
        public Comp A;
        public RefRW<Comp> B;
        public int C;
        public Entity E;
        public CompClass D;
    }
}
