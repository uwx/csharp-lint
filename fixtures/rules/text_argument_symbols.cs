// rules: AccessRightsInText StaticProblemInText MultipleResolveCandidatesInText
using System;

namespace TextArgs
{
    [AttributeUsage(AttributeTargets.Class)]
    public sealed class DebuggerDisplayAttribute : Attribute
    {
        public DebuggerDisplayAttribute(string format) { }
    }

    public class Base
    {
        private int Secret => 1;
        protected int Inherited => 2;
    }

    [DebuggerDisplay("{Secret}")] //~ AccessRightsInText
    public class Derived : Base
    {
    }

    [DebuggerDisplay("{StaticName}")] //~ StaticProblemInText
    public class WithStatic
    {
        public static string StaticName => "";
    }

    [DebuggerDisplay("{GetText()}")] //~ MultipleResolveCandidatesInText
    public class Overloaded
    {
        private string GetText() => "";
        private string GetText(int format) => "";
    }

    [DebuggerDisplay("{Inherited}")]
    public class Accessible : Base
    {
    }

    [DebuggerDisplay("{Name}")]
    public class Ok
    {
        private string Name => "";
    }

    [Obsolete("Name")]
    public class NotDebuggerDisplay
    {
    }
}
