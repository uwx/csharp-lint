// rules: IDE0410
using System;

class LabeledJump
{
    public void BreakOuter()
    {
        done: while (true)
        {
            while (true)
            {
                break done;
            }
        }
    }

    public void ContinueOuter(int[] values)
    {
        next: foreach (var value in values)
        {
            foreach (var other in values)
            {
                if (other == value)
                {
                    continue next;
                }
            }
        }
    }

    public void NotNested()
    {
        goto end;
    end:
        Console.WriteLine();
    }
}
