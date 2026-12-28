// rules: AsyncVoidLambda
using System;
using System.Threading.Tasks;

namespace More30;

public static class Lambdas
{
    private static void Use(Action a) { a(); }

    public static void Run()
    {
        Action z = async () => //~ AsyncVoidLambda
        {
            await Task.Yield();
            Console.WriteLine();
        };
        z();

        Action escape = async () => //~ AsyncVoidLambda
        {
            await Task.Yield();
        };
        Use(escape);

        Action noAwait = () =>
        {
            Console.WriteLine();
        };
        noAwait();
    }
}
