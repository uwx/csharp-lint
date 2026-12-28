// rules: RedundantUsingDirective.Global TryCastAlwaysSucceeds UseNameOfInsteadOfToString
global using Unused = System.Text.StringBuilder; //~ RedundantUsingDirective.Global
using System.Diagnostics.CodeAnalysis;

namespace P
{
    enum Kind
    {
        A,
    }

    enum Shared
    {
        One = 1,
        Uno = 1,
    }

    class Wrapper { }

    class C
    {
        public static bool Try([NotNullWhen(true)] out Wrapper result)
        {
            result = new Wrapper();
            return true;
        }

        public void M(object o)
        {
            if (o is string)
            {
                _ = o as string; //~ TryCastAlwaysSucceeds
            }
            _ = Kind.A.ToString(); //~ UseNameOfInsteadOfToString
            _ = Shared.One.ToString(); //~ UseNameOfInsteadOfToString
            if (o is string)
            {
                o = new object();
                _ = o as string;
            }
        }
    }
}
