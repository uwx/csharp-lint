// rules: CA1829 IDE0041 IDE0057 ReplaceSubstringWithRangeIndexer
using System; using System.Collections.Generic; using System.Linq;
public class A
{
    public void M<TS>(TS ts, List<int> l, string s, int? n) where TS : struct
    {
        _ = ReferenceEquals(ts, null);
        l.ToList();
        l.ToArray();
        _ = new List<int[]> { new[] { 1 } };
        s.Substring(1);
        s.Substring(0, 2);
        new List<int>();
        new List<int> { 1 };
        _ = l.ToList();
        _ = Enumerable.Empty<int>();
        _ = Array.Empty<int>();
        Array.Empty<int>();
        string.Concat("a", s);
        string.Format("{0}", s);
        l.Count();
        s.ToString();
        object.Equals(s, null);
        n.GetValueOrDefault();
    }
}
