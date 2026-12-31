// rules: CS8600 CS8601
#nullable enable
using System.Collections.Generic;
using System.Runtime.Serialization;

public class Restored<T>(IEqualityComparer<T> comparer, SerializationInfo info)
{
    private IEqualityComparer<T> _comparer = comparer;

    public void Restore()
    {
        _comparer = (IEqualityComparer<T>)info.GetValue("a", typeof(IEqualityComparer<T>)); //~ CS8600 CS8601
    }

    public IEqualityComparer<T> Comparer => _comparer;
}
