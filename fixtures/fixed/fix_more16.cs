// rules: IDE0390
using System;
using System.Threading.Tasks;

namespace More16;

public static class Asyncs
{
    public static Task NoAwait()
    {
        Console.WriteLine();
        return Task.CompletedTask;
    }

    public static Task WithReturn(bool c)
    {
        if (c)
        {
            return Task.CompletedTask;
        }
        Console.WriteLine();
        return Task.CompletedTask;
    }

    public static Task ThrowAsync()
    {
        throw new Exception();
    }

    public static void VoidAsync()
    {
        Console.WriteLine();
    }

    public static ValueTask ValueNoAwait()
    {
        Console.WriteLine();
        return default;
    }

    public static async Task<int> Awaits()
    {
        await Task.Yield();
        return 1;
    }
}
