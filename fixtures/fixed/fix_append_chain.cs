// rules: AppendToCollectionExpression SYSLIB1045
using System.Collections.Generic;
using System.Text.RegularExpressions;

public partial class Chains
{
    public List<int> All(int[] more)
    {
        List<int> list = [1, 2];
        return list;
    }

    public List<int> Many(int[] more)
    {
        List<int> list = [1, ..more, 2, 3];
        list.Add(list.Count);
        return list;
    }

    public List<int> Commented()
    {
        List<int> list = [1];
        // The second one stays.
        list.Add(2);
        return list;
    }

    public partial class Inner
    {
        public bool A(string s) => GeneratedPattern().IsMatch(s);
        public bool B(string s) => GeneratedPattern1().IsMatch(s);

        [GeneratedRegex("a")]
        private static partial Regex GeneratedPattern();

        [GeneratedRegex("b")]
        private static partial Regex GeneratedPattern1();
    }

    public bool C(string s) => GeneratedPattern2().IsMatch(s);

    [GeneratedRegex("c")]
    private static partial Regex GeneratedPattern2();
}
