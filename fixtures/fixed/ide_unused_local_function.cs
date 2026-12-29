// rules: UnusedLocalFunction
class UnusedLocal
{
    int M(int x)
    {
        void Unused() { }
        int Used(int y) => y + 1;
        return Used(x);
    }
}
