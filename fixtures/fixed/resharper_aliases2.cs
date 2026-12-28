// rules: RedundantUsingDirective.Global TryCastAlwaysSucceeds UseNameOfInsteadOfToString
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
                _ = (string)o;
            }
            _ = nameof(Kind.A);
            _ = Shared.One.ToString();
            if (o is string)
            {
                o = new object();
                _ = o as string;
            }
        }
    }
}
