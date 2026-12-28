// rules: ArrangeModifiersOrder ArrangeTypeModifiers AsyncMethodWithoutAwait PossibleInvalidCastExceptionInForeachLoop PublicConstructorInAbstractClass ReplaceSubstringWithRangeIndexer SpecifyACultureInStringConversionExplicitly UseVerbatimString
using System;
using System.Collections.Generic;
using System.IO;
using System.Threading.Tasks;

namespace P
{
    public abstract class Base
    {
        protected Base() { }
    }

    public struct S
    {
        public readonly override string ToString() => "";
    }

    internal class Helper { }

    public class C
    {
        private async Task M() { }

        public void N(float f, string s)
        {
            _ = f.ToString(System.Globalization.CultureInfo.CurrentCulture);
            _ = s[2..];
            _ = @"\\";
        }

        public void U()
        {
            using (var d = File.OpenRead("x")) { }
        }

        public void F(List<Base> items)
        {
            foreach (Derived item in items)
            {
                _ = item;
            }
        }
    }

    public class Derived : Base { }
}
