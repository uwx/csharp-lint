// rules: PossibleMistakenCallToGetType CA2247
#nullable enable
using System;
using System.Threading.Tasks;

namespace More18;

public static class Misc
{
    public static void Run(Type type, object o)
    {
        _ = o.GetType();
        _ = type;
        _ = typeof(Misc);
        _ = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        _ = new TaskCompletionSource<int>(TaskCreationOptions.RunContinuationsAsynchronously);
        _ = new TaskCompletionSource<int>(TaskCreationOptions.RunContinuationsAsynchronously);
    }
}
