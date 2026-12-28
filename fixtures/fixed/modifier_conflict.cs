// rules: ArrangeModifiersOrder IDE0036
namespace P
{
    public struct S
    {
        public override readonly string ToString() => "";
        public override readonly int GetHashCode() => 0;
        public readonly int X;
    }
}
