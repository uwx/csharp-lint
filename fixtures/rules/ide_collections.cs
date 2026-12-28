// rules: IDE0303 IDE0305 IDE0306
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Linq;

namespace P
{
    public class C
    {
        private readonly int[] _source = [1, 2];

        public ImmutableArray<int> Values => ImmutableArray.Create(1, 2); //~ IDE0303

        public int[] Copy() => _source.ToArray(); //~ IDE0305

        public List<int> List() => new List<int>(_source); //~ IDE0306

        public List<int> Empty() => new List<int>();
    }
}
