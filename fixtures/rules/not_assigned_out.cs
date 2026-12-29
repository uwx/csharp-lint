// rules: NotAssignedOutParameter
using System;

namespace More
{
    public class OutCases
    {
        public void Missing(out int x) //~ NotAssignedOutParameter
        {
        }

        public void Assigned(out int x)
        {
            x = 1;
        }

        public void Conditional(out int x, bool c) //~ NotAssignedOutParameter
        {
            if (c) x = 1;
        }

        public void Both(out int x, bool c)
        {
            if (c) x = 1;
            else x = 2;
        }

        public void LoopMaybe(out int x, bool c) //~ NotAssignedOutParameter
        {
            while (c)
            {
                x = 1;
            }
        }

        public void DoLoop(out int x, bool c)
        {
            do
            {
                x = 1;
            }
            while (c);
        }

        public void ThrowOnly(out int x)
        {
            throw new Exception();
        }

        public void OutArgument(out int x)
        {
            int.TryParse("1", out x);
        }

        public int Arrow(out int x) => x = 1;

        public void ArrowMissing(out int x) => Console.WriteLine(); //~ NotAssignedOutParameter

        public void ReturnBefore(out int x, bool c) //~ NotAssignedOutParameter
        {
            if (c) return;
            x = 1;
        }

        public void ReturnAfter(out int x, bool c)
        {
            x = 1;
            if (c) return;
        }
    }
}
