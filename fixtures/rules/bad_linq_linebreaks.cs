// rules: BadLinqLineBreaks
using System.Linq;
class C
{
    void M(IQueryable<int> q)
    {
        var x = from a in q
                group a by a into g //~ BadLinqLineBreaks
                select g;
    }
}
