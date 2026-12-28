// rules: RedundantAssignment TooWideLocalVariableScope TailRecursiveCall
using System;

class Flow
{
    static bool Try(out int x) { x = 1; return true; }
    static int Risky() => throw new Exception();

    static int DeadInitializer(bool c)
    {
        int a = 0; //~ RedundantAssignment
        if (c) a = 1; else a = 2;
        return a;
    }

    static int OneBranchOnly(bool c)
    {
        int a = 0;
        if (c) a = 1;
        return a;
    }

    static int CarriedAroundLoop(int n)
    {
        int last = 0;
        for (int i = 0; i < n; i++)
        {
            Console.WriteLine(last);
            last = i;
        }
        return n;
    }

    static int ReadInCatch()
    {
        int step = 0;
        try
        {
            step = 1;
            Risky();
            step = 2;
        }
        catch (Exception)
        {
            return step;
        }
        return 0;
    }

    static int ReadInFinally()
    {
        int step = 0;
        try
        {
            step = 1;
            return Risky();
        }
        finally
        {
            Console.WriteLine(step);
        }
    }

    static int ShortCircuit(bool c)
    {
        int x = 5;
        if (c && Try(out x)) return x;
        return x;
    }

    static int OutAlwaysWrites()
    {
        int x = 5; //~ RedundantAssignment
        Try(out x);
        return x;
    }

    static int ReadBeforeOut(int seed)
    {
        int x = seed;
        Both(out x, x);
        return x;
    }

    static void Both(out int a, int b) { a = b; }

    static Func<int> Captured()
    {
        int x = 1;
        Func<int> f = () => x;
        x = 2;
        return f;
    }

    static int ByRef()
    {
        int x = 1;
        ref int r = ref x;
        x = 2;
        return r;
    }

    static int BreakSkipsWrite(int n)
    {
        int found = -1;
        while (true)
        {
            if (n > 10) break;
            found = n;
            n++;
        }
        return found;
    }

    static int Overwritten(int n)
    {
        int x;
        x = 1; //~ RedundantAssignment
        x = n;
        return x;
    }

    static int SwitchWithoutDefault(int n)
    {
        int x = 0;
        switch (n)
        {
            case 1: x = 1; break;
            case 2: x = 2; break;
        }
        return x;
    }

    static int SwitchWithDefaultReturn(int n)
    {
        int x = 9;
        do
        {
            if (n == 3) continue;
            x = n;
        } while (++n < 5);
        return x;
    }

    static int Compound(int n)
    {
        int x = 1;
        x += n;
        return x;
    }

    static int Coalesce(string s)
    {
        string t = null;
        t ??= s;
        return t.Length;
    }

    static void Scope(int n)
    {
        int t; //~ TooWideLocalVariableScope
        for (int i = 0; i < n; i++)
        {
            t = i * 2;
            Console.WriteLine(t);
        }
    }

    static void ScopeUsedInTwoBlocks(int n)
    {
        int t;
        if (n > 1) { t = 1; Console.WriteLine(t); }
        if (n > 2) { t = 2; Console.WriteLine(t); }
    }

    static void ScopeCarriesValue(int n)
    {
        int t = 0;
        while (n-- > 0)
        {
            t += n;
            Console.WriteLine(t);
        }
    }

    static void Tail(int n)
    {
        if (n > 0)
        {
            Tail(n - 1); //~ TailRecursiveCall
        }
    }

    static void NotTail(int n)
    {
        if (n > 0) NotTail(n - 1);
        Console.WriteLine(n);
    }

    static int TailReturn(int n)
    {
        if (n == 0) return 0;
        return TailReturn(n - 1); //~ TailRecursiveCall
    }

    static void InLoop(int n)
    {
        for (int i = 0; i < n; i++) InLoop(i);
    }
}
