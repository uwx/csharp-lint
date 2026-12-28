// rules: NotDisposedResource
using System;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class MustDisposeResourceAttribute : Attribute { }
}

namespace More40
{
    using JetBrains.Annotations;

    [MustDisposeResource]
    public sealed class Res : IDisposable
    {
        public void Dispose() { }
    }

    public static class Uses
    {
        public static void Leak()
        {
            var resource = new Res(); //~ NotDisposedResource
            Console.WriteLine(resource);
        }

        public static void Tidy()
        {
            var resource = new Res();
            resource.Dispose();
        }

        public static Res Return()
        {
            var resource = new Res();
            return resource;
        }
    }
}
