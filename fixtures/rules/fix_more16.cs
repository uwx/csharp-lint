// rules: IDE0390
using System;
using System.Threading.Tasks;

namespace More16;

public static class Asyncs
{
    public static async Task NoAwait() //~ IDE0390
    {
        Console.WriteLine();
    }

    public static async Task WithReturn(bool c) //~ IDE0390
    {
        if (c)
        {
            return;
        }
        Console.WriteLine();
    }

    public static async Task ThrowAsync() //~ IDE0390
    {
        throw new Exception();
    }

    public static async void VoidAsync() //~ IDE0390
    {
        Console.WriteLine();
    }

    public static async ValueTask ValueNoAwait() //~ IDE0390
    {
        Console.WriteLine();
    }

    public static async Task<int> Awaits()
    {
        await Task.Yield();
        return 1;
    }
}
