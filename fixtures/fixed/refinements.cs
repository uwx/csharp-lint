// rules: ConvertIfStatementToNullCoalescingAssignment RedundantBaseQualifier UsingStatementResourceInitialization
using System.IO;

namespace Refine
{
    public class Base
    {
        public int Value() => 1;
    }

    public class Derived : Base
    {
        public int Run(string? text)
        {
            text ??= "fallback";
            return Value() + text.Length;
        }

        public void Use()
        {
            using var stream = new MemoryStream();
            stream.Position = 0;
            stream.Flush();
        }
    }
}
