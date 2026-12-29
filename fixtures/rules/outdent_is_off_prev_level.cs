// rules: OutdentIsOffPrevLevel
class C
{
    private void M(int a)
    {
        if (a > 0)
        {
            a++;
          } //~ OutdentIsOffPrevLevel
        M(
            a,
            a
          ); //~ OutdentIsOffPrevLevel
    }

    private void Fine(int a)
    {
        if (a > 0)
        {
            a++;
        }
        M(
            a,
            a
        );
    }

    private void M(int a, int b)
    {
    }
}
