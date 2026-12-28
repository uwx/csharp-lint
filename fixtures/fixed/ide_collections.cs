// rules: IDE0303 IDE0305 IDE0306
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Linq;

namespace P
{
    public class C
    {
        private readonly int[] _source = [1, 2];

        public ImmutableArray<int> Values => [1, 2];

        public int[] Copy() => [.. _source];

        public List<int> List() => [.. _source];

        public List<int> Empty() => new List<int>();
    }
}
