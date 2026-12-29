// rules: IDE0121
using System.Collections.Generic;
using System.Linq;

class LinqCast
{
    IEnumerable<int> A(object[] objects) => objects.OfType<int>();
    IEnumerable<string> B(object[] objects) => objects.OfType<string>();
    IEnumerable<int> C(object[] objects) => objects.Where(a => a is int && true).Cast<int>();
    IEnumerable<int> D(object[] objects) => objects.Where(a => a is not int).Cast<int>();
}
