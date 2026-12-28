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
        _ = type.GetType(); //~ PossibleMistakenCallToGetType
        _ = typeof(Misc).GetType(); //~ PossibleMistakenCallToGetType
        _ = new TaskCompletionSource(TaskContinuationOptions.RunContinuationsAsynchronously); //~ CA2247
        _ = new TaskCompletionSource<int>(TaskContinuationOptions.RunContinuationsAsynchronously); //~ CA2247
        _ = new TaskCompletionSource<int>(TaskCreationOptions.RunContinuationsAsynchronously);
    }
}
