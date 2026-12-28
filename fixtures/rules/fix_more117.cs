// rules: UseSymbolAlias
using System;
using IntList = System.Collections.Generic.List<int>;

namespace More117;

public class UseAlias
{
    private readonly System.Collections.Generic.List<int> _items = new IntList(); //~ UseSymbolAlias
    public void Add(System.Collections.Generic.List<int> other) => _items.AddRange(other); //~ UseSymbolAlias
}
