// rules: InvalidXmlDocComment
namespace F;
/// <summary>See <see cref="Missing{T}"/> and <typeparamref name="T"/>.</summary> //~ InvalidXmlDocComment
public class C { }
public class G<T>
{
    /// <summary><typeparamref name="T"/></summary>
    public void M() { }
}
