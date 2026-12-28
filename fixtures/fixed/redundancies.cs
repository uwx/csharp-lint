// rules: ArrangeNamespaceBody CA1002 CA1507 CA1510 CA1805 CA1821 CA1822 CA1829 CA2007 CA2200 CS0078 CS0168 CS0219 CS1717 CS1718 CS4014 CS8019 ConvertNullableToShortForm ConvertToCompoundAssignment ConvertToConstant.Local DoubleNegationOperator EmptyDestructor EmptyRegion EnumUnderlyingTypeIsInt EqualExpressionComparison FieldCanBeMadeReadOnly.Local IDE0005 IDE0054 IDE0100 MemberCanBePrivate.Global NotAccessedVariable.Compiler PossibleIntendedRethrow RedundantBaseConstructorCall RedundantBoolCompare RedundantDefaultMemberInitializer RedundantEmptyObjectCreationArgumentList RedundantEmptyObjectOrCollectionInitializer RedundantJumpStatement RedundantUsingDirective SuggestVarOrType_BuiltInTypes UnusedMember.Global UnusedMethodReturnValue.Global UnusedType.Global UnusedVariable UnusedVariable.Compiler UseCollectionCountProperty UseNameofExpression
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace Probe;
public enum Shade { Light, Dark }

public class Widget
{
    private int _count;
    private readonly string _name = null;

    public Widget()
    {
    }


    public int? Size { get; set; }

    public int Measure(List<int> items, bool ready, string label)
    {
        var computed = items.Max();
        if (ready) Console.WriteLine(label);
        if (ready) Console.WriteLine(_name);
        _count += 1;
        var list = new List<int> { 1, 2 };
        var empty = new List<int>();
        ArgumentNullException.ThrowIfNull(label);
        if (true) return list.Count + empty.Count;
        var big = 10L;
        return (int)big;
    }

    public void Guard()
    {
        try
        {
            Measure(new List<int>(), true, "x");
        }
        catch (Exception)
        {
            throw;
        }

    }

    public async Task RunAsync()
    {
        await Task.Delay(1).ConfigureAwait(false);
        await Task.Delay(2).ConfigureAwait(false);
    }

}
