// rules: CollectionNeverUpdated.Global CollectionNeverUpdated.Local
#nullable enable
using System; using System.Collections.Generic; using System.IO; using System.Linq; using System.Threading; using System.Threading.Tasks;
namespace sus;

public class Cols
{
    private readonly List<int> _readOnlyNew = new(); //~ CollectionNeverUpdated.Local
    private readonly List<int> _exprInit = []; //~ CollectionNeverUpdated.Local
    private readonly List<int> _filled = [1, 2];
    private List<int>? _unassigned; //~ CollectionNeverUpdated.Local
    private readonly Dictionary<string, int> _dict = new(); //~ CollectionNeverUpdated.Local
    private readonly List<int> _added = new();
    private readonly List<int> _passed = new();
    private readonly HashSet<int> _assignedElsewhere = new(); //~ CollectionNeverUpdated.Local
    private readonly int[] _array = new int[3];
    private readonly Queue<int> _queue = new(); //~ CollectionNeverUpdated.Local
    public List<int> PubNew { get; } = new(); //~ CollectionNeverUpdated.Global
    public List<int> PubSet { get; set; } = []; //~ CollectionNeverUpdated.Global
    public List<int>? PubNull { get; set; } //~ CollectionNeverUpdated.Global
    public List<int> PubField = new(); //~ CollectionNeverUpdated.Global

    private static void Take(List<int> l) => l.Add(1);
    private static List<int> Get() => [1];

    public List<int> Returned() { var l01 = new List<int>(); return l01; }
    public void Run()
    {
        _added.Add(1);
        Take(_passed);
        Console.WriteLine(_readOnlyNew.Count + _exprInit.Count + _filled.Count + (_unassigned?.Count ?? 0) + _dict.Count + _added.Count);
        Console.WriteLine(_passed.Count + _assignedElsewhere.Count + _array.Length + _queue.Count);
        Console.WriteLine(PubNew.Count + PubSet.Count + (PubNull?.Count ?? 0) + PubField.Count);
        foreach (var x in _readOnlyNew) Console.WriteLine(x);
        var l02 = new List<int>(); Console.WriteLine(l02.Count); //~ CollectionNeverUpdated.Local
        var l03 = new List<int> { 1 }; Console.WriteLine(l03.Count);
        var l04 = new List<int>(Get()); Console.WriteLine(l04.Count);
        var l05 = new List<int>(5); Console.WriteLine(l05.Count); //~ CollectionNeverUpdated.Local
        List<int> l06 = []; Console.WriteLine(l06.Count); //~ CollectionNeverUpdated.Local
        var l07 = new Dictionary<int, int>(); if (l07.ContainsKey(1)) Console.WriteLine(l07[1]); //~ CollectionNeverUpdated.Local
        var l08 = new List<int>(); Console.WriteLine(l08);
        var l09 = new List<int>(); foreach (var x in l09) Console.WriteLine(x); //~ CollectionNeverUpdated.Local
        var l10 = new int[3]; Console.WriteLine(l10[0]);
        var l11 = Get(); Console.WriteLine(l11.Count);
        var l12 = new List<int>(); var alias = l12; alias.Add(1);
        var l13 = new List<int>(); l13.ForEach(Console.WriteLine); //~ CollectionNeverUpdated.Local
        var l14 = new Stack<int>(); Console.WriteLine(l14.Peek()); //~ CollectionNeverUpdated.Local
        var l15 = new List<int>(); Console.WriteLine(l15.Any()); //~ CollectionNeverUpdated.Local
        var l16 = new List<int>(); l16 = Get(); Console.WriteLine(l16.Count);
        Console.WriteLine(Returned().Count);
    }
}
