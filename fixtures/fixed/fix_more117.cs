// rules: UseSymbolAlias
using System;
using IntList = System.Collections.Generic.List<int>;

namespace More117;

public class UseAlias
{
    private readonly IntList _items = new IntList();
    public void Add(IntList other) => _items.AddRange(other);
}
