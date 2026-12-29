// rules: IDE0121
using System.Collections.Generic;
using System.Linq;

class LinqCast
{
    IEnumerable<int> A(object[] objects) => objects.Where(a => a is int).Cast<int>(); //~ IDE0121
    IEnumerable<string> B(object[] objects) => objects.Where(x => x is string).Select(x => (string)x); //~ IDE0121
    IEnumerable<int> C(object[] objects) => objects.Where(a => a is int && true).Cast<int>();
    IEnumerable<int> D(object[] objects) => objects.Where(a => a is not int).Cast<int>();
}
