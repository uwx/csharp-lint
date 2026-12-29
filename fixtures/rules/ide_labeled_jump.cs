// rules: IDE0410
using System;

class LabeledJump
{
    public void BreakOuter()
    {
        while (true)
        {
            while (true)
            {
                goto done; //~ IDE0410
            }
        }
    done: ;
    }

    public void ContinueOuter(int[] values)
    {
        foreach (var value in values)
        {
            foreach (var other in values)
            {
                if (other == value)
                {
                    goto next; //~ IDE0410
                }
            }
        next: ;
        }
    }

    public void NotNested()
    {
        goto end;
    end:
        Console.WriteLine();
    }
}
