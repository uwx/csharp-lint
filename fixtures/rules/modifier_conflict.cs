// rules: ArrangeModifiersOrder IDE0036
namespace P
{
    public struct S
    {
        public override readonly string ToString() => ""; //~ ArrangeModifiersOrder
        public readonly override int GetHashCode() => 0; //~ IDE0036
        readonly public int X; //~ ArrangeModifiersOrder IDE0036
    }
}
