// rules: Unity.BurstLocalStringVariableDeclaration NotResolvedInText
using System.Runtime.CompilerServices;

namespace JetBrains.Annotations
{
    public sealed class MustDisposeResourceAttribute : System.Attribute { }
}

namespace More45
{
    public static class St
    {
        public const string Cs = "a";
    }

    public class Burst
    {
        [System.Runtime.CompilerServices.CompilerGenerated]
        public void Execute()
        {
            var s = St.Cs;
            var l = St.Cs.Length;
            System.Console.WriteLine(s + l);
        }
    }

    public static class Calls
    {
        public static void I([CallerArgumentExpression("zz")] string a = "") { } //~ NotResolvedInText
        public static void J([CallerArgumentExpression("a")] string a = "") { }
    }
}
