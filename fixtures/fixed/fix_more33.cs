// rules: StringSpanComparison BaseMemberHasParams AllUnderscoreLocalParameterName NotDisposedResourceIsReturned DuplicatedStatements CA1064
using System;
using System.IO;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class MustDisposeResourceAttribute : Attribute { }
}

namespace More33
{
    using JetBrains.Annotations;

    public class Base
    {
        public virtual void M(params int[] xs) { Console.WriteLine(xs.Length); }
    }

    public class Derived : Base
    {
        public override void M(params int[] xs) { Console.WriteLine(xs.Length); }
    }

    [MustDisposeResource]
    public sealed class Res : IDisposable { public void Dispose() { } }

    public class C
    {
        public bool SpanEq(ReadOnlySpan<char> s, string t) => s.SequenceEqual(t);
        public bool SpanNe(ReadOnlySpan<char> s, string t) => !s.SequenceEqual(t);

        public void UseAll()
        {
            Action<int> f = value => Console.WriteLine(value);
            f(1);
        }

        [MustDisposeResource]
        public Res Open()
        {
            return new Res();
        }

        public void Dup(int n)
        {
            if (n > 0)
            {
                Console.WriteLine(1);
                Console.WriteLine(2);
            }
            Console.WriteLine(3);
        }
    }

    public class HiddenFailure : Exception { }
}
