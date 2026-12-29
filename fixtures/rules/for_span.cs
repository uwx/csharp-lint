// rules: ForCanBeConvertedToForeach
using System;
namespace F;
public class A
{
    public int M(ReadOnlySpan<int> span)
    {
        int sum = 0;
        for (int i = 0; i < span.Length; i++) //~ ForCanBeConvertedToForeach
        {
            sum += span[i];
        }
        return sum;
    }
}
