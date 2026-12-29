// rules: IDE0410
using System;

class Jumps
{
    void Break()
    {
        found: for (int x = 0; x < 10; x++)
        {
            for (int y = 0; y < 10; y++)
            {
                if (x * y > 20)
                    break found;
            }
        }
        Console.WriteLine("Done");
    }

    void Continue()
    {
        next: for (int i = 0; i < 10; i++)
        {
            for (int j = 0; j < 10; j++)
            {
                if (j == 5)
                    continue next;
            }
        }
    }
}
