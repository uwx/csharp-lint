// rules: CA1010 CA1708 CA1806 CA2009 CA2011 CA2015
using System;
using System.Collections;
using System.Collections.Immutable;
using System.Buffers;

namespace P
{
    public sealed class Sealed
    {
        protected int x;
    }

    public class Names
    {
        public int Foo;
        public int foo;
    }

    public class OldList : ICollection, IEnumerable
    {
        public void CopyTo(Array a, int i) { }
        public int Count => 0;
        public bool IsSynchronized => false;
        public object SyncRoot => 1;
        public IEnumerator GetEnumerator() => null;
    }

    public class MemManager : MemoryManager<int>
    {
        public override Span<int> GetSpan() => default;
        public override MemoryHandle Pin(int i) => default;
        public override void Unpin() { }
        protected override void Dispose(bool b) { }
        ~MemManager() { }
    }

    public class Samples
    {
        public void Call(ImmutableArray<int> a, string s)
        {
            a;
            s.Trim();
        }

        public int X { get => 1; set { X = value; } }
    }
}
