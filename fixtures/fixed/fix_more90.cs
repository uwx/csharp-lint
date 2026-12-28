// rules: TailRecursiveCall
namespace More90;

public static class Tails
{
    public static int Tail(int n, int acc)
    { while (true) {
        if (n == 0) return acc;
        { (n, acc) = (n - 1, acc + n); continue; }
    } }

    public static void VoidTail(int n)
    { while (true) {
        if (n > 0) { n = n - 1; continue; }
    } }
}
