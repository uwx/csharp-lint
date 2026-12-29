// rules: CS9154 CS9158 CS9159
#nullable enable
using System;
using System.Runtime.CompilerServices;

public class Target
{
    public void Instance(string? a) { }
    public void Pair((string a, string b) p) { }
    public string ReturnNonNull() => "";
    public static void StaticMethod(string s) { }
    public static void Dynamic(object o) { }
}

public static class Calls
{
    public static void Run(Target t)
    {
        t.Instance(null);
        t.Pair((a: "x", b: "y"));
        t.ReturnNonNull();
        Target.StaticMethod("");
        Target.Dynamic(null);
    }
}

namespace System.Runtime.CompilerServices
{
    [AttributeUsage(AttributeTargets.Method, AllowMultiple = true)]
    public sealed class InterceptsLocationAttribute : Attribute
    {
        public InterceptsLocationAttribute(int version, string data) { }
    }
}

public static class Interceptors
{
    [InterceptsLocation(1, "AAAAAAAAAAAAAAAAAAAAALEBAABjc19pbnRlcmNlcHRvci5jcw==")] //~ CS9159
    public static void M1(this Target t, string a) { }

    [InterceptsLocation(1, "AAAAAAAAAAAAAAAAAAAAAMsBAABjc19pbnRlcmNlcHRvci5jcw==")] //~ CS9154
    public static void M2(this Target t, (string, string) p) { }

    [InterceptsLocation(1, "AAAAAAAAAAAAAAAAAAAAAO0BAABjc19pbnRlcmNlcHRvci5jcw==")] //~ CS9158
    public static string? M3(this Target t) => null;

    [InterceptsLocation(1, "AAAAAAAAAAAAAAAAAAAAAA0CAABjc19pbnRlcmNlcHRvci5jcw==")]
    public static void M4(string s) { }

    [InterceptsLocation(1, "AAAAAAAAAAAAAAAAAAAAAC4CAABjc19pbnRlcmNlcHRvci5jcw==")] //~ CS9154
    public static void M5(dynamic o) { }
}
