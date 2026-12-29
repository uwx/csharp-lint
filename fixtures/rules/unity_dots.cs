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
    public struct Asp : IAspect { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor
    public readonly partial struct GoodAspect : IAspect { }
    public class BadAspect : IAspect { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor Unity.Entities.MustBeStructForDotsInheritor
    public struct Ent : IJobEntity { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor
    public partial struct GoodJob : IJobEntity { }
    public class BadJob : IJobEntity { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor Unity.Entities.MustBeStructForDotsInheritor
    public struct Sys : ISystem { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor
    public partial struct GoodSys : ISystem { }
    public class BadSys : ISystem { } //~ Unity.Entities.InconsistentModifiersForDotsInheritor Unity.Entities.MustBeStructForDotsInheritor
    public readonly partial struct Fields : IAspect
    {
        public Comp A; //~ Unity.Entities.AspectWrongFieldsType
        public RefRW<Comp> B;
        public int C;
        public Entity E;
        public CompClass D;
    }
}
