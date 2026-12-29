// rules: RedundantNameQualifier
using System.Diagnostics;

[DebuggerTypeProxy(typeof(WaitQueue<>.DebugView))]
sealed class WaitQueue<T>
{
    internal sealed class DebugView(WaitQueue<T> queue)
    {
        public WaitQueue<T> Queue => queue;
    }

    internal sealed class Pair<U>
    {
        public U Value = default!;
    }

    public object Unbound() => typeof(WaitQueue<>.DebugView);
    public object OtherArgument() => new WaitQueue<int>.DebugView(new WaitQueue<int>());
    public object SameArgument() => new WaitQueue<T>.DebugView(this); //~ RedundantNameQualifier
    public object OtherOuter() => new WaitQueue<int>.Pair<T>();
    public object SameOuter() => new WaitQueue<T>.Pair<int>(); //~ RedundantNameQualifier
}

[DebuggerTypeProxy(typeof(Plain.DebugView))] //~ RedundantNameQualifier
sealed class Plain
{
    internal sealed class DebugView(Plain plain)
    {
        public Plain Value => plain;
    }
}
