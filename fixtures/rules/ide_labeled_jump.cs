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
                goto found; //~ IDE0410
            }
        }
    found:
        Console.WriteLine("Done");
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
        while (true)
        {
            goto done;
        }
    done:
        Console.WriteLine("Done");
    }

    public void AcrossFinally()
    {
        while (true)
        {
            try
            {
                goto done;
            }
            finally
            {
                Console.WriteLine("Cleanup");
            }
        }
    done:
        Console.WriteLine("Done");
    }

    public void OutsideJump(bool first)
    {
        if (first)
        {
            goto done;
        }
        while (true)
        {
            while (true)
            {
                goto done; //~ IDE0410
            }
        }
    done:
        Console.WriteLine("Done");
    }

    public void NonEmptyLabel()
    {
        while (true)
        {
            while (true)
            {
                goto next;
            }
        next:
            Console.WriteLine("Not a continue");
        }
    }
}
