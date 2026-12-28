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
            if (text is null) //~ ConvertIfStatementToNullCoalescingAssignment
                text = "fallback";
            return base.Value() + text.Length; //~ RedundantBaseQualifier
        }

        public void Use()
        {
            using var stream = new MemoryStream { Position = 0 }; //~ UsingStatementResourceInitialization
            stream.Flush();
        }
    }
}
