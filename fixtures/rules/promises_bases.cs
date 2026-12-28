// rules: AnnotateCanBeNullParameter AnnotateCanBeNullTypeMember AnnotateNotNullParameter AnnotateNotNullTypeMember RequiredBaseTypesConflict RequiredBaseTypesDirectConflict UnsupportedRequiredBaseType
#nullable enable
using System;
using System.Collections.Generic;
using JetBrains.Annotations;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsCommandAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsQueryAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsCommandHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsQueryHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsExcludeFromAnalysisAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class NotNullAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CanBeNullAttribute : Attribute;
    [AttributeUsage(AttributeTargets.Class | AttributeTargets.Interface, AllowMultiple = true)] public sealed class BaseTypeRequiredAttribute(Type baseType) : Attribute { public Type BaseType => baseType; }
    [AttributeUsage(AttributeTargets.All)] public sealed class ProvidesContextAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class PureAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class MeansImplicitUseAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class LocalizationRequiredAttribute(bool required = true) : Attribute { public bool Required => required; }
}

namespace J3
{
    [CqrsCommand] public class CreateCommand { }
    [CqrsQuery] public class GetQuery { }
    [CqrsCommand] public class Bad1 { }
    [CqrsQuery] public class Bad2 { }
    [CqrsCommand, CqrsQuery] public class Both { }
    [CqrsCommandHandler] public class CreateCommandHandler { public void Handle(CreateCommand c) { new GetQueryHandler().Handle(new GetQuery()); Helper.Do(); Console.WriteLine(c); } }
    [CqrsQueryHandler] public class GetQueryHandler { public int Handle(GetQuery q) { new CreateCommandHandler().Handle(new CreateCommand()); Helper.Do(); Console.WriteLine(q); return 1; } }
    [CqrsCommandHandler] public class Worker { public void Handle(Bad1 b) { Console.WriteLine(b); } }
    [CqrsCommandHandler, CqrsQueryHandler] public class Conf { }
    [CqrsCommand, CqrsExcludeFromAnalysis] public class Exc { }
    public class OtherCommand { } public class OtherQuery { } public class OtherCommandHandler { public void Handle(OtherQuery q) { Console.WriteLine(q); } } public class OtherQueryHandler { public void Handle(OtherCommand q) { Console.WriteLine(q); new OtherCommandHandler().Handle(new OtherQuery()); } }
    public static class Helper { public static void Do() { } }
    public interface IBase { } public class BaseC { } public class BaseD { }
    [BaseTypeRequired(typeof(BaseC))] public class Req1 : Attribute { }
    [BaseTypeRequired(typeof(BaseD))] public class Req2 : Attribute { }
    [BaseTypeRequired(typeof(int))] public class Req3 : Attribute { } //~ UnsupportedRequiredBaseType
    [BaseTypeRequired(typeof(BaseC)), BaseTypeRequired(typeof(BaseD))] public class Req4 : Attribute { } //~ RequiredBaseTypesDirectConflict
    [BaseTypeRequired(typeof(IBase)), BaseTypeRequired(typeof(BaseD))] public class Req5 : Attribute { }
    [BaseTypeRequired(typeof(DayOfWeek))] public class Req6 : Attribute { } //~ UnsupportedRequiredBaseType
    [BaseTypeRequired(typeof(string))] public class Req7 : Attribute { }
    [Req1, Req2] public class UseR : BaseC { } //~ RequiredBaseTypesConflict
    [Req1] public class UseR2 { }
    public class Anno
    {
        [JetBrains.Annotations.NotNull] public virtual string? A() => null; [CanBeNull] public virtual string B() => ""; [JetBrains.Annotations.NotNull] private string _p = ""; public string P() => _p;
        public string N1(string a) { if (a == null) return null!; return a.Trim(); } public string? N2(string? a) => a == null ? null : a; public void Cn([CanBeNull] string a, [JetBrains.Annotations.NotNull] string? b, [CanBeNull] int c) { Console.WriteLine(a + b + c); }
        public void Loc() { [JetBrains.Annotations.NotNull] string F() => ""; F(); Action<string> q = ([JetBrains.Annotations.NotNull] x) => Console.WriteLine(x); q(""); }
    }
    public class Anno2 : Anno { public override string? A() => null; public override string B() => ""; }
    public interface INn { [CanBeNull] string M(); [JetBrains.Annotations.NotNull] string? K(); } public class Nn : INn { public string M() => ""; public string? K() => null; }
    public class Ctx { [ProvidesContext] private readonly List<int> _c = []; public void F(List<int> d) { G(d); G(_c); G(new List<int>()); } private static void G(List<int> x) { Console.WriteLine(x); } [ProvidesContext] public List<int> Prov() => _c; }
}
namespace J3.Dis
{
#nullable disable
    public class A1 { public string F(string a) { if (a == null) return null; return a.Trim(); } public string G(string a) { return a.Trim(); } public string H() => null; public string I() => "a"; private string _z; public void S() { _z = null; } public string Z => _z; public void K(string b = null) { Console.WriteLine(b); } public void L() { G(null); K(null); } } //~ AnnotateCanBeNullParameter AnnotateCanBeNullTypeMember AnnotateNotNullParameter AnnotateNotNullTypeMember
}
namespace J3.Txt
{
    using System.ComponentModel; using System.Diagnostics; using System.Diagnostics.CodeAnalysis;
    [DebuggerDisplay("{_a} {B()} {Zz} {Stat}")] public class Dd { private int _a = 1; public int B() => _a; public static int Stat => 1; [MemberNotNull("_q", "Nope", "Stat2")] private void I() { _q = ""; Stat2 = ""; } private string? _q; public static string? Stat2; public void X() { I(); Console.WriteLine(_q); } [MemberNotNullWhen(true, "_q")] public bool Y => _q != null; }
    [DebuggerTypeProxy(typeof(Dd))] public class De { [EditorBrowsable] public int A { get; set; } [AttributeProvider("x")] public int B; [DynamicData1("Src")] public void M() { } public static int[] Src = []; }
    public class DynamicData1Attribute(string a) : Attribute { public string A => a; }
    /// <summary><see cref="Foo(int)"/> <see cref="Over"/></summary>
    /// <remarks>See <see cref="Dd._a"/></remarks>
    public class Cr { public void Over() { } public void Over(int a) { } }
    [SuppressMessage("a", "b")] public class Sup { }
    // ReSharper disable once UnusedMember.Global
    public class Ds { public void Used() { } } // ReSharper disable all
    // ReSharper disable NotARule
    // ReSharper restore UnusedType.Global
}
