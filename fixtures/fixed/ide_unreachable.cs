// rules: IDE0035
class Unreachable
{
    int A()
    {
        return 1;
    }

    void B(bool b)
    {
        if (b) return; else return;
    }

    void C()
    {
        return;
    L:
        System.Console.WriteLine();
    }
}
