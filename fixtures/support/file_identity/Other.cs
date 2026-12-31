namespace Example;
file static class Utilities
{
    public static int Other() => 2;
    public static int Choose(this int x) => x;
}
public static class Sibling
{
    static Sibling()
    {
        _ = Utilities.Other().Choose() + Caller.Run();
    }
}
