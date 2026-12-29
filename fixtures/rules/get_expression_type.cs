// rules: PossiblyUnintendedUsageParameterlessGetExpressionType
namespace JetBrains.ReSharper.Psi.Resolve.Managed { public interface IResolveContext { } }
namespace F;
public class A
{
    public object M(object x, JetBrains.ReSharper.Psi.Resolve.Managed.IResolveContext context) => x.GetExpressionType(); //~ PossiblyUnintendedUsageParameterlessGetExpressionType
}
