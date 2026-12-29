// rules: VariableCanBeNotNullable
#nullable enable
using System;
using System.Collections.Generic;
namespace F;
public class A
{
    public void M<T>(List<T> list) { T? x = list[0]; Console.WriteLine(x); } //~ VariableCanBeNotNullable
    public void N<T>(T item) { T? x = item; Console.WriteLine(x); } //~ VariableCanBeNotNullable
    public void P<T>(T? x) { T? y = x; Console.WriteLine(y); }
    public void Q<T>(T item) where T : class { T? x = item; Console.WriteLine(x); } //~ VariableCanBeNotNullable
    public void R<T>(T item) where T : struct { T? x = item; Console.WriteLine(x); }
    public void S<T>(ArraySegment<T> value) { T? x = value[0]; Console.WriteLine(x); } //~ VariableCanBeNotNullable
}
