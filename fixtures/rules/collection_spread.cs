// rules: UseCollectionExpression
using System.Collections.Concurrent;
using System.Collections.Generic;
namespace F;
public class A
{
    public T[] M<T>(Stack<T> value) { T[] items = value.ToArray(); return items; } //~ UseCollectionExpression
    public T[] N<T>(ConcurrentStack<T> value) { T[] items = value.ToArray(); return items; } //~ UseCollectionExpression
}
