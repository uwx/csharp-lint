// rules: ArrangeNamespaceBody CA1002 CA1507 CA1510 CA1805 CA1821 CA1822 CA1829 CA2007 CA2200 CS0078 CS0168 CS0219 CS1717 CS1718 CS4014 CS8019 ConvertNullableToShortForm ConvertToCompoundAssignment ConvertToConstant.Local DoubleNegationOperator EmptyDestructor EmptyRegion EnumUnderlyingTypeIsInt EqualExpressionComparison FieldCanBeMadeReadOnly.Local IDE0005 IDE0054 IDE0100 MemberCanBePrivate.Global NotAccessedVariable.Compiler PossibleIntendedRethrow RedundantBaseConstructorCall RedundantBoolCompare RedundantDefaultMemberInitializer RedundantEmptyObjectCreationArgumentList RedundantEmptyObjectOrCollectionInitializer RedundantJumpStatement RedundantUsingDirective SuggestVarOrType_BuiltInTypes UnusedMember.Global UnusedMethodReturnValue.Global UnusedType.Global UnusedVariable UnusedVariable.Compiler UseCollectionCountProperty UseNameofExpression
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text; //~ CS8019 IDE0005 RedundantUsingDirective
using System.Threading.Tasks;

namespace Probe
{ //~ ArrangeNamespaceBody
    public enum Shade : int { Light, Dark } //~ EnumUnderlyingTypeIsInt UnusedMember.Global UnusedType.Global

    public class Widget //~ UnusedType.Global
    {
        private int _count = 0; //~ CA1805 RedundantDefaultMemberInitializer
        private string _name = null; //~ CA1805 FieldCanBeMadeReadOnly.Local

        public Widget() : base() //~ RedundantBaseConstructorCall
        {
            _count = _count; //~ CS1717
        }

        ~Widget() //~ CA1821 EmptyDestructor
        {
        }

        public Nullable<int> Size { get; set; } //~ ConvertNullableToShortForm UnusedMember.Global

        public int Measure(List<int> items, bool ready, string label) //~ CA1002 MemberCanBePrivate.Global UnusedMethodReturnValue.Global
        {
            int unused; //~ CS0168 UnusedVariable.Compiler
            int constant = 5; //~ CS0219 NotAccessedVariable.Compiler SuggestVarOrType_BuiltInTypes
            var computed = items.Max(); //~ UnusedVariable
            if (ready == true) Console.WriteLine(label); //~ IDE0100 RedundantBoolCompare
            if (!!ready) Console.WriteLine(_name); //~ DoubleNegationOperator
            _count = _count + 1; //~ ConvertToCompoundAssignment IDE0054
            var list = new List<int>() { 1, 2 }; //~ RedundantEmptyObjectCreationArgumentList
            var empty = new List<int> { }; //~ RedundantEmptyObjectOrCollectionInitializer
            if (label == null) throw new ArgumentNullException("label"); //~ CA1507 CA1510 UseNameofExpression
            if (_count == _count) return list.Count() + empty.Count; //~ CA1829 CS1718 EqualExpressionComparison UseCollectionCountProperty
            long big = 10l; //~ CS0078 ConvertToConstant.Local SuggestVarOrType_BuiltInTypes
            return (int)big;
        }

        public void Guard() //~ UnusedMember.Global
        {
            try
            {
                Measure(new List<int>(), true, "x");
            }
            catch (Exception e)
            {
                throw e; //~ CA2200 PossibleIntendedRethrow
            }

            return; //~ RedundantJumpStatement
        }

        public async Task RunAsync() //~ CA1822 UnusedMember.Global
        {
            Task.Delay(1); //~ CS4014
            await Task.Delay(2); //~ CA2007
        }

        #region Nothing //~ EmptyRegion

        #endregion
    }
}
