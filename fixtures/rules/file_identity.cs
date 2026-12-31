// rules: UnusedMember.Local UnusedMember.Global
namespace Example;
file static class Utilities
{
    public static int Used() => 1;
    public static int Other() => 2; //~ UnusedMember.Local
    public static int Choose(this int x) => x;
}
public static class Caller
{
    public static int Run() => Example.Utilities.Used().Choose();
}
