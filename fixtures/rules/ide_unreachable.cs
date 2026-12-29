// rules: IDE0035
class Unreachable
{
    int A()
    {
        return 1;
        int x = 2; //~ IDE0035
        return x;
    }

    void B(bool b)
    {
        if (b) return; else return;
        System.Console.WriteLine(); //~ IDE0035
    }

    void C()
    {
        return;
    L:
        System.Console.WriteLine();
    }
}
