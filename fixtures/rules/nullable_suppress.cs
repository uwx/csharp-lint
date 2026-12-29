// rules: RedundantSuppressNullableWarningExpression
#nullable enable
using System.Collections.Generic;
namespace F;
public interface I<T> { }
public class A
{
    public void M1<T>(IList<T> values) where T : I<T> { T v = values[0]!; } //~ RedundantSuppressNullableWarningExpression
    public void M2<T>(IList<T> values) where T : notnull { T v = values[0]!; } //~ RedundantSuppressNullableWarningExpression
    public void M3<T>(IList<T> values) where T : class { T v = values[0]!; } //~ RedundantSuppressNullableWarningExpression
    public void M4<T>(IList<T> values) where T : struct { T v = values[0]!; } //~ RedundantSuppressNullableWarningExpression
    public void M5<T>(IList<T> values) { T v = values[0]!; }
    public void P<T>(T? x) { T y = x!; }
    public void Q<T>(T x) { T y = x!; }
}
