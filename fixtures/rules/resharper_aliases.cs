// rules: ArrangeModifiersOrder ArrangeTypeModifiers AsyncMethodWithoutAwait PossibleInvalidCastExceptionInForeachLoop PublicConstructorInAbstractClass ReplaceSubstringWithRangeIndexer SpecifyACultureInStringConversionExplicitly UseVerbatimString
using System;
using System.Collections.Generic;
using System.IO;
using System.Threading.Tasks;

namespace P
{
    public abstract class Base
    {
        public Base() { } //~ PublicConstructorInAbstractClass
    }

    public struct S
    {
        public override readonly string ToString() => ""; //~ ArrangeModifiersOrder
    }

    class Helper { } //~ ArrangeTypeModifiers

    public class C
    {
        private async Task M() { } //~ AsyncMethodWithoutAwait

        public void N(float f, string s)
        {
            _ = f.ToString(); //~ SpecifyACultureInStringConversionExplicitly
            _ = s.Substring(2); //~ ReplaceSubstringWithRangeIndexer
            _ = "\\\\"; //~ UseVerbatimString
        }

        public void U()
        {
            using (var d = File.OpenRead("x")) { }
        }

        public void F(List<Base> items)
        {
            foreach (Derived item in items) //~ PossibleInvalidCastExceptionInForeachLoop
            {
                _ = item;
            }
        }
    }

    public class Derived : Base { }
}
