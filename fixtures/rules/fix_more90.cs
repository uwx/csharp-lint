// rules: TailRecursiveCall
namespace More90;

public static class Tails
{
    public static int Tail(int n, int acc)
    {
        if (n == 0) return acc;
        return Tail(n - 1, acc + n); //~ TailRecursiveCall
    }

    public static void VoidTail(int n)
    {
        if (n > 0) VoidTail(n - 1); //~ TailRecursiveCall
    }
}
