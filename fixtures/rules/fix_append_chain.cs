// rules: AppendToCollectionExpression SYSLIB1045
using System.Collections.Generic;
using System.Text.RegularExpressions;

public class Chains
{
    public List<int> All(int[] more)
    {
        List<int> list = [1];
        list.Add(2); //~ AppendToCollectionExpression
        return list;
    }

    public List<int> Many(int[] more)
    {
        List<int> list = [];
        list.Add(1); list.AddRange(more); list.AddRange([2, 3]); //~ AppendToCollectionExpression
        list.Add(list.Count);
        return list;
    }

    public List<int> Commented()
    {
        List<int> list = [];
        list.Add(1); //~ AppendToCollectionExpression
        // The second one stays.
        list.Add(2);
        return list;
    }

    public class Inner
    {
        public bool A(string s) => Regex.IsMatch(s, "a"); //~ SYSLIB1045
        public bool B(string s) => Regex.IsMatch(s, "b"); //~ SYSLIB1045
    }

    public bool C(string s) => Regex.IsMatch(s, "c"); //~ SYSLIB1045
}
