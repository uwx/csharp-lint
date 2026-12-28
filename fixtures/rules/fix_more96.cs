// rules: LambdaShouldNotCaptureContext
using System;
using System.Diagnostics.CodeAnalysis;

namespace More96;

public sealed class RequireStaticDelegateAttribute : Attribute { }

public static class Cache
{
    public static int GetData(string key, [RequireStaticDelegate] Func<string, int> calculator) => calculator(key);

    public static void F()
    {
        var key = "abc";
        var a = GetData(key, x => key.Length); //~ LambdaShouldNotCaptureContext
        Console.WriteLine(a);
    }
}
