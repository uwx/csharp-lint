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
        public override void M(int[] xs) { Console.WriteLine(xs.Length); } //~ BaseMemberHasParams
    }

    [MustDisposeResource]
    public sealed class Res : IDisposable { public void Dispose() { } }

    public class C
    {
        public bool SpanEq(ReadOnlySpan<char> s, string t) => s == t; //~ StringSpanComparison
        public bool SpanNe(ReadOnlySpan<char> s, string t) => s != t; //~ StringSpanComparison

        public void UseAll()
        {
            Action<int> f = _ => Console.WriteLine(_); //~ AllUnderscoreLocalParameterName
            f(1);
        }

        public Res Open()
        {
            return new Res(); //~ NotDisposedResourceIsReturned
        }

        public void Dup(int n)
        {
            if (n > 0)
            {
                Console.WriteLine(1); //~ DuplicatedStatements
                Console.WriteLine(2);
            }
            Console.WriteLine(1);
            Console.WriteLine(2);
            Console.WriteLine(3);
        }
    }

    internal class HiddenFailure : Exception { } //~ CA1064
}
