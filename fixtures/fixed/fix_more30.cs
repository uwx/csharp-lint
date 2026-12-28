// rules: AsyncVoidLambda
using System;
using System.Threading.Tasks;

namespace More30;

public static class Lambdas
{
    private static void Use(Action a) { a(); }

    public static void Run()
    {
        System.Func<System.Threading.Tasks.Task> z = async () =>
        {
            await Task.Yield();
            Console.WriteLine();
        };
        z();

        Action escape = async () =>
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
