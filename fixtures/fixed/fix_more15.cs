// rules: RequiredBaseTypesIsNotInherited
using System;
using System.Threading.Tasks;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.Class | AttributeTargets.Interface, AllowMultiple = true)]
    public sealed class BaseTypeRequiredAttribute : Attribute { public BaseTypeRequiredAttribute(Type type) { } }
    public sealed class ClosesAttribute : Attribute { }
    public sealed class AsyncClosesAttribute : Attribute { }
}

namespace More15
{
    using JetBrains.Annotations;

    [BaseTypeRequired(typeof(IDisposable))] public sealed class ClosesAttribute : Attribute { }
    [BaseTypeRequired(typeof(IAsyncDisposable))] public sealed class AsyncClosesAttribute : Attribute { }

    [Closes] public class Leaks : IDisposable
    {
        public void Dispose() { }
    }
    [Closes] public class Tidy : IDisposable { public void Dispose() { } }
    [Closes] public class HasDispose : IDisposable { public void Dispose() { } }
    [Closes] public struct StructLeaks : IDisposable
    {
        public void Dispose() { }
    }
    [AsyncCloses] public class AsyncLeaks : IAsyncDisposable
    {
        public System.Threading.Tasks.ValueTask DisposeAsync() => default;
    }
    [AsyncCloses] public class AsyncHas : IAsyncDisposable { public ValueTask DisposeAsync() => default; }
}
