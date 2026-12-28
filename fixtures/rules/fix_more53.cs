// rules: PossiblyMistakenUseOfCancellationToken
using System.Threading;

namespace More53;

public class Tokens
{
    public void Outer(CancellationToken methodToken)
    {
        LocalFunction(methodToken);
        void LocalFunction(CancellationToken localFuncToken)
        {
            Foo(methodToken); //~ PossiblyMistakenUseOfCancellationToken
        }
    }

    public void Foo(CancellationToken token) { }
}
