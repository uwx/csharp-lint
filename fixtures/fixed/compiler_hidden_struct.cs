// rules: CS8880 CS8881 CS8882 CS8883 CS8884 CS8885 CS8886 CS8887 CS9016 CS9017
using Microsoft.AspNetCore.Components;
public struct Holder
{
    public EventCallback Property { get; }
    private EventCallback field;
    public void Method(out EventCallback s) { }
    public Holder(int dummy)
    {
        EventCallback v2 = Property;
        EventCallback v3 = field;
        Holder p2 = this;
    }
    public static void Method2(out EventCallback s1)
    {
        var s2 = s1;
        s1 = default;
    }
    public static void UseLocal()
    {
        EventCallback r1;
        var r2 = r1;
    }
}
public struct Source
{
    public EventCallback H;
    public EventCallback Prop { get; set; }
    public int X;
}
public static class M
{
    public static void Loc()
    {
        Source s;
        var a = s.H;
        var b = s.Prop;
    }
}
