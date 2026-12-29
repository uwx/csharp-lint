// rules: MemberHidesStaticFromOuterClass
namespace F;
public class Outer
{
    public class Inner
    {
        public new bool Equals(object? x, object? y) => ReferenceEquals(x, y); //~ MemberHidesStaticFromOuterClass
    }
}
