// rules: CA1822 CA1805
using System.Diagnostics.CodeAnalysis;

[assembly: SuppressMessage("Performance", "CA1822:Mark members as static", Scope = "member", Target = "~M:Suppressed.First.ByTarget(System.Int32)~System.Int32")]
[assembly: SuppressMessage("Performance", "CA1805:Do not initialize unnecessarily", Scope = "type", Target = "~T:Suppressed.Second")]
[assembly: SuppressMessage("Performance", "CA1805:Do not initialize unnecessarily", Scope = "member", Target = "~F:Suppressed.First.targetedField")]
[assembly: SuppressMessage("Performance", "CA1822:Mark", Scope = "namespace", Target = "~N:ScopeTest")]
[assembly: SuppressMessage("Performance", "CA1822:Mark", Scope = "namespaceanddescendants", Target = "~N:OtherScope")]

namespace ScopeTest { public class A { public int Method(int x) { return x; } } }
namespace ScopeTest.Child { public class B { public int Method(int x) { return x; } } } //~ CA1822
namespace OtherScope.Child { public class C { public int Method(int x) { return x; } } }

namespace Suppressed
{
    public class First
    {
        internal int field = 0; //~ CA1805
        internal int targetedField = 0,
            otherField = 0; //~ CA1805

        public int Reported(int x) { return x; } //~ CA1822

        [SuppressMessage("Performance", "CA1822:Mark members as static")]
        public int ByAttribute(int x) { return x; }

        [SuppressMessage("Performance", "CA1805:Unrelated")]
        public int WrongId(int x) { return x; } //~ CA1822

        public int ByTarget(int x) { return x; }
        public int ByTarget(string x) { return x.Length; } //~ CA1822

#pragma warning disable CA1822
        public int ByPragma(int x) { return x; }
#pragma warning restore CA1822

        // csharp-lint-disable-next-line CA1822 -- kept for callers
        public int ByComment(int x) { return x; }

#pragma warning disable
        public int DisabledAll(int x) { return x; }
#pragma warning restore CA1822
        public int RestoredOne(int x) { return x; } //~ CA1822
        internal int stillDisabled = 0;
#pragma warning restore
        internal int restoredField = 0; //~ CA1805

#pragma warning disable CA1822
        // csharp-lint-disable CA1822
        // csharp-lint-enable CA1822
        public int StillDisabledByPragma(int x) { return x; }
#pragma warning restore CA1822

        public int Uses() { return field + targetedField + otherField + stillDisabled + restoredField; }
    }

    public class Second
    {
        internal int field = 0;

        public int Uses() { return field; }
    }
}
