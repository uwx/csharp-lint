// rules: ForCanBeConvertedToForeach
using System;
namespace F;
public class A
{
    public int M(ReadOnlySpan<int> span)
    {
        int sum = 0;
        foreach (var item in span)
        {
            sum += item;
        }
        return sum;
    }
}
