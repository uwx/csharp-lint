// rules: UnusedMember.Global MemberCanBePrivate.Global
namespace JetBrains.Annotations
{
    public class PublicAPIAttribute : System.Attribute { }
}
namespace F
{
    [JetBrains.Annotations.PublicAPI]
    public class A
    {
        public void M() { }
        private void N() { }
    }
}
